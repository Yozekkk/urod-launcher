import test from 'node:test'
import assert from 'node:assert/strict'
import { applyLook, makeLook, MAX_LOOKS, putLook, readLooks } from '../src/looks.ts'
import {
	applyCustomization,
	defaults,
	fields,
	normalizeCustomization,
	presets,
	applyPreset,
	randomLook,
	validateCustomization,
} from '../src/customization.ts'

test('the panel omits obsolete home controls and options with their own settings', () => {
	assert.equal(fields.length, 49)
	assert.deepEqual(new Set(fields.map((field) => field.key)).size, 49)
	assert.deepEqual(
		new Set(Object.keys(defaults).filter((key) => !fields.some((field) => field.key === key))),
		new Set(['homeOrder', 'showServer', 'performance', 'newYear']),
	)
	assert.deepEqual(validateCustomization(JSON.parse(JSON.stringify(defaults))), defaults)
	assert.deepEqual(normalizeCustomization({ theme: 'invalid' }), defaults)
	assert.equal(
		normalizeCustomization({ fontFamily: 'Inter', theme: 'invalid' }).fontFamily,
		'Inter',
	)
	assert.equal(normalizeCustomization({ fontFamily: 'Geologica' }).fontFamily, 'Geologica')
	assert.throws(() => validateCustomization({ unknown: true }), /неизвестные/)
	assert.throws(
		() => validateCustomization({ customBackground: 'javascript:alert(1)' }),
		/изображение/,
	)
	assert.throws(() => validateCustomization({ fontSize: 999 }), /Размер текста/)
})

test('theme, color, layout and motion change rendered root immediately', () => {
	const styles = new Map()
	const root = {
		dataset: {},
		style: { setProperty: (key, value) => styles.set(key, value) },
		lang: '',
	}
	globalThis.document = { documentElement: root }
	globalThis.matchMedia = () => ({ matches: true })
	applyCustomization({
		...defaults,
		theme: 'system',
		palette: 'custom',
		accentCustom: '#123456',
		backgroundType: 'solid',
		reducedMotion: true,
		density: 'compact',
		libraryColumns: 4,
		language: 'en',
	})
	assert.equal(root.dataset.theme, 'light')
	assert.equal(root.dataset.density, 'compact')
	assert.equal(root.lang, 'en')
	assert.equal(styles.get('--accent-custom'), '#123456')
	assert.equal(styles.get('--ui-columns'), '4')
	assert.equal(styles.get('--ui-motion'), '0')
	assert.equal(styles.get('--ui-bg-overlay'), '#00000000')
})

test('previous home order keeps other saved customization values', () => {
	const migrated = validateCustomization({ ...defaults, homeOrder: 'academy-first', fontSize: 16 })
	assert.equal(migrated.homeOrder, 'community-first')
	assert.equal(migrated.fontSize, 16)
})

test('all customization values survive validation and normalization together', () => {
	const changed = { ...defaults }
	for (const field of fields) {
		const current = changed[field.key]
		if (field.kind === 'select')
			changed[field.key] = field.options.find((option) => option !== current)
		if (field.kind === 'range') changed[field.key] = current === field.min ? field.max : field.min
		if (field.kind === 'color') changed[field.key] = '#123456'
		if (field.kind === 'toggle') changed[field.key] = !current
	}
	changed.customBackground = 'data:image/png;base64,YWJj'
	changed.homeOrder = 'server-first'
	changed.showServer = false
	changed.performance = 'high'
	changed.newYear = true
	assert.equal(Object.keys(changed).length, 53)
	assert.deepEqual(validateCustomization(changed), changed)
	assert.deepEqual(normalizeCustomization(changed), changed)
})

test('a higher animation speed makes animations shorter', () => {
	const styles = new Map()
	globalThis.document = {
		documentElement: {
			dataset: {},
			style: { setProperty: (key, value) => styles.set(key, value) },
			lang: '',
		},
	}
	applyCustomization({ ...defaults, animationSpeed: 2 })
	assert.equal(styles.get('--ui-motion'), '0.5')
	applyCustomization({ ...defaults, animationSpeed: 0.5 })
	assert.equal(styles.get('--ui-motion'), '2')
})

test('options that need another option say so', () => {
	const idle = (key, value) => fields.find((field) => field.key === key).idle(value)
	assert.ok(idle('accentCustom', defaults))
	assert.equal(idle('accentCustom', { ...defaults, palette: 'custom' }), '')
	assert.ok(idle('backgroundSize', { ...defaults, backgroundType: 'gradient' }))
	assert.equal(idle('backgroundDim', { ...defaults, backgroundType: 'gradient' }), '')
	assert.ok(idle('libraryColumns', { ...defaults, libraryView: 'list' }))
})

test('ready and random looks contain only valid values', () => {
	for (const name of Object.keys(presets))
		assert.doesNotThrow(() => validateCustomization(applyPreset(defaults, name)), name)
	const current = { ...defaults, fontSize: 17, startPage: 'gallery', reducedMotion: true }
	for (const value of [0, 0.3, 0.6, 0.999]) {
		const look = randomLook(current, () => value)
		assert.deepEqual(validateCustomization(look), look)
		assert.equal(look.fontSize, 17)
		assert.equal(look.startPage, 'gallery')
		assert.equal(look.reducedMotion, true)
	}
})

test('saved looks keep only changes, never the picture, and replace by name', () => {
	const image = 'data:image/png;base64,YWJj'
	const current = { ...defaults, palette: 'pink', customBackground: image, performance: 'low' }
	const look = makeLook('  Вечер ', current)
	assert.deepEqual(look, { name: 'Вечер', customization: { palette: 'pink' } })
	const applied = applyLook({ ...defaults, customBackground: image, performance: 'high' }, look)
	assert.equal(applied.palette, 'pink')
	assert.equal(applied.customBackground, image)
	assert.equal(applied.performance, 'high')
	const replaced = putLook([look], { name: 'Вечер', customization: { palette: 'cyan' } })
	assert.equal(replaced.length, 1)
	assert.equal(replaced[0].customization.palette, 'cyan')
	let looks = []
	for (let index = 0; index < 30; index++) looks = putLook(looks, makeLook(`№${index}`, current))
	assert.equal(looks.length, MAX_LOOKS)
	assert.deepEqual(readLooks([look, null, { name: 5 }, { name: 'x' }]), [look])
})
