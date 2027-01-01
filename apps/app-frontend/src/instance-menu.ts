import { isReady } from './library-view.ts'
import type { Instance } from './game-api.ts'

export type InstanceMenuAction =
	| 'play'
	| 'stop'
	| 'install'
	| 'open'
	| 'content'
	| 'configure'
	| 'rename'
	| 'favorite'
	| 'details'
	| 'shortcut'
	| 'icon'
	| 'folder'
	| 'duplicate'
	| 'export'
	| 'delete'
export type MenuItem<Id extends string = string> =
	| { type: 'divider' }
	| {
			type?: 'item'
			id: Id
			label: string
			icon: string
			tone?: 'accent' | 'danger'
			disabled?: boolean
	  }

/**
 * Actions of one instance, in the order of Modrinth App's `use-instance-menu.ts`
 * (Copyright Rinth, Inc. and contributors, GPL-3.0-only), limited to what UrodLauncher can do.
 */
export function instanceMenu(
	instance: Instance,
	state: { busy: boolean; hasAccount: boolean; opened?: boolean },
	extras: MenuItem[] = [],
): MenuItem[] {
	const running = instance.status === 'running'
	const locked = state.busy || running
	const primary: MenuItem<InstanceMenuAction> = running
		? { id: 'stop', label: 'Остановить', icon: 'stop', tone: 'danger' }
		: isReady(instance)
			? {
					id: 'play',
					label: 'Играть',
					icon: 'play',
					tone: 'accent',
					disabled: state.busy || !state.hasAccount,
				}
			: {
					id: 'install',
					label: instance.kind === 'official' ? 'Завершить установку' : 'Установить',
					icon: 'download',
					tone: 'accent',
					disabled: state.busy,
				}
	const items: MenuItem[] = [primary]
	if (!state.opened) items.push({ id: 'open', label: 'Открыть сборку', icon: 'open' })
	items.push(
		{ id: 'content', label: 'Добавить контент', icon: 'plus' },
		{ type: 'divider' },
		instance.favorite
			? { id: 'favorite', label: 'Убрать из избранного', icon: 'unstar' }
			: { id: 'favorite', label: 'В избранное', icon: 'star' },
		{ id: 'details', label: 'Группа и заметки', icon: 'note' },
		{ id: 'configure', label: 'Параметры', icon: 'settings', disabled: locked },
		{ id: 'rename', label: 'Переименовать', icon: 'edit', disabled: locked },
		{ id: 'icon', label: 'Изменить иконку', icon: 'image', disabled: locked },
		{ id: 'folder', label: 'Открыть папку', icon: 'folder' },
		{ id: 'duplicate', label: 'Дублировать', icon: 'copy', disabled: locked },
		{ id: 'export', label: 'Экспорт .mrpack', icon: 'export', disabled: state.busy },
		{ id: 'shortcut', label: 'Ярлык на рабочий стол', icon: 'shortcut' },
		...(extras.length ? [{ type: 'divider' } as const, ...extras] : []),
		{ type: 'divider' },
		{ id: 'delete', label: 'Удалить', icon: 'trash', tone: 'danger', disabled: locked },
	)
	return items
}
