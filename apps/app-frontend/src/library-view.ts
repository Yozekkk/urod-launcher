import type { Instance, Loader } from './game-api.ts'

export type LibrarySort = 'name' | 'recent' | 'played' | 'version' | 'mods'
export type LibraryFilter = {
	query: string
	sort: LibrarySort
	loader: Loader | 'all'
	version: string
	state: 'all' | 'favorite' | 'ready' | 'running' | 'attention'
}
export const librarySorts: { value: LibrarySort; label: string }[] = [
	{ value: 'name', label: 'Название' },
	{ value: 'recent', label: 'Последний запуск' },
	{ value: 'played', label: 'Время в игре' },
	{ value: 'version', label: 'Версия игры' },
	{ value: 'mods', label: 'Количество модов' },
]
export const libraryStates: { value: LibraryFilter['state']; label: string }[] = [
	{ value: 'all', label: 'Любое состояние' },
	{ value: 'favorite', label: 'Избранные' },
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
		played: (a, b) => (b.played_ms || 0) - (a.played_ms || 0) || byName(a, b),
		version: (a, b) => compareGameVersions(b.game_version, a.game_version) || byName(a, b),
		mods: (a, b) => (b.mod_count || 0) - (a.mod_count || 0) || byName(a, b),
	}
	return instances
		.filter(
			(instance) =>
				(!query ||
					[instance.name, instance.group || '', instance.notes || ''].some((text) =>
						text.toLocaleLowerCase('ru').includes(query),
					)) &&
				(filter.loader === 'all' || instance.loader === filter.loader) &&
				(filter.version === 'all' || instance.game_version === filter.version) &&
				(filter.state === 'all' ||
					(filter.state === 'favorite'
						? !!instance.favorite
						: filter.state === 'running'
							? instance.status === 'running'
							: filter.state === 'ready'
								? isReady(instance)
								: instance.status !== 'running' && !isReady(instance))),
		)
		.sort(
			(a, b) =>
				Number(b.favorite || false) - Number(a.favorite || false) || compare[filter.sort](a, b),
		)
}
export type InstanceGroup = { name: string | null; instances: Instance[] }
/** Named groups in alphabetical order; instances without a group stay at the end. */
export function groupInstances(instances: readonly Instance[]): InstanceGroup[] {
	const groups = new Map<string | null, Instance[]>()
	for (const instance of instances) {
		const name = instance.group || null
		groups.set(name, [...(groups.get(name) || []), instance])
	}
	return [...groups]
		.map(([name, items]) => ({ name, instances: items }))
		.sort((a, b) =>
			a.name === null ? 1 : b.name === null ? -1 : a.name.localeCompare(b.name, 'ru'),
		)
}
export function groupNames(instances: readonly Instance[]): string[] {
	return groupInstances(instances).flatMap((group) => group.name || [])
}
/** Short play time for a card. Less than a minute is not worth showing. */
export function playtimeLabel(milliseconds = 0): string {
	const minutes = Math.floor(milliseconds / 60_000)
	if (minutes < 1) return ''
	if (minutes < 60) return `${minutes} мин`
	const hours = minutes / 60
	return `${hours < 10 ? hours.toFixed(1).replace('.', ',').replace(',0', '') : Math.floor(hours)} ч`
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
