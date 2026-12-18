<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { ScreenshotEngine, type EngineState, type Pen } from '../../gallery/engine'
import type { Point } from '../../gallery/geometry'

const props = defineProps<{
	/** The stage owns the picture and frees it when it is unmounted. */
	bitmap: ImageBitmap
	label: string
	/** `null` shows the picture without editing. */
	pen: Pen | null
	/** Space is held: the pointer moves the picture. */
	panning: boolean
	still: boolean
}>()
const emit = defineEmits<{ state: [EngineState]; begin: [] }>()
const root = ref<HTMLElement | null>(null)
const base = ref<HTMLCanvasElement | null>(null)
const live = ref<HTMLCanvasElement | null>(null)
const draw = ref<HTMLCanvasElement | null>(null)
const ring = ref<HTMLElement | null>(null)
const hovered = ref(false)
const sizing = ref(false)
const dragging = ref(false)
const scale = ref(1)
type Cursor = { clientX: number; clientY: number }
let engine: ScreenshotEngine | null = null
let observer: ResizeObserver | undefined
let sizingTimer: ReturnType<typeof setTimeout> | undefined
let pointer: { id: number; mode: 'paint' | 'pan'; x: number; y: number } | null = null
let last: Point | null = null
let mouse: Cursor | null = null

const ringSize = computed(() => {
	const unit = Math.max(0.5, props.bitmap.width / 1920)
	return props.pen ? props.pen.size * unit * scale.value : 0
})
const colored = computed(() =>
	props.pen?.type === 'brush' || props.pen?.type === 'shape' ? props.pen : null,
)
const round = computed(() => !!props.pen && props.pen.type !== 'shape')
const showRing = computed(
	() =>
		!!props.pen &&
		(sizing.value || (round.value && hovered.value && !props.panning && !dragging.value)),
)
const cursor = computed(() => {
	if (!props.pen) return 'default'
	if (dragging.value) return 'grabbing'
	if (props.panning) return 'grab'
	// A ring of a few pixels is hard to see, so a tiny brush keeps the cross.
	return round.value && ringSize.value >= 8 ? 'none' : 'crosshair'
})

/** Stage pixels from the visible box: correct for interface zoom and while the window opens. */
function locate(event: Cursor): Point {
	const canvas = base.value as HTMLCanvasElement
	const box = canvas.getBoundingClientRect()
	return {
		x: ((event.clientX - box.left) / box.width) * canvas.width,
		y: ((event.clientY - box.top) / box.height) * canvas.height,
	}
}
function moveRing(point: Point) {
	const canvas = base.value
	if (!ring.value || !canvas || !root.value) return
	const ratio = root.value.clientWidth / canvas.width
	ring.value.style.translate = `${point.x * ratio}px ${point.y * ratio}px`
}
/** The picture can move under a mouse that stands still. */
function followMouse() {
	if (mouse && !sizing.value) moveRing(locate(mouse))
}
function down(event: PointerEvent) {
	if (!props.pen || !engine || pointer) return
	const pan = event.button === 1 || (event.button === 0 && props.panning)
	if (!pan && event.button !== 0) return
	event.preventDefault()
	root.value?.setPointerCapture(event.pointerId)
	const point = locate(event)
	pointer = { id: event.pointerId, mode: pan ? 'pan' : 'paint', ...point }
	sizing.value = false
	moveRing(point)
	if (pan) dragging.value = true
	else {
		last = engine.toImage(point)
		engine.begin(props.pen, point, event.shiftKey)
		emit('begin')
	}
}
function move(event: PointerEvent) {
	const point = locate(event)
	mouse = { clientX: event.clientX, clientY: event.clientY }
	if (!sizing.value) moveRing(point)
	if (!pointer || pointer.id !== event.pointerId || !engine) return
	if (pointer.mode === 'pan') {
		engine.panBy(point.x - pointer.x, point.y - pointer.y)
		pointer.x = point.x
		pointer.y = point.y
		return
	}
	// Samples between two frames keep fast strokes round.
	const events = event.getCoalescedEvents?.() || []
	engine.move((events.length ? events : [event]).map(locate), event.shiftKey)
}
function enter(event: PointerEvent) {
	hovered.value = true
	move(event)
}
function up(event: PointerEvent) {
	if (!pointer || pointer.id !== event.pointerId) return
	const { mode } = pointer
	pointer = null
	dragging.value = false
	if (mode === 'pan') return
	if (event.type === 'pointercancel') engine?.cancel()
	else engine?.end()
}
function wheel(event: WheelEvent) {
	if (!props.pen || !engine) return
	event.preventDefault()
	const pixels = event.deltaMode === 1 ? event.deltaY * 33 : event.deltaY
	const factor = Math.exp(-Math.max(-240, Math.min(240, pixels)) * 0.0018)
	engine.zoomBy(factor, !props.still, locate(event))
}
function resize(entry: ResizeObserverEntry) {
	const { width, height } = entry.contentRect
	if (!width || !height) return
	const exact = entry.devicePixelContentBoxSize?.[0]
	const ratio = exact ? exact.inlineSize / width : window.devicePixelRatio
	engine?.resize(width * ratio, height * ratio, ratio)
	followMouse()
}
onMounted(() => {
	if (!base.value || !live.value || !draw.value || !root.value) return
	engine = new ScreenshotEngine(
		props.bitmap,
		{ base: base.value, live: live.value, draw: draw.value },
		(state) => {
			scale.value = state.scale
			emit('state', state)
		},
	)
	engine.setPadding(props.pen ? 20 : 0, false)
	observer = new ResizeObserver((entries) => resize(entries[entries.length - 1]))
	try {
		observer.observe(root.value, { box: 'device-pixel-content-box' })
	} catch {
		// WebKitGTK does not report device pixels.
		observer.observe(root.value)
	}
})
watch(
	() => !!props.pen,
	(editing) => engine?.setPadding(editing ? 20 : 0, !props.still),
)
onUnmounted(() => {
	observer?.disconnect()
	clearTimeout(sizingTimer)
	engine?.destroy()
	engine = null
})
defineExpose({
	focus: () => root.value?.focus({ preventScroll: true }),
	undo: () => engine?.undo(),
	redo: () => engine?.redo(),
	clear: () => engine?.clear(),
	reset: () => engine?.reset(),
	fit: () => engine?.fit(!props.still),
	zoomBy: (factor: number) => engine?.zoomBy(factor, !props.still),
	zoomTo: (value: number) => engine?.zoomTo(value, !props.still),
	setShift: (shift: boolean) => engine?.setShift(shift),
	/** Returns `true` when there was an unfinished stroke or shape. */
	cancel() {
		if (!engine?.busy) return false
		engine.cancel()
		return true
	},
	export() {
		if (!engine) throw new Error('Изображение ещё не загружено.')
		return engine.export()
	},
	markSaved: (state: number) => engine?.markSaved(state),
	sample: (target: HTMLCanvasElement, strength: number) =>
		engine?.sampleBlur(target, last, strength),
	/** Shows the real size of the tool in the middle of the picture for a moment. */
	showSize() {
		const canvas = base.value
		if (!canvas) return
		sizing.value = true
		moveRing({ x: canvas.width / 2, y: canvas.height / 2 })
		clearTimeout(sizingTimer)
		sizingTimer = setTimeout(() => {
			sizing.value = false
			followMouse()
		}, 700)
	},
})
</script>

<template>
	<div
		ref="root"
		class="shot-stage"
		role="img"
		tabindex="-1"
		:aria-label="label"
		:style="{ cursor }"
		@pointerdown="down"
		@pointermove="move"
		@pointerup="up"
		@pointercancel="up"
		@pointerenter="enter"
		@pointerleave="hovered = false"
		@wheel="wheel"
		@mousedown.middle.prevent
		@contextmenu.prevent
	>
		<canvas ref="base" />
		<canvas ref="live" />
		<canvas ref="draw" class="drawings" />
		<div
			ref="ring"
			class="shot-ring"
			:class="{ visible: showRing }"
			:style="{ '--size': `${ringSize}px` }"
			aria-hidden="true"
		>
			<i
				:style="{
					background: colored?.color,
					opacity: sizing && colored ? colored.alpha : 0,
				}"
			/>
		</div>
	</div>
</template>

<style scoped>
.shot-stage {
	position: relative;
	width: 100%;
	height: 100%;
	overflow: hidden;
	outline: none;
	box-shadow: none !important;
	touch-action: none;
	user-select: none;
}
.shot-stage canvas {
	position: absolute;
	inset: 0;
	width: 100%;
	height: 100%;
	pointer-events: none;
}
.shot-stage .drawings {
	z-index: 2;
}
.shot-ring {
	position: absolute;
	z-index: 4;
	top: calc(var(--size) / -2);
	left: calc(var(--size) / -2);
	width: var(--size);
	height: var(--size);
	border-radius: 50%;
	box-shadow:
		0 0 0 1.5px #fff,
		0 0 0 2.5px #0009,
		inset 0 0 0 1px #0006;
	opacity: 0;
	pointer-events: none;
	transition: opacity var(--motion-fast);
}
.shot-ring.visible {
	opacity: 1;
}
.shot-ring i {
	position: absolute;
	inset: 0;
	border-radius: 50%;
	transition: opacity var(--motion-fast);
}
</style>
