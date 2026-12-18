import type { Instance, Loader } from './game-api.ts'

export type LibrarySort = 'name' | 'recent' | 'version' | 'mods'
export type LibraryFilter = {
	query: string
	sort: LibrarySort
	loader: Loader | 'all'
	version: string
	state: 'all' | 'ready' | 'running' | 'attention'
}
export const librarySorts: { value: LibrarySort; label: string }[] = [
	{ value: 'name', label: 'Название' },
	{ value: 'recent', label: 'Последний запуск' },
	{ value: 'version', label: 'Версия игры' },
	{ value: 'mods', label: 'Количество модов' },
]
export const libraryStates: { value: LibraryFilter['state']; label: string }[] = [
	{ value: 'all', label: 'Любое состояние' },
	{ value: 'ready', label: 'Готовы к игре' },
	{ value: 'running', label: 'Запущены' },
	{ value: 'attention', label: 'Нужна установка' },
]
export const defaultLibraryFilter: LibraryFilter = {
	query: '',
	sort: 'name',
	loader: 'all',
	version: 'all',
	state: 'all',
}

export function isReady(instance: Pick<Instance, 'status' | 'kind' | 'manifest_version'>): boolean {
	return (
		instance.status === 'ready' && (instance.kind !== 'official' || !!instance.manifest_version)
	)
}
/** Order of the sidebar list: the most recently played first, never played ones by name. */
export function quickInstances(instances: readonly Instance[]): Instance[] {
	return [...instances].sort(
		(a, b) => (b.last_played || 0) - (a.last_played || 0) || a.name.localeCompare(b.name, 'ru'),
	)
}
export function compareGameVersions(a: string, b: string): number {
	return a.localeCompare(b, 'en', { numeric: true })
}
export function gameVersions(instances: readonly Instance[]): string[] {
	return [...new Set(instances.map((instance) => instance.game_version))].sort((a, b) =>
		compareGameVersions(b, a),
	)
}
export function instanceLoaders(instances: readonly Instance[]): Loader[] {
	return [...new Set(instances.map((instance) => instance.loader))].sort()
}
export function selectInstances(instances: readonly Instance[], filter: LibraryFilter): Instance[] {
	const query = filter.query.trim().toLocaleLowerCase('ru')
	const byName = (a: Instance, b: Instance) => a.name.localeCompare(b.name, 'ru')
	const compare: Record<LibrarySort, (a: Instance, b: Instance) => number> = {
		name: byName,
		recent: (a, b) => (b.last_played || 0) - (a.last_played || 0) || byName(a, b),
		version: (a, b) => compareGameVersions(b.game_version, a.game_version) || byName(a, b),
		mods: (a, b) => (b.mod_count || 0) - (a.mod_count || 0) || byName(a, b),
	}
	return instances
		.filter(
			(instance) =>
				(!query || instance.name.toLocaleLowerCase('ru').includes(query)) &&
				(filter.loader === 'all' || instance.loader === filter.loader) &&
				(filter.version === 'all' || instance.game_version === filter.version) &&
				(filter.state === 'all' ||
					(filter.state === 'running'
						? instance.status === 'running'
						: filter.state === 'ready'
							? isReady(instance)
							: instance.status !== 'running' && !isReady(instance))),
		)
		.sort(compare[filter.sort])
}
export function hasActiveFilter(filter: LibraryFilter): boolean {
	return (
		!!filter.query.trim() ||
		filter.loader !== 'all' ||
		filter.version !== 'all' ||
		filter.state !== 'all'
	)
}

const modPluralRules = new Intl.PluralRules('ru')
export function modCountLabel(count: number): string {
	const labels: Record<string, string> = { one: 'мод', few: 'мода', many: 'модов', other: 'модов' }
	return `${count} ${labels[modPluralRules.select(count)]}`
}
