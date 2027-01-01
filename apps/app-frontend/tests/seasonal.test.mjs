import test from 'node:test'
import assert from 'node:assert/strict'
import { MAX_RADIUS, SnowWorld } from '../src/seasonal/snow.ts'
import { pressGrowth } from '../src/press-motion.ts'
import {
	applyCustomization,
	applyPreset,
	currentPreset,
	defaults,
	normalizeCustomization,
} from '../src/customization.ts'

function world(random = () => 0.5) {
	const snow = new SnowWorld(1, random)
	snow.resize(1280, 720)
	return snow
}
function run(snow, seconds, each = () => {}) {
	for (let time = 0; time < seconds; time += 1 / 30) {
		snow.step(1 / 30)
		each()
	}
}
function roll(snow, length = 600) {
	snow.press(200, 300, true)
	for (let x = 210; x <= 200 + length; x += 10) snow.move(x, 300)
}

test('performance and season default to the previous behaviour', () => {
	const saved = normalizeCustomization({ fontSize: 16 })
	assert.equal(saved.performance, 'standard')
	assert.equal(saved.newYear, false)
	assert.equal(normalizeCustomization({ performance: 'ultra' }).performance, 'standard')
})

test('only the low mode stops motion, whatever the animation speed is', () => {
	const styles = new Map()
	const root = { dataset: {}, style: { setProperty: (key, value) => styles.set(key, value) } }
	globalThis.document = { documentElement: root }
	applyCustomization({ ...defaults, animationSpeed: 1.5, performance: 'low' })
	assert.equal(styles.get('--ui-motion'), '0')
	assert.equal(root.dataset.performance, 'low')
	for (const performance of ['standard', 'high']) {
		applyCustomization({ ...defaults, animationSpeed: 1.5, performance, newYear: true })
		assert.equal(styles.get('--ui-motion'), '0.667')
	}
	assert.equal(root.dataset.season, 'new-year')
})

test('the number of flakes stays small on any window', () => {
	const snow = world(Math.random)
	const count = snow.flakes.length
	assert.ok(count > 30 && count <= 110)
	run(snow, 60)
	assert.equal(snow.flakes.length, count)
	snow.resize(3840, 2160)
	assert.equal(snow.flakes.length, 110)
	snow.resize(860, 620)
	assert.ok(snow.flakes.length < 60)
})

test('a drag rolls a growing ball and a plain click leaves nothing', () => {
	const snow = world()
	snow.press(200, 300, true)
	snow.move(204, 300)
	snow.release()
	assert.equal(snow.balls.length, 0)
	roll(snow, 100)
	const early = snow.held.radius
	for (let x = 310; x < 800; x += 10) snow.move(x, 300)
	assert.ok(snow.held.radius > early)
	for (let turn = 0; turn < 40; turn++) snow.move(turn % 2 ? 300 : 900, 300)
	assert.ok(snow.held.radius <= MAX_RADIUS)
})

test('a press on occupied places neither rolls nor blocks', () => {
	const snow = world()
	assert.equal(snow.press(200, 300, false), false)
	snow.move(600, 300)
	assert.equal(snow.balls.length, 0)
})

test('a dropped ball lies on the floor, a click breaks it', () => {
	const snow = world()
	roll(snow)
	run(snow, 0.5)
	snow.release()
	run(snow, 4)
	const [ball] = snow.balls
	assert.ok(ball, 'a ball that was only let go must not break')
	assert.ok(Math.abs(ball.y - (720 - ball.radius)) < 1)
	snow.press(ball.x, ball.y, false)
	snow.release()
	assert.equal(snow.balls.length, 0)
	assert.ok(snow.sparks.length > 0)
	run(snow, 2)
	assert.equal(snow.sparks.length, 0)
})

test('a thrown ball breaks at the edge and a forgotten one melts', () => {
	const snow = world()
	snow.press(200, 300, true)
	for (let x = 220; x <= 800; x += 40) {
		snow.move(x, 300)
		snow.step(1 / 60)
	}
	snow.release()
	assert.ok(snow.balls[0].vx > 620)
	run(snow, 1)
	assert.equal(snow.balls.length, 0)
	roll(snow)
	run(snow, 0.5)
	snow.release()
	run(snow, 70)
	assert.equal(snow.balls.length, 0)
})

test('the sleigh returns every two to three minutes', () => {
	const snow = world(Math.random)
	const starts = []
	let flying = false
	let time = 0
	run(snow, 1500, () => {
		time += 1 / 30
		if (snow.sleigh && !flying) starts.push(time)
		flying = !!snow.sleigh
	})
	assert.ok(starts[0] < 20)
	assert.ok(starts.length >= 7)
	for (let index = 1; index < starts.length; index++) {
		const pause = starts[index] - starts[index - 1]
		assert.ok(pause >= 120 && pause <= 190, `pause of ${pause} s`)
	}
})

test('without focus the snow runs out and the loop can stop', () => {
	const snow = world(Math.random)
	roll(snow)
	snow.setSpawning(false)
	assert.equal(snow.held, null)
	run(snow, 45)
	assert.equal(snow.idle, true)
	snow.setSpawning(true)
	assert.equal(snow.idle, false)
	assert.ok(snow.flakes.every((flake) => flake.y <= 0))
})

test('wide elements grow by pixels, small ones by a share', () => {
	assert.equal(pressGrowth(30), 0.09)
	assert.equal(pressGrowth(800), 0.01)
})

/** Rolls a ball and lets it go at the given place. */
function put(snow, x, y, length = 900) {
	snow.press(640, 200, true)
	for (let way = 0; way < length; way += 10) snow.move(640 + (way % 100), 200)
	snow.move(x, y)
	run(snow, 0.3)
	snow.release()
}
function buildSnowman(snow) {
	put(snow, 500, 600, 3000)
	run(snow, 2)
	for (let floor = 0; floor < 2; floor++) {
		const top = snow.stack(snow.balls[0]).at(-1)
		put(snow, top.x + 6, top.y - top.radius * 2)
		run(snow, 2)
	}
}

test('three balls on each other make a snowman that outlives loose snow', () => {
	const snow = world()
	buildSnowman(snow)
	assert.equal(snow.balls.length, 3)
	const [stack] = snow.snowmen()
	assert.equal(stack.length, 3)
	assert.ok(stack[0].y > stack[1].y && stack[1].y > stack[2].y)
	assert.ok(Math.abs(stack[2].x - stack[0].x) < 1)
	run(snow, 200)
	assert.equal(snow.snowmen().length, 1)
	run(snow, 500)
	assert.equal(snow.balls.length, 0)
})

test('balls side by side stick together and can be taken apart', () => {
	const snow = world()
	put(snow, 500, 700)
	run(snow, 1)
	const first = snow.balls[0]
	put(snow, first.x + first.radius * 2, first.y)
	run(snow, 1)
	const second = snow.balls[1]
	assert.equal(second.base, first)
	assert.equal(second.side, 'right')
	assert.equal(snow.snowmen().length, 0)
	snow.press(second.x, second.y, false)
	snow.move(second.x + 200, second.y - 200)
	assert.equal(second.base, null)
	run(snow, 0.3)
	snow.release()
	run(snow, 2)
	assert.equal(snow.balls.length, 2)
	assert.equal(second.base, null)
})

test('the lowest ball carries the snowman, a broken one drops what it held', () => {
	const snow = world()
	buildSnowman(snow)
	const [stack] = snow.snowmen()
	const [bottom, middle, head] = stack
	snow.press(bottom.x, bottom.y, false)
	snow.move(900, 400)
	run(snow, 0.5)
	assert.ok(Math.abs(head.x - bottom.x) < 1)
	snow.release()
	run(snow, 2)
	assert.equal(snow.snowmen().length, 1)
	snow.press(middle.x, middle.y, false)
	snow.release()
	assert.equal(snow.balls.length, 2)
	run(snow, 2)
	assert.equal(snow.snowmen().length, 0)
	assert.equal(head.base, bottom)
})

test('a snowman stays and lets the loop sleep without focus', () => {
	const snow = world(Math.random)
	buildSnowman(snow)
	snow.setSpawning(false)
	run(snow, 60)
	assert.equal(snow.idle, true)
	assert.equal(snow.snowmen().length, 1)
})

test('the New Year look keeps other settings and marks itself in the list', () => {
	const own = { ...defaults, fontSize: 16, performance: 'high' }
	assert.equal(currentPreset(own), undefined)
	const festive = applyPreset(own, 'Новогодняя')
	assert.equal(festive.fontSize, 16)
	assert.equal(currentPreset(festive), 'Новогодняя')
	const city = applyPreset(festive, 'Город')
	assert.equal(city.newYear, false)
	assert.equal(city.performance, 'high')
	assert.equal(currentPreset(city), 'Город')
	assert.equal(currentPreset({ ...defaults }), 'Обычная')
})
