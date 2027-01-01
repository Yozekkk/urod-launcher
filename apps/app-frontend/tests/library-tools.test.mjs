import assert from 'node:assert/strict'
import test from 'node:test'

import { readShortcut, searchCommands } from '../src/commands.ts'
import { contentListText } from '../src/content-list.ts'
import { placeTooltip } from '../src/floating.ts'
import { instanceMenu } from '../src/instance-menu.ts'
import { jvmPreset, jvmPresets } from '../src/jvm-presets.ts'
import {
	defaultLibraryFilter,
	groupInstances,
	groupNames,
	playtimeLabel,
	selectInstances,
} from '../src/library-view.ts'
import { analyzeLog } from '../src/log-analysis.ts'
import { fileSize } from '../src/sizes.ts'

const instance = (name, extra = {}) => ({
	id: name,
	name,
	kind: 'custom',
	status: 'ready',
	loader: 'fabric',
	game_version: '1.21.1',
	...extra,
})
const names = (items) => items.map((item) => item.name)

test('favourites lead every sorting and have their own filter', () => {
	const list = [
		instance('А', { played_ms: 10 }),
		instance('Б', { favorite: true }),
		instance('В', { played_ms: 90 }),
	]
	assert.deepEqual(names(selectInstances(list, defaultLibraryFilter)), ['Б', 'А', 'В'])
	assert.deepEqual(names(selectInstances(list, { ...defaultLibraryFilter, sort: 'played' })), [
		'Б',
		'В',
		'А',
	])
	assert.deepEqual(names(selectInstances(list, { ...defaultLibraryFilter, state: 'favorite' })), [
		'Б',
	])
})
test('groups are sorted, ungrouped instances are last, notes are searchable', () => {
	const list = [
		instance('Один'),
		instance('Два', { group: 'Техника', notes: 'база на 100 64' }),
		instance('Три', { group: 'Магия' }),
	]
	assert.deepEqual(
		groupInstances(list).map((group) => [group.name, names(group.instances)]),
		[
			['Магия', ['Три']],
			['Техника', ['Два']],
			[null, ['Один']],
		],
	)
	assert.deepEqual(groupNames(list), ['Магия', 'Техника'])
	assert.deepEqual(names(selectInstances(list, { ...defaultLibraryFilter, query: 'база' })), [
		'Два',
	])
})
test('play time and sizes are short and readable', () => {
	assert.equal(playtimeLabel(undefined), '')
	assert.equal(playtimeLabel(59_000), '')
	assert.equal(playtimeLabel(5 * 60_000), '5 мин')
	assert.equal(playtimeLabel(90 * 60_000), '1,5 ч')
	assert.equal(playtimeLabel(2 * 3_600_000), '2 ч')
	assert.equal(playtimeLabel(125 * 3_600_000), '125 ч')
	assert.equal(fileSize(0), '0 Б')
	assert.equal(fileSize(1536), '1,5 КБ')
	assert.equal(fileSize(5 * 1024 ** 3), '5 ГБ')
})
test('the menu offers favourites and notes even while the game runs', () => {
	const items = instanceMenu(instance('А', { status: 'running', favorite: true }), {
		busy: false,
		hasAccount: true,
	})
	const find = (id) => items.find((item) => item.id === id)
	assert.equal(find('favorite').label, 'Убрать из избранного')
	assert.equal(find('details').disabled, undefined)
	assert.ok(find('shortcut'))
})
test('shortcuts use physical keys and leave other combinations alone', () => {
	const key = (code, extra = {}) => ({
		code,
		ctrlKey: true,
		metaKey: false,
		altKey: false,
		shiftKey: false,
		...extra,
	})
	assert.deepEqual(readShortcut(key('KeyK')), { type: 'search' })
	assert.deepEqual(readShortcut(key('KeyN')), { type: 'create' })
	assert.deepEqual(readShortcut(key('Digit3')), { type: 'page', index: 2 })
	assert.equal(readShortcut(key('KeyK', { ctrlKey: false })), null)
	assert.equal(readShortcut(key('KeyK', { shiftKey: true })), null)
	assert.equal(readShortcut(key('Digit6')), null)
})
test('quick search needs every word and prefers names that start with it', () => {
	const commands = ['Открыть Лес', 'Лес', 'Город'].map((label) => ({
		id: label,
		label,
		words: 'сборка',
		run() {},
	}))
	assert.deepEqual(
		searchCommands(commands, 'лес').map((command) => command.label),
		['Лес', 'Открыть Лес'],
	)
	assert.deepEqual(
		searchCommands(commands, 'сборка город').map((command) => command.label),
		['Город'],
	)
	assert.equal(searchCommands(commands, '').length, 3)
	assert.equal(searchCommands(commands, 'нет').length, 0)
})
test('the mod list is grouped, linked and marks disabled files', () => {
	const content = [
		{ kind: 'mod', name: 'Sodium', version_number: '0.6', enabled: true, project_id: 'AANobbMI' },
		{ kind: 'mod', name: '[A] Мод', enabled: false, project_id: 'abc' },
		{ kind: 'shader', name: 'Шейдер', enabled: true },
	]
	assert.equal(
		contentListText(content, 'text'),
		'Моды (2):\n[A] Мод (выключен)\nSodium 0.6\n\nШейдеры (1):\nШейдер',
	)
	const markdown = contentListText(content, 'markdown')
	assert.match(markdown, /- \[Sodium\]\(https:\/\/modrinth\.com\/project\/AANobbMI\) 0\.6/)
	assert.match(markdown, /- \[\\\[A\\\] Мод\]/)
})
test('known crash messages get advice and ordinary lines do not', () => {
	const ids = (...lines) => analyzeLog(lines).map((hint) => hint.id)
	assert.deepEqual(ids('java.lang.OutOfMemoryError: Java heap space'), ['memory'])
	assert.deepEqual(
		ids('[main/ERROR]: Incompatible mods found!', "Mod 'X' requires version 2 of fabric-api"),
		['dependency'],
	)
	assert.deepEqual(ids('#  EXCEPTION_ACCESS_VIOLATION (0xc0000005) at pc=0x0'), ['driver'])
	assert.deepEqual(ids('GLFW error 65542: WGL: The driver does not appear to support OpenGL'), [
		'graphics',
	])
	assert.deepEqual(
		ids(
			'[Render thread/INFO]: Setting user: Player',
			'[main/WARN]: Mod sodium requires a newer driver',
			'[Server thread/INFO]: Saving chunks for level',
		),
		[],
	)
})
test('JVM presets are recognised and own arguments stay own', () => {
	for (const preset of jvmPresets) assert.equal(jvmPreset(preset.arguments), preset.value)
	assert.equal(jvmPreset('  -XX:+UseZGC  '), 'zgc')
	assert.equal(jvmPreset('-Dfoo=bar'), 'custom')
})
test('tooltips can open to the left of a rail on the right side', () => {
	const tip = placeTooltip(
		{ left: 1200, top: 100, width: 42, height: 42 },
		{ width: 120, height: 30 },
		{ width: 1280, height: 720 },
		'left',
	)
	assert.ok(tip.left + 120 < 1200)
	assert.equal(tip.origin, 'right center')
})
