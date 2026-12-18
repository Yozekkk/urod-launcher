import { computed, ref, shallowRef } from 'vue'
import { displayError, gameApi, type Instance } from './game-api.ts'
import { quickInstances } from './library-view.ts'

/**
 * Single source of truth for installed instances. The sidebar and the library page read the same
 * list, so creating, renaming, launching or deleting an instance updates both at once.
 */
type Api = Pick<typeof gameApi, 'instances'>
export const RUNNING_REFRESH_MS = 3000

export function createLibraryStore(api: Api) {
	const instances = shallowRef<Instance[]>([])
	const loading = ref(true)
	const loaded = ref(false)
	const error = ref('')
	const quick = computed(() => quickInstances(instances.value))
	let generation = 0
	let timer: ReturnType<typeof setTimeout> | undefined
	let stopped = false

	function schedule() {
		clearTimeout(timer)
		timer = undefined
		if (!stopped && instances.value.some((instance) => instance.status === 'running'))
			timer = setTimeout(() => void refresh(true), RUNNING_REFRESH_MS)
	}
	/** Returns false when the request failed or was superseded by a newer one. */
	async function refresh(quiet = false): Promise<boolean> {
		const request = ++generation
		if (!quiet && !loaded.value) loading.value = true
		try {
			const result = await api.instances()
			if (stopped || request !== generation) return false
			// Polling must not re-render the sidebar and the grid when nothing changed.
			if (JSON.stringify(result) !== JSON.stringify(instances.value)) instances.value = result
			loaded.value = true
			error.value = ''
			schedule()
			return true
		} catch (reason) {
			if (stopped || request !== generation) return false
			error.value = displayError(reason)
			schedule()
			return false
		} finally {
			if (request === generation) loading.value = false
		}
	}
	function stop() {
		stopped = true
		generation++
		clearTimeout(timer)
	}
	function start() {
		stopped = false
		return refresh()
	}
	return { instances, quick, loading, loaded, error, refresh, start, stop }
}
export type LibraryStore = ReturnType<typeof createLibraryStore>
export const library = createLibraryStore(gameApi)
