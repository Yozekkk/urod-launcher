import { inject, type InjectionKey } from 'vue'
import type { Instance } from './game-api.ts'
import type { MenuItem } from './instance-menu.ts'

/** Actions that only the instance page can perform, added above «Удалить». */
export type MenuExtras = { items: MenuItem[]; perform: (id: string) => void }

export type InstanceMenuHost = {
	/** Opens at the pointer, or under `anchor` when the menu belongs to a button. */
	open: (event: MouseEvent, instance: Instance, anchor?: HTMLElement, extras?: MenuExtras) => void
}
export const instanceMenuKey: InjectionKey<InstanceMenuHost> = Symbol('instance-menu')
export function useInstanceMenu(): InstanceMenuHost {
	const host = inject(instanceMenuKey)
	if (!host) throw new Error('Instance menu is not provided')
	return host
}
