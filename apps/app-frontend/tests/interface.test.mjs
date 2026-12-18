import assert from 'node:assert/strict'
import test from 'node:test'

import { placeAtPointer, placeTooltip, placeUnder } from '../src/floating.ts'
import { instanceMenu } from '../src/instance-menu.ts'
import {
	defaultLibraryFilter,
	gameVersions,
	hasActiveFilter,
	quickInstances,
	selectInstances,
} from '../src/library-view.ts'
import { createNotifications, NOTICE_MS } from '../src/notifications.ts'
import { relativeTime } from '../src/relative-time.ts'
import { canonicalLauncherHash, parseLauncherRoute } from '../src/routes.ts'
import { isSlimSkin } from '../src/skins/files.ts'

const instance = (name, extra = {}) => ({
	id: name,
	name,
	kind: 'custom',
	status: 'ready',
	loader: 'fabric',
	game_version: '1.21.1',
	last_played: null,
	mod_count: 0,
	...extra,
})
const list = [
	instance('Бета', { last_played: 5, game_version: '1.9.4', mod_count: 3 }),
	instance('альфа', { loader: 'forge', status: 'running', mod_count: 9 }),
	instance('Сервер', { kind: 'official', manifest_version: null }),
	instance('Гамма', { last_played: 8, status: 'pending' }),
]
const names = (items) => items.map((item) => item.name)
const select = (filter) => names(selectInstances(list, { ...defaultLibraryFilter, ...filter }))

test('library filters combine and never change the source list', () => {
	const before = names(list)
	assert.deepEqual(select({ query: ' АЛЬ ' }), ['альфа'])
	assert.deepEqual(select({ loader: 'fabric', version: '1.21.1' }), ['Гамма', 'Сервер'])
	assert.deepEqual(select({ state: 'running' }), ['альфа'])
	assert.deepEqual(select({ state: 'ready' }), ['Бета'])
	assert.deepEqual(select({ state: 'attention' }), ['Гамма', 'Сервер'])
	assert.deepEqual(names(list), before)
})
test('library sorting treats versions as numbers', () => {
	assert.deepEqual(select({ sort: 'recent' }).slice(0, 2), ['Гамма', 'Бета'])
	assert.equal(select({ sort: 'version' }).at(-1), 'Бета')
	assert.equal(select({ sort: 'mods' })[0], 'альфа')
	assert.deepEqual(gameVersions(list), ['1.21.1', '1.9.4'])
})
test('only narrowing filters count as active', () => {
	assert.equal(hasActiveFilter({ ...defaultLibraryFilter, sort: 'mods' }), false)
	assert.equal(hasActiveFilter({ ...defaultLibraryFilter, query: '  ' }), false)
	assert.equal(hasActiveFilter({ ...defaultLibraryFilter, state: 'ready' }), true)
})
test('sidebar shows recently played instances first', () => {
	assert.deepEqual(names(quickInstances(list)), ['Гамма', 'Бета', 'альфа', 'Сервер'])
})
test('instance menu follows the state of the instance', () => {
	const find = (items, id) => items.find((item) => item.id === id)
	const state = { busy: false, hasAccount: true }
	assert.equal(instanceMenu(list[0], state)[0].id, 'play')
	assert.equal(instanceMenu(list[0], { ...state, hasAccount: false })[0].disabled, true)
	const running = instanceMenu(list[1], state)
	assert.equal(running[0].id, 'stop')
	assert.equal(find(running, 'delete').disabled, true)
	assert.equal(find(running, 'folder').disabled, undefined)
	assert.equal(instanceMenu(list[3], state)[0].id, 'install')
	assert.equal(find(instanceMenu(list[0], { ...state, opened: true }), 'open'), undefined)
})
test('menus and tooltips stay inside the window', () => {
	const view = { width: 860, height: 620 }
	const menu = { width: 200, height: 300 }
	assert.deepEqual(placeAtPointer(100, 100, menu, view), {
		left: 100,
		top: 100,
		origin: '0px 0px',
	})
	const corner = placeAtPointer(850, 610, menu, view)
	assert.ok(corner.left + menu.width <= view.width && corner.top + menu.height <= view.height)
	const trigger = { left: 10, top: 580, width: 100, height: 24 }
	assert.ok(placeUnder(trigger, menu, view).top < trigger.top)
	const tip = placeTooltip(trigger, { width: 60, height: 80 }, view, 'right')
	assert.ok(tip.top + 80 <= view.height)
})
test('notifications merge repeats, pause and stay bounded', (t) => {
	t.mock.timers.enable({ apis: ['setTimeout', 'Date'] })
	const queue = createNotifications()
	const id = queue.notify({ text: 'Сохранено' })
	assert.equal(queue.notify({ text: 'Сохранено' }), id)
	assert.equal(queue.items[0].count, 2)
	t.mock.timers.tick(NOTICE_MS - 1000)
	queue.pause(id)
	t.mock.timers.tick(60_000)
	assert.equal(queue.items.length, 1)
	queue.resume(id)
	t.mock.timers.tick(1000)
	assert.equal(queue.items.length, 0)
	for (let index = 0; index < 9; index++) queue.notify({ text: `№${index}` })
	assert.equal(queue.items.length, 4)
	assert.equal(queue.items.at(-1).text, '№8')
})
test('relative dates are readable and unknown dates are empty', () => {
	const now = Date.parse('2026-12-16T12:00:00Z')
	assert.equal(relativeTime('2026-12-15T11:00:00Z', now), 'вчера')
	assert.equal(relativeTime('2026-11-25T12:00:00Z', now), '3 недели назад')
	assert.equal(relativeTime('2026-12-17T12:00:00Z', now), 'в эту минуту')
	assert.equal(relativeTime('', now), '')
})
test('account sections are routed and old skin links still work', () => {
	assert.deepEqual(parseLauncherRoute('#/accounts/skins'), { page: 'accounts', detail: 'skins' })
	assert.deepEqual(parseLauncherRoute('#/accounts/unknown'), { page: 'accounts', detail: null })
	assert.equal(canonicalLauncherHash('#/accounts/statistics'), '#/accounts/statistics')
	assert.equal(parseLauncherRoute('#/skins').page, 'accounts')
})
test('slim skins are recognised by the transparent arm columns', () => {
	const pixels = (alpha) => Uint8Array.from({ length: 96 }, (_, i) => (i % 4 === 3 ? alpha : 9))
	assert.equal(isSlimSkin(64, 64, pixels(0)), true)
	assert.equal(isSlimSkin(64, 64, pixels(255)), false)
	assert.equal(isSlimSkin(64, 32, pixels(0)), false)
})
