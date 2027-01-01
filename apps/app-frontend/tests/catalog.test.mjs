import test from 'node:test'
import assert from 'node:assert/strict'
import {
	MAX_EXCLUDED,
	emptyFilters,
	filtersQuery,
	hasFilters,
	pageButtons,
	pageCount,
	parseFilters,
	searchRequest,
	toggleTag,
} from '../src/catalog/filters.ts'
import { cardTags, environmentOf, groupCategories } from '../src/catalog/tags.ts'

const instance = { id: 'local', game_version: '1.21.1', loader: 'fabric' }

test('the catalog address keeps every filter', () => {
	const filters = {
		kind: 'shader',
		query: 'a & b',
		versions: ['1.21.1', '1.20.1'],
		loaders: ['iris'],
		categories: ['magic'],
		excluded: ['cursed'],
		environments: ['client'],
		openSource: true,
		sort: 'downloads',
		limit: 50,
		page: 3,
		instance: 'local',
		unlocked: ['version'],
		hideInstalled: true,
	}
	assert.deepEqual(parseFilters(`#/content${filtersQuery(filters)}`), filters)
	assert.equal(filtersQuery(emptyFilters()), '')
})
test('older links open and unknown values are ignored', () => {
	const old = parseFilters('#/content?instance=local&version=1.21.1&loader=fabric&q=map')
	assert.deepEqual(
		[old.instance, old.versions, old.loaders, old.query],
		['local', ['1.21.1'], ['fabric'], 'map'],
	)
	assert.deepEqual(
		parseFilters('#/content?type=plugin&sort=x&limit=9999&page=-4&side=moon'),
		emptyFilters(),
	)
})
test('an instance sets the version and loader until they are unlocked', () => {
	const filters = {
		...emptyFilters(),
		instance: 'local',
		versions: ['1.12.2'],
		excluded: ['fabric'],
	}
	const locked = searchRequest(filters, instance, [], 'stable')
	assert.deepEqual(
		[locked.game_versions, locked.loaders, locked.excluded_categories],
		[['1.21.1'], ['fabric'], []],
	)
	const free = searchRequest(
		{ ...filters, unlocked: ['version', 'loader'] },
		instance,
		[],
		'stable',
	)
	assert.deepEqual([free.game_versions, free.loaders], [['1.12.2'], []])
	const packs = searchRequest({ ...filters, kind: 'resourcepack' }, instance, [], 'stable')
	assert.deepEqual(packs.loaders, [])
})
test('installed projects are excluded on request, within the limit', () => {
	const installed = Array.from({ length: MAX_EXCLUDED + 5 }, (_, index) => `p${index}`)
	const filters = { ...emptyFilters(), instance: 'local', page: 3 }
	assert.equal(searchRequest(filters, instance, installed, 'beta').excluded_projects.length, 0)
	const request = searchRequest({ ...filters, hideInstalled: true }, instance, installed, 'beta')
	assert.equal(request.excluded_projects.length, MAX_EXCLUDED)
	assert.equal(request.offset, 40)
})
test('a tag is included, excluded or free, never both', () => {
	assert.deepEqual(toggleTag([], [], 'magic'), { included: ['magic'], excluded: [] })
	assert.deepEqual(toggleTag(['magic'], [], 'magic', true), { included: [], excluded: ['magic'] })
	assert.deepEqual(toggleTag([], ['magic'], 'magic'), { included: [], excluded: [] })
	assert.equal(hasFilters({ ...emptyFilters(), excluded: ['magic'] }), true)
	assert.equal(hasFilters({ ...emptyFilters(), instance: 'local' }), false)
})
test('pages show the first, current and last buttons', () => {
	assert.equal(pageCount(0, 20), 1)
	assert.equal(pageCount(41, 20), 3)
	assert.deepEqual(pageButtons(1, 1), [1])
	assert.deepEqual(pageButtons(1, 9), [1, 2, null, 9])
	assert.deepEqual(pageButtons(5, 9), [1, null, 5, 6, null, 9])
	assert.deepEqual(pageButtons(9, 9), [1, null, 8, 9])
})
test('categories are grouped and resolutions are ordered by size', () => {
	const groups = groupCategories([
		{ name: '128x', header: 'resolutions' },
		{ name: 'magic', header: 'categories' },
		{ name: '16x', header: 'resolutions' },
	])
	assert.deepEqual(groups[0].tags, ['16x', '128x'])
	assert.equal(groups[1].title, 'Категории')
})
test('a card lists categories before loaders and names where the project runs', () => {
	const hit = {
		categories: ['fabric', 'magic', 'forge', 'food'],
		display_categories: ['fabric', 'magic'],
		client_side: 'required',
		server_side: 'unsupported',
	}
	assert.deepEqual(cardTags(hit, false, 5).shown, ['magic', 'fabric'])
	assert.deepEqual(cardTags(hit, true, 5).shown, ['magic'])
	assert.equal(environmentOf(hit).text, 'Клиент')
	assert.equal(environmentOf({}), null)
})
