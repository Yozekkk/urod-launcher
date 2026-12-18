import assert from 'node:assert/strict'
import test from 'node:test'

import { blurRadius, boxBlur } from '../src/gallery/blur.ts'
import { hexToHsv, hsvToHex, parseHex, rememberColor } from '../src/gallery/color.ts'
import {
	arrowHead,
	boundsOf,
	clampView,
	constrain,
	fitView,
	limitSize,
	tilesAlong,
	zoomView,
} from '../src/gallery/geometry.ts'
import { History } from '../src/gallery/history.ts'
import { restoreSettings } from '../src/gallery/tools.ts'
import { levelFor } from '../src/gallery/pyramid.ts'

const near = (actual, expected, message) =>
	assert.ok(Math.abs(actual - expected) < 1e-9, `${message || ''} ${actual} ≠ ${expected}`)
const from = { x: 10, y: 10 }

test('Shift keeps proportions in every direction', () => {
	for (const to of [
		{ x: 60, y: 30 },
		{ x: -60, y: 30 },
		{ x: 20, y: -90 },
	]) {
		for (const [kind, shift] of [
			['rectangle', true],
			['ellipse', true],
			['square', false],
			['circle', false],
		]) {
			const end = constrain(kind, from, to, shift)
			near(Math.abs(end.x - from.x), Math.abs(end.y - from.y), kind)
			assert.equal(Math.sign(end.x - from.x), Math.sign(to.x - from.x))
			assert.equal(Math.sign(end.y - from.y), Math.sign(to.y - from.y))
		}
		const triangle = constrain('triangle', from, to, true)
		near(Math.abs(triangle.y - from.y) / Math.abs(triangle.x - from.x), Math.sqrt(3) / 2)
		assert.deepEqual(constrain('rectangle', from, to, false), to)
		assert.deepEqual(constrain('triangle', from, to, false), to)
	}
})
test('Shift turns lines and arrows in steps of 45°', () => {
	const flat = constrain('line', from, { x: 110, y: 22 }, true)
	near(flat.y, 10)
	near(flat.x, 110)
	const diagonal = constrain('arrow', from, { x: -70, y: 80 }, true)
	near(Math.abs(diagonal.x - 10), Math.abs(diagonal.y - 10))
	assert.equal(arrowHead(from, from, 8), null)
	const short = arrowHead(from, { x: 15, y: 10 }, 40)
	near(short.neck.x, 10, 'the head is not longer than the arrow')
})
test('zoom keeps the image point under the pointer', () => {
	const image = { x: 3840, y: 2160 }
	const stage = { x: 1200, y: 700 }
	let view = fitView(image, stage, 20)
	const at = { x: 300, y: 500 }
	const before = { x: (at.x - view.x) / view.scale, y: (at.y - view.y) / view.scale }
	for (const scale of [0.5, 2, 7.3, 1]) view = zoomView(view, scale, at)
	near((at.x - view.x) / view.scale, before.x)
	near((at.y - view.y) / view.scale, before.y)
})
test('the picture is centred when small and cannot be lost when large', () => {
	const image = { x: 100, y: 100 }
	const stage = { x: 400, y: 300 }
	assert.deepEqual(clampView({ scale: 1, x: -999, y: 999 }, image, stage, 10), {
		scale: 1,
		x: 150,
		y: 100,
	})
	const far = clampView({ scale: 10, x: -5000, y: 5000 }, image, stage, 10)
	assert.deepEqual(far, { scale: 10, x: 400 - 1000 - 10, y: 10 })
})
test('a stroke reaches every tile that it covers', () => {
	const tile = 256
	const a = { x: 30, y: 700 }
	const b = { x: 1900, y: 90 }
	const radius = 60
	const found = new Set()
	tilesAlong(a, b, radius, tile, 8, 5, (column, row) => found.add(`${column}:${row}`))
	for (let i = 0; i <= 4000; i++) {
		const t = i / 4000
		for (let angle = 0; angle < 16; angle++) {
			const x = a.x + (b.x - a.x) * t + Math.cos((angle * Math.PI) / 8) * radius
			const y = a.y + (b.y - a.y) * t + Math.sin((angle * Math.PI) / 8) * radius
			if (x < 0 || y < 0 || x >= 1920 || y >= 1080) continue
			assert.ok(found.has(`${Math.floor(x / tile)}:${Math.floor(y / tile)}`), `${x} ${y}`)
		}
	}
	assert.deepEqual(boundsOf([5, 9, 1, 20], 2), { left: -1, top: 7, right: 7, bottom: 22 })
})
test('blur really mixes pixels and keeps flat areas', () => {
	const width = 40
	const height = 30
	const data = new Uint8ClampedArray(width * height * 4).fill(255)
	for (let y = 0; y < height; y++)
		for (let x = 0; x < width; x++)
			for (let c = 0; c < 3; c++) data[(y * width + x) * 4 + c] = (x + y) % 2 ? 255 : 0
	boxBlur(data, width, height, 4)
	for (let i = 0; i < data.length; i += 4) {
		assert.ok(data[i] > 105 && data[i] < 150, `pixel ${i / 4}: ${data[i]}`)
		assert.equal(data[i + 3], 255)
	}
	const flat = new Uint8ClampedArray(width * height * 4).fill(77)
	boxBlur(flat, width, height, 90)
	assert.ok(flat.every((value) => value === 77))
	assert.ok(blurRadius(100, 3840) > blurRadius(100, 1920))
	assert.ok(blurRadius(80, 1920) > blurRadius(20, 1920))
})
test('colours survive conversion and only valid codes are accepted', () => {
	for (const color of ['#c12926', '#000000', '#ffffff', '#3b82f6', '#4fd16a', '#010203'])
		assert.equal(hsvToHex(hexToHsv(color)), color)
	assert.equal(parseHex(' F0a '), '#ff00aa')
	assert.equal(parseHex('#C12926'), '#c12926')
	for (const text of ['', '#12', 'zzzzzz', '#1234567', 'red']) assert.equal(parseHex(text), null)
	assert.deepEqual(rememberColor(['#111111', '#222222'], '#222222'), ['#222222', '#111111'])
	assert.equal(rememberColor(['1', '2', '3', '4', '5', '6'], '7').length, 6)
})
test('history knows what is undone, edited and saved', () => {
	const history = new History()
	const op = (type) => ({ type })
	assert.equal(history.dirty, false)
	const first = op('brush')
	const second = op('blur')
	history.push(first)
	history.push(second)
	assert.equal(history.dirty, true)
	history.markSaved(history.mark())
	assert.equal(history.dirty, false)
	assert.equal(history.undo(), second)
	assert.equal(history.dirty, true)
	assert.equal(history.redo(), second)
	assert.equal(history.dirty, false, 'the saved state is recognised again')
	history.push(op('clear'))
	assert.equal(history.edited, false)
	assert.equal(history.dirty, false)
	assert.deepEqual(history.active, [])
	history.undo()
	assert.deepEqual(history.active, [first, second])
	history.undo()
	const dropped = history.push(op('shape'))
	assert.equal(dropped.length, 2)
	assert.equal(history.canRedo, false)
})
test('a small view is painted from the nearest larger copy', () => {
	assert.equal(levelFor(2), 0)
	assert.equal(levelFor(1), 0)
	assert.equal(levelFor(0.51), 0)
	assert.equal(levelFor(0.5), 1)
	assert.equal(levelFor(0.23), 2)
	assert.equal(levelFor(0.001), 6)
})
test('pictures above Full HD are reduced without distortion, smaller ones stay', () => {
	const cases = [
		[1920, 1080, 1920, 1080],
		[854, 480, 854, 480],
		[3840, 2160, 1920, 1080],
		[7680, 4320, 1920, 1080],
		[3440, 1440, 1920, 804],
		[1600, 1200, 1440, 1080],
		[2160, 3840, 1080, 1920],
		[1, 5000, 1, 1920],
	]
	for (const [width, height, x, y] of cases) assert.deepEqual(limitSize(width, height), { x, y })
})
test('damaged settings fall back to safe values', () => {
	const defaults = restoreSettings(null)
	for (const text of ['{', 'null', '[]', '{"sizes":null,"recent":5,"color":7}'])
		assert.deepEqual(restoreSettings(text), defaults)
	const restored = restoreSettings(
		JSON.stringify({
			color: '#ABCDEF',
			sizes: { brush: 9999, blur: -4 },
			recent: ['#111111', 'nope', '#111111'],
			shape: 'circle',
			fill: true,
		}),
	)
	assert.equal(restored.color, '#abcdef')
	assert.equal(restored.sizes.brush, 120)
	assert.equal(restored.sizes.blur, 12)
	assert.deepEqual(restored.recent, ['#111111'])
	assert.equal(restored.shape, 'circle')
	assert.equal(restored.fill, true)
})
