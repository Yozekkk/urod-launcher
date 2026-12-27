<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { paintSnow, palettes, snowSprites } from '../seasonal/paint'
import { snowAccess } from '../seasonal/pointer'
import { SnowWorld } from '../seasonal/snow'

const props = defineProps<{ light: boolean; rich: boolean }>()
const canvas = ref<HTMLCanvasElement | null>(null)
const world = new SnowWorld(props.rich ? 1.4 : 1)
let palette = palettes[props.light ? 'light' : 'dark']
let sprites = snowSprites(palette)
let context: CanvasRenderingContext2D | null = null
let ratio = 1
let frame = 0
let last = 0
let pressed = false

function resize() {
	const element = canvas.value
	if (!element) return
	// Soft flakes need no more pixels than this, and the buffer is the main memory cost.
	ratio = Math.min(window.devicePixelRatio || 1, props.rich ? 1.5 : 1)
	element.width = Math.round(window.innerWidth * ratio)
	element.height = Math.round(window.innerHeight * ratio)
	world.resize(window.innerWidth, window.innerHeight)
}
function draw(now: number) {
	frame = requestAnimationFrame(draw)
	// A ball in the hand follows the pointer at full rate; falling snow looks the same at 30.
	const interval = props.rich || world.held ? 0 : 1000 / 30
	const elapsed = now - last
	if (elapsed < interval - 4) return
	last = now
	world.step(Math.min(elapsed / 1000, 0.05))
	if (!context || !canvas.value) return
	context.setTransform(1, 0, 0, 1, 0, 0)
	context.clearRect(0, 0, canvas.value.width, canvas.value.height)
	context.setTransform(ratio, 0, 0, ratio, 0, 0)
	paintSnow(context, world, sprites, palette)
	if (world.idle) stop()
}
function start() {
	if (frame) return
	last = performance.now()
	frame = requestAnimationFrame(draw)
}
function stop() {
	cancelAnimationFrame(frame)
	frame = 0
}
// While the launcher is behind the game or another window the snow ends and the loop stops.
function activity() {
	const active = document.hasFocus() && !document.hidden
	if (!active) release()
	world.setSpawning(active)
	if (document.hidden) stop()
	else if (active || !world.idle) start()
}
function showCursor(cursor: '' | 'grab' | 'grabbing') {
	if (document.documentElement.style.cursor !== cursor)
		document.documentElement.style.cursor = cursor
}
function press(event: PointerEvent) {
	const access = snowAccess(event)
	if (access === 'none') return
	pressed = world.press(event.clientX, event.clientY, access === 'roll')
	if (world.held) showCursor('grabbing')
}
function move(event: PointerEvent) {
	if (pressed) {
		// The release can be lost outside the window; the button state tells the truth.
		if (!(event.buttons & 1)) return release()
		world.move(event.clientX, event.clientY)
		if (world.held) showCursor('grabbing')
		return
	}
	if (world.balls.length || document.documentElement.style.cursor)
		showCursor(world.ballAt(event.clientX, event.clientY) ? 'grab' : '')
}
function release() {
	if (!pressed) return
	pressed = false
	world.release()
	showCursor('')
}
function keepSelection(event: Event) {
	if (pressed) event.preventDefault()
}
watch(
	() => props.light,
	(light) => {
		palette = palettes[light ? 'light' : 'dark']
		sprites = snowSprites(palette)
	},
)
onMounted(() => {
	context = canvas.value?.getContext('2d') || null
	resize()
	window.addEventListener('resize', resize)
	window.addEventListener('focus', activity)
	window.addEventListener('blur', activity)
	document.addEventListener('visibilitychange', activity)
	window.addEventListener('pointerdown', press, { passive: true })
	window.addEventListener('pointermove', move, { passive: true })
	window.addEventListener('pointerup', release)
	window.addEventListener('pointercancel', release)
	document.addEventListener('selectstart', keepSelection)
	start()
	activity()
})
onUnmounted(() => {
	stop()
	showCursor('')
	window.removeEventListener('resize', resize)
	window.removeEventListener('focus', activity)
	window.removeEventListener('blur', activity)
	document.removeEventListener('visibilitychange', activity)
	window.removeEventListener('pointerdown', press)
	window.removeEventListener('pointermove', move)
	window.removeEventListener('pointerup', release)
	window.removeEventListener('pointercancel', release)
	document.removeEventListener('selectstart', keepSelection)
})
</script>

<template>
	<canvas ref="canvas" class="snow-layer" aria-hidden="true" />
</template>

<style scoped>
/* Above the pages, below menus, toasts and dialogs. Never takes a click. */
.snow-layer {
	position: fixed;
	inset: 0;
	z-index: 100;
	width: 100%;
	height: 100%;
	pointer-events: none;
}
</style>
