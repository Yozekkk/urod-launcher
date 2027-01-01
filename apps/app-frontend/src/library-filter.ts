import { ref } from 'vue'
import { defaultLibraryFilter, type LibraryFilter } from './library-view.ts'

/** Kept for the whole session, so returning from an instance does not reset the library. */
export const libraryFilter = ref<LibraryFilter>({ ...defaultLibraryFilter })

const COLLAPSED = 'urod-library-collapsed-groups'
function readCollapsed(): string[] {
	try {
		const value: unknown = JSON.parse(localStorage.getItem(COLLAPSED) || '[]')
		return Array.isArray(value) ? value.filter((name) => typeof name === 'string') : []
	} catch {
		return []
	}
}
/** Closed library groups; the empty name stands for instances without a group. */
export const collapsedGroups = ref<string[]>(readCollapsed())
export function toggleGroup(name: string) {
	collapsedGroups.value = collapsedGroups.value.includes(name)
		? collapsedGroups.value.filter((item) => item !== name)
		: [...collapsedGroups.value, name]
	localStorage.setItem(COLLAPSED, JSON.stringify(collapsedGroups.value))
}
