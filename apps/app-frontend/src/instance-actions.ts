import { inject, ref, shallowRef, type InjectionKey } from 'vue'
import {
	displayError,
	gameApi,
	type CreateInstance,
	type Instance,
	type LaunchTarget,
} from './game-api.ts'
import type { GameOperations } from './game-operations.ts'
import type { InstanceMenuAction } from './instance-menu.ts'
import type { LibraryStore } from './library-store.ts'
import { isReady } from './library-view.ts'
import type { Settings } from './models.ts'
import { parseLauncherRoute } from './routes.ts'

export type ManageAction = 'rename' | 'duplicate' | 'delete' | 'configure' | 'details'
export type InstanceDialogs = {
	openCreate: () => void
	openManage: (instance: Instance, action: ManageAction) => void
}
type Context = {
	library: LibraryStore
	operations: GameOperations
	settings: () => Settings | undefined
	accountName: () => string | null
	notify: (text: string) => void
}

export function requestFor(instance: Instance, name: string): CreateInstance {
	return {
		name,
		game_version: instance.game_version,
		loader: instance.loader,
		loader_version: instance.loader_version,
		memory_mb: instance.memory_mb,
		window_width: instance.window_width,
		window_height: instance.window_height,
		fullscreen: instance.fullscreen,
		java_path: instance.java_path,
		jvm_args: instance.jvm_args || '',
	}
}

/** Everything the user can do with an instance, shared by the sidebar, the grid and its page. */
export function createInstanceActions(context: Context) {
	const { library, operations } = context
	const busy = ref(false)
	const error = ref('')
	const dialogs = shallowRef<InstanceDialogs | null>(null)
	const isBusy = (id: string) => operations.active.value.some((job) => job.instance_id === id)

	async function run(action: () => Promise<unknown>, success = '', reload = true) {
		busy.value = true
		error.value = ''
		try {
			await action()
			if (success) context.notify(success)
			if (reload) await library.refresh(true)
			return true
		} catch (reason) {
			error.value = displayError(reason)
			return false
		} finally {
			busy.value = false
		}
	}
	async function play(instance: Instance, target: LaunchTarget | null = null) {
		if (!context.accountName()) {
			error.value = 'Добавьте или выберите активный аккаунт на странице «Аккаунты».'
			return false
		}
		return run(() => gameApi.launch(instance.id, target), 'Minecraft запущен')
	}
	async function installOrPlay(instance: Instance) {
		if (instance.status === 'running')
			return run(() => gameApi.stop(instance.id), 'Игра остановлена')
		if (!isReady(instance))
			return run(async () =>
				operations.track(
					await (instance.kind === 'official'
						? gameApi.resumeEditionInstall(
								instance.id,
								context.settings()?.release_channel || 'stable',
							)
						: gameApi.installGame(instance.id)),
				),
			)
		return play(instance)
	}
	async function repair(instance: Instance) {
		if (instance.status !== 'ready' || instance.kind === 'official' || isBusy(instance.id)) return
		await run(
			async () => operations.track(await gameApi.installGame(instance.id)),
			'Проверка файлов запущена',
		)
	}
	/** `dropped` is a file that the player released over the window; otherwise a dialog opens. */
	async function importPack(dropped?: string) {
		await run(async () => {
			const path = dropped || (await gameApi.pickImport())
			if (!path) return
			const result = await gameApi.importPack(path, '')
			location.hash = `/library/${result.id}`
		})
	}
	async function exportPack(instance: Instance) {
		await run(async () => {
			const path = await gameApi.pickExport(instance.id)
			if (!path) return
			await gameApi.exportPack(instance.id, path)
			context.notify('Экспорт завершён')
		})
	}
	async function addFiles(instance: Instance, dropped?: string[]) {
		await run(async () => {
			const paths = dropped || (await gameApi.pickContentFiles())
			if (paths.length) await operations.track(await gameApi.addFiles(instance.id, paths))
		})
	}
	const toggleFavorite = (instance: Instance) =>
		run(() =>
			gameApi.setDetails(instance.id, {
				favorite: !instance.favorite,
				group: instance.group || null,
				notes: instance.notes || '',
			}),
		)
	const createShortcut = (instance: Instance) =>
		run(
			async () => {
				const name = await gameApi.createShortcut(instance.id)
				context.notify(`Ярлык «${name}» сохранён на рабочем столе`)
			},
			'',
			false,
		)
	const chooseIcon = (instance: Instance) => run(() => gameApi.pickIcon(instance.id))
	const openFolder = (instance: Instance) => run(() => gameApi.openFolder(instance.id), '', false)
	async function remove(instance: Instance) {
		await gameApi.remove(instance.id)
		const route = parseLauncherRoute(location.hash)
		if (route.page === 'library' && route.detail === instance.id) location.hash = '/library'
	}
	const create = () => dialogs.value?.openCreate()
	const manage = (instance: Instance, action: ManageAction) =>
		dialogs.value?.openManage(instance, action)

	function perform(action: InstanceMenuAction, instance: Instance) {
		const handlers: Record<InstanceMenuAction, () => unknown> = {
			play: () => installOrPlay(instance),
			stop: () => installOrPlay(instance),
			install: () => installOrPlay(instance),
			open: () => (location.hash = `/library/${instance.id}`),
			content: () => (location.hash = `/content?instance=${instance.id}`),
			configure: () => manage(instance, 'configure'),
			rename: () => manage(instance, 'rename'),
			favorite: () => toggleFavorite(instance),
			details: () => manage(instance, 'details'),
			shortcut: () => createShortcut(instance),
			icon: () => chooseIcon(instance),
			folder: () => openFolder(instance),
			duplicate: () => manage(instance, 'duplicate'),
			export: () => exportPack(instance),
			delete: () => manage(instance, 'delete'),
		}
		void handlers[action]()
	}
	return {
		busy,
		error,
		dialogs,
		isBusy,
		run,
		play,
		installOrPlay,
		repair,
		importPack,
		addFiles,
		exportPack,
		chooseIcon,
		openFolder,
		remove,
		create,
		manage,
		perform,
	}
}
export type InstanceActions = ReturnType<typeof createInstanceActions>
export const instanceActionsKey: InjectionKey<InstanceActions> = Symbol('instance-actions')
export function useInstanceActions(): InstanceActions {
	const actions = inject(instanceActionsKey)
	if (!actions) throw new Error('Instance actions are not provided')
	return actions
}
