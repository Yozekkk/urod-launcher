import type { ContentKind, Instance, SearchRequest } from '../game-api.ts'

/** State of the catalog. The address keeps it, so «Back» from a project returns the same list. */
export type CatalogFilters = {
	kind: ContentKind
	query: string
	versions: string[]
	loaders: string[]
	categories: string[]
	/** Categories and loaders that must be absent. */
	excluded: string[]
	environments: string[]
	openSource: boolean
	sort: string
	limit: number
	page: number
	/** Id of the instance that receives installed projects. */
	instance: string
	/** Filters of the instance that the user switched off. */
	unlocked: string[]
	hideInstalled: boolean
}
export type Lock = 'version' | 'loader'
export const pageSizes = [10, 20, 50]
export const sorts = [
	{ value: 'relevance', label: 'По актуальности' },
	{ value: 'downloads', label: 'По загрузкам' },
	{ value: 'follows', label: 'По подписчикам' },
	{ value: 'newest', label: 'Сначала новые' },
	{ value: 'updated', label: 'По обновлению' },
]
/** The backend refuses longer lists; the page hides what does not fit. */
export const MAX_EXCLUDED = 150

export function emptyFilters(): CatalogFilters {
	return {
		kind: 'mod',
		query: '',
		versions: [],
		loaders: [],
		categories: [],
		excluded: [],
		environments: [],
		openSource: false,
		sort: 'relevance',
		limit: 20,
		page: 1,
		instance: '',
		unlocked: [],
		hideInstalled: false,
	}
}
const kinds = ['mod', 'modpack', 'resourcepack', 'shader']

export function parseFilters(hash: string): CatalogFilters {
	const params = new URLSearchParams(hash.split('?')[1] || '')
	const list = (key: string) => [...new Set(params.getAll(key).filter(Boolean))]
	const one = (key: string, allowed: string[], fallback: string) => {
		const value = params.get(key) || ''
		return allowed.includes(value) ? value : fallback
	}
	return {
		kind: one('type', kinds, 'mod') as ContentKind,
		query: params.get('q') || '',
		versions: list('version'),
		loaders: list('loader'),
		categories: list('category'),
		excluded: list('not'),
		environments: list('side').filter((side) => side === 'client' || side === 'server'),
		openSource: params.has('open'),
		sort: one(
			'sort',
			sorts.map((sort) => sort.value),
			'relevance',
		),
		limit: Number(one('limit', pageSizes.map(String), '20')),
		page: Math.max(1, Number.parseInt(params.get('page') || '1', 10) || 1),
		instance: params.get('instance') || '',
		unlocked: list('free'),
		hideInstalled: params.has('hide'),
	}
}
export function filtersQuery(filters: CatalogFilters): string {
	const params = new URLSearchParams()
	const add = (key: string, values: string[]) =>
		values.forEach((value) => params.append(key, value))
	if (filters.kind !== 'mod') params.set('type', filters.kind)
	if (filters.query) params.set('q', filters.query)
	add('version', filters.versions)
	add('loader', filters.loaders)
	add('category', filters.categories)
	add('not', filters.excluded)
	add('side', filters.environments)
	if (filters.openSource) params.set('open', '1')
	if (filters.sort !== 'relevance') params.set('sort', filters.sort)
	if (filters.limit !== 20) params.set('limit', String(filters.limit))
	if (filters.page > 1) params.set('page', String(filters.page))
	if (filters.instance) params.set('instance', filters.instance)
	add('free', filters.unlocked)
	if (filters.hideInstalled) params.set('hide', '1')
	return params.size ? `?${params}` : ''
}

/** What the instance itself demands, or null when the user is free to choose. */
export function lockedValue(
	filters: CatalogFilters,
	instance: Instance | undefined,
	lock: Lock,
): string | null {
	if (!instance || filters.unlocked.includes(lock)) return null
	if (lock === 'version') return instance.game_version
	return filters.kind === 'mod' && instance.loader !== 'vanilla' ? instance.loader : null
}
export function searchRequest(
	filters: CatalogFilters,
	instance: Instance | undefined,
	installed: Iterable<string>,
	channel: 'stable' | 'beta',
): SearchRequest {
	const version = lockedValue(filters, instance, 'version')
	const loader = lockedValue(filters, instance, 'loader')
	const sides = filters.kind === 'mod' || filters.kind === 'modpack'
	return {
		query: filters.query.trim(),
		kind: filters.kind,
		game_versions: version ? [version] : filters.versions,
		loaders: loader ? [loader] : filters.loaders,
		categories: filters.categories,
		excluded_categories: loader
			? filters.excluded.filter((tag) => tag !== loader)
			: filters.excluded,
		excluded_projects:
			instance && filters.hideInstalled ? [...installed].slice(0, MAX_EXCLUDED) : [],
		environments: sides ? filters.environments : [],
		open_source: filters.openSource,
		sort: filters.sort,
		channel,
		offset: (filters.page - 1) * filters.limit,
		limit: filters.limit,
	}
}
export function hasFilters(filters: CatalogFilters): boolean {
	return (
		!!filters.query ||
		filters.openSource ||
		[
			filters.versions,
			filters.loaders,
			filters.categories,
			filters.excluded,
			filters.environments,
		].some((list) => list.length > 0)
	)
}
/** A click includes a tag or clears it; the exclude button does the same for the other list. */
export function toggleTag(
	included: string[],
	excluded: string[],
	tag: string,
	exclude = false,
): { included: string[]; excluded: string[] } {
	const without = (list: string[]) => list.filter((value) => value !== tag)
	const used = exclude ? excluded.includes(tag) : included.includes(tag) || excluded.includes(tag)
	const next = { included: without(included), excluded: without(excluded) }
	if (!used) next[exclude ? 'excluded' : 'included'].push(tag)
	return next
}
export function pageCount(total: number, limit: number): number {
	return Math.max(1, Math.ceil(total / limit))
}
/**
 * Page buttons; null is a gap. Same window as Modrinth's `packages/ui/src/components/base/Pagination.vue`
 * (Copyright Rinth, Inc. and contributors, GPL-3.0-only): the first page, the current pair, the last page.
 */
export function pageButtons(current: number, last: number): (number | null)[] {
	const start = current >= last ? Math.max(1, last - 1) : current
	const end = Math.min(last, start + 1)
	const buttons: (number | null)[] = []
	if (start > 1) buttons.push(1)
	if (start > 2) buttons.push(null)
	for (let page = start; page <= end; page++) buttons.push(page)
	if (end < last - 1) buttons.push(null)
	if (end < last) buttons.push(last)
	return buttons
}
