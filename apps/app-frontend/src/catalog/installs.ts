import { onScopeDispose, reactive, ref, watch } from 'vue'
import {
	compatibleVersions,
	gameApi,
	type ContentKind,
	type Instance,
	type ProjectVersion,
} from '../game-api'
import type { GameOperations } from '../game-operations'
import { library } from '../library-store'

export type InstallState = 'idle' | 'installing' | 'installed'
export type Channel = 'stable' | 'beta'
export const onChannel = (versions: ProjectVersion[], channel: Channel) =>
	versions.filter((version) => channel === 'beta' || version.version_type === 'release')
/** The newest version that the instance can run; Modrinth lists the newest first. */
export const bestVersion = (
	versions: ProjectVersion[],
	instance: Instance,
	kind: ContentKind,
	channel: Channel,
): ProjectVersion | undefined => compatibleVersions(onChannel(versions, channel), instance, kind)[0]

/** Tracks which projects are inside which instances while their downloads run. */
export function useCatalogInstalls(operations: GameOperations) {
	const contents = reactive(new Map<string, Set<string>>())
	const started = ref<{ instance: string; project: string; job: string }[]>([])
	let alive = true

	async function refresh(instance: string) {
		try {
			const content = await gameApi.content(instance)
			if (alive) contents.set(instance, new Set(content.flatMap((item) => item.project_id || [])))
		} catch {
			// The list only decides which buttons say «Установлено»; the backend checks files itself.
		}
	}
	function state(instance: string, project: string): InstallState {
		if (started.value.some((item) => item.instance === instance && item.project === project))
			return 'installing'
		return contents.get(instance)?.has(project) ? 'installed' : 'idle'
	}
	function settle() {
		const running = (job: string) =>
			!job ||
			operations.waiting.value.includes(job) ||
			operations.active.value.some((item) => item.id === job)
		const finished = started.value.filter((item) => !running(item.job))
		if (!finished.length) return
		started.value = started.value.filter((item) => running(item.job))
		for (const id of new Set(finished.map((item) => item.instance))) void refresh(id)
		void library.refresh(true)
	}
	/** Resolves to false when nothing fits. Throws what the backend answers; a failed download is reported by `operations.error`. */
	async function install(
		instance: string,
		project: string,
		kind: ContentKind,
		version: () => Promise<ProjectVersion | undefined>,
	): Promise<boolean> {
		if (state(instance, project) !== 'idle') return false
		const entry = { instance, project, job: '' }
		started.value = [...started.value, entry]
		const drop = () => {
			started.value = started.value.filter(
				(item) => item.instance !== instance || item.project !== project,
			)
		}
		try {
			const chosen = await version()
			if (!chosen) {
				drop()
				return false
			}
			const job = await gameApi.installContent(instance, project, chosen.id, kind)
			const tracking = operations.track(job)
			started.value = started.value.map((item) =>
				item.instance === instance && item.project === project ? { ...item, job } : item,
			)
			await tracking
			settle()
			return true
		} catch (reason) {
			drop()
			throw reason
		}
	}
	watch([operations.active, operations.waiting], settle)
	onScopeDispose(() => (alive = false))
	return { contents, refresh, state, install }
}
export type CatalogInstalls = ReturnType<typeof useCatalogInstalls>
