import { BlurLayer } from './blur-layer.ts'
import { blurRadius } from './blur.ts'
import {
	boundsOf,
	clampView,
	constrain,
	fitView,
	intersects,
	zoomView,
	type Box,
	type Point,
	type ShapeKind,
	type View,
} from './geometry.ts'
import { History, type Op, type ShapeOp, type StrokeOp } from './history.ts'
import {
	context,
	createCanvas,
	paintOp,
	paintShape,
	release,
	strokeStyle,
	traceStroke,
} from './paint.ts'
import { Pyramid } from './pyramid.ts'

export type Pen =
	| { type: 'brush'; size: number; color: string; alpha: number }
	| { type: 'eraser'; size: number }
	| { type: 'blur'; size: number; strength: number }
	| { type: 'shape'; kind: ShapeKind; size: number; color: string; alpha: number; fill: boolean }
export type EngineState = {
	canUndo: boolean
	canRedo: boolean
	edited: boolean
	dirty: boolean
	/** Screen pixels per image pixel. */
	scale: number
	fitted: boolean
}
type Screens = { base: HTMLCanvasElement; live: HTMLCanvasElement; draw: HTMLCanvasElement }
type LiveStroke = {
	op: StrokeOp
	/** Samples that are already on the screen. */
	drawn: number
	/** Blur only: the blurred picture in screen resolution and its tiles. */
	sources: Map<number, HTMLCanvasElement>
	reveal: HTMLCanvasElement | null
	pattern: CanvasPattern | null
}
type LiveShape = { op: ShapeOp; pointer: Point; shift: boolean }

const MAX_SCALE = 16
const PADDING = 24
const ZOOM_MS = 170
/** Up to this number of operations undo repaints the whole layer. */
const FULL_REPAINT = 40

/**
 * Canvas editor of one screenshot.
 *
 * Layers in image resolution: the original (never changed), blurred tiles, drawings. The window
 * shows them on three canvases of the size of the stage, so the cost of a frame depends on the
 * window and not on the screenshot. A stroke in progress is added to the `live` canvas piece by
 * piece and goes to its layer once, when the pointer is released.
 */
export class ScreenshotEngine {
	readonly width: number
	readonly height: number
	private readonly base: ImageBitmap
	private readonly basePyramid: Pyramid
	private readonly screens: Screens
	private readonly changed: (state: EngineState) => void
	private readonly blur: BlurLayer
	private history = new History()
	private drawings: HTMLCanvasElement | null = null
	private drawingsPyramid: Pyramid | null = null
	private view: View = { scale: 1, x: 0, y: 0 }
	private target: View | null = null
	private animation = { from: this.view, start: 0, duration: 0 }
	private stage: Point = { x: 1, y: 1 }
	private ratio = 1
	private fitted = true
	private padding = 0
	private frame = 0
	private stale = { base: true, draw: true }
	private stroke: LiveStroke | null = null
	private shape: LiveShape | null = null

	constructor(base: ImageBitmap, screens: Screens, changed: (state: EngineState) => void) {
		this.base = base
		this.basePyramid = new Pyramid(base)
		this.width = base.width
		this.height = base.height
		this.screens = screens
		this.changed = changed
		this.blur = new BlurLayer(base)
	}

	/* View. Offsets are in device pixels of the stage. */

	private get image(): Point {
		return { x: this.width, y: this.height }
	}
	private get home(): View {
		return fitView(this.image, this.stage, this.padding * this.ratio, Infinity)
	}
	private get minimum() {
		return Math.min(this.home.scale, this.ratio) * 0.5
	}
	/** Draws at once: a resized canvas is empty until then. */
	resize(width: number, height: number, ratio: number) {
		const stage = { x: Math.max(1, Math.round(width)), y: Math.max(1, Math.round(height)) }
		if (stage.x === this.stage.x && stage.y === this.stage.y && ratio === this.ratio) return
		this.finishStroke()
		const before = this.stage
		const previousRatio = this.ratio
		this.stage = stage
		this.ratio = ratio
		for (const canvas of Object.values(this.screens)) {
			canvas.width = stage.x
			canvas.height = stage.y
		}
		const center = this.toImage({ x: before.x / 2, y: before.y / 2 })
		const scale = (this.target || this.view).scale * (ratio / previousRatio)
		this.target = null
		this.view = this.fitted
			? this.home
			: this.clamp({
					scale,
					x: stage.x / 2 - center.x * scale,
					y: stage.y / 2 - center.y * scale,
				})
		this.stale.base = this.stale.draw = true
		this.render()
		this.report()
	}
	private clamp(view: View) {
		return clampView(view, this.image, this.stage, PADDING * this.ratio)
	}
	private go(view: View, animate: boolean) {
		const next = this.clamp(view)
		if (animate) {
			this.target = next
			this.animation = { from: this.view, start: performance.now(), duration: ZOOM_MS }
		} else {
			this.target = null
			this.view = next
		}
		this.stale.base = this.stale.draw = true
		this.schedule()
		this.report()
	}
	fit(animate: boolean) {
		this.fitted = true
		this.go(this.home, animate)
	}
	/** Free space around the fitted picture, in CSS pixels. */
	setPadding(padding: number, animate: boolean) {
		if (this.padding === padding) return
		this.padding = padding
		if (this.fitted) this.fit(animate)
	}
	/** `at` is in stage pixels; the centre by default. */
	zoomBy(factor: number, animate: boolean, at?: Point) {
		if (this.busy) return
		const current = this.target || this.view
		const scale = Math.min(MAX_SCALE * this.ratio, Math.max(this.minimum, current.scale * factor))
		this.zoomTo(scale / this.ratio, animate, at)
	}
	/** `scale` is in screen (CSS) pixels per image pixel. */
	zoomTo(scale: number, animate: boolean, at?: Point) {
		if (this.busy) return
		this.fitted = false
		const point = at || { x: this.stage.x / 2, y: this.stage.y / 2 }
		this.go(zoomView(this.target || this.view, scale * this.ratio, point), animate)
	}
	panBy(dx: number, dy: number) {
		if (this.busy) return
		const view = this.target || this.view
		this.fitted = false
		this.go({ scale: view.scale, x: view.x + dx, y: view.y + dy }, false)
	}
	toImage(point: Point): Point {
		return {
			x: (point.x - this.view.x) / this.view.scale,
			y: (point.y - this.view.y) / this.view.scale,
		}
	}
	/** Device pixels per image pixel, for the brush ring. */
	get scale() {
		return this.view.scale
	}
	/** Keeps the thickness of tools equal on every resolution. */
	get unit() {
		return Math.max(0.5, this.width / 1920)
	}

	/* Editing */

	get busy() {
		return !!this.stroke || !!this.shape
	}
	begin(pen: Pen, at: Point, shift = false) {
		if (this.busy) this.end()
		// A zoom animation must not move the picture under the pointer.
		if (this.target) {
			this.view = this.target
			this.target = null
			this.stale.base = this.stale.draw = true
			this.render()
		}
		const point = this.toImage(at)
		const size = pen.size * this.unit
		const box: Box = { left: 0, top: 0, right: 0, bottom: 0 }
		if (pen.type === 'shape') {
			const { kind, color, alpha, fill } = pen
			const op: ShapeOp = {
				type: 'shape',
				kind,
				from: point,
				to: point,
				size,
				color,
				alpha,
				fill,
				box,
			}
			this.shape = { op, pointer: point, shift }
			this.prepareLive(alpha, false)
			return
		}
		const op: StrokeOp = {
			type: pen.type,
			points: [point.x, point.y],
			size,
			color: pen.type === 'brush' ? pen.color : '#000',
			alpha: pen.type === 'brush' ? pen.alpha : 1,
			radius: pen.type === 'blur' ? blurRadius(pen.strength, this.width) : 0,
			box,
		}
		this.stroke = {
			op,
			drawn: 0,
			sources: new Map(),
			reveal: pen.type === 'blur' ? createCanvas(this.stage.x, this.stage.y) : null,
			pattern: null,
		}
		this.prepareLive(op.alpha, op.type === 'blur')
		this.schedule()
	}
	/** Blur belongs under the drawings, everything else is on top of them. */
	private prepareLive(alpha: number, under: boolean) {
		const { style } = this.screens.live
		style.opacity = String(alpha)
		style.zIndex = under ? '1' : '3'
	}
	move(points: readonly Point[], shift = false) {
		if (this.shape && points.length) {
			this.shape.pointer = this.toImage(points[points.length - 1])
			this.shape.shift = shift
			this.updateShape()
		}
		if (this.stroke) {
			const list = this.stroke.op.points
			for (const item of points) {
				const { x, y } = this.toImage(item)
				// Less than half a screen pixel is noise of the pointer.
				if (
					Math.hypot(x - list[list.length - 2], y - list[list.length - 1]) * this.view.scale >=
					0.5
				)
					list.push(x, y)
			}
		}
		this.schedule()
	}
	/** Shift can be pressed and released while the pointer stands still. */
	setShift(shift: boolean) {
		if (!this.shape || this.shape.shift === shift) return
		this.shape.shift = shift
		this.updateShape()
		this.schedule()
	}
	private updateShape() {
		const live = this.shape
		if (live)
			live.op = {
				...live.op,
				to: constrain(live.op.kind, live.op.from, live.pointer, live.shift),
			}
	}
	end() {
		this.finishStroke()
		const live = this.shape
		if (!live) return
		this.shape = null
		const { from, to, size } = live.op
		// A click without dragging is not a shape.
		if (Math.hypot(to.x - from.x, to.y - from.y) * this.view.scale >= 3 * this.ratio)
			this.commit({
				...live.op,
				// Miter corners and the arrow head reach further than half a line.
				box: boundsOf([from.x, from.y, to.x, to.y], size * 2.5 + 8),
			})
		this.clearLive()
	}
	cancel() {
		const erased = this.stroke?.op.type === 'eraser'
		this.dropStroke()
		this.shape = null
		this.clearLive()
		if (erased) {
			this.stale.draw = true
			this.render()
		}
	}
	private finishStroke() {
		const stroke = this.stroke
		if (!stroke) return
		this.stroke = null
		const { op } = stroke
		op.box = boundsOf(op.points, op.size / 2 + 1)
		const picture = { left: 0, top: 0, right: this.width, bottom: this.height }
		// An eraser that met no drawing changes nothing and is not worth an undo step.
		const useful =
			op.type === 'eraser'
				? this.history.active.some(
						(item) =>
							(item.type === 'brush' || item.type === 'shape') && intersects(item.box, op.box),
					)
				: intersects(op.box, picture)
		if (useful) this.commit(op, stroke.sources)
		this.free(stroke)
		this.clearLive()
	}
	private dropStroke() {
		if (this.stroke) this.free(this.stroke)
		this.stroke = null
	}
	private free(stroke: LiveStroke) {
		stroke.sources.forEach(release)
		if (stroke.reveal) release(stroke.reveal)
	}
	private clearLive() {
		const { live } = this.screens
		const ctx = context(live)
		ctx.setTransform(1, 0, 0, 1, 0, 0)
		ctx.clearRect(0, 0, live.width, live.height)
	}
	private commit(op: StrokeOp | ShapeOp, sources?: Map<number, HTMLCanvasElement>) {
		for (const dropped of this.history.push(op))
			if (dropped.type === 'blur') this.blur.forget(dropped)
		this.perform(op, sources)
		this.render()
		this.report()
	}
	private perform(op: Op, sources?: Map<number, HTMLCanvasElement>) {
		if (op.type === 'clear') {
			this.blur.clear()
			this.repaint(null)
			this.stale.base = true
		} else if (op.type === 'blur') {
			if (sources) this.blur.apply(op, sources)
			else this.blur.redo(op)
			this.stale.base = true
		} else {
			this.drawings ||= createCanvas(this.width, this.height)
			this.drawingsPyramid ||= new Pyramid(this.drawings)
			paintOp(context(this.drawings), op)
			this.drawingsPyramid.invalidate(op.box)
			this.stale.draw = true
		}
	}
	/** Repeats the remaining operations; a long history only inside the area that has changed. */
	private repaint(box: Box | null) {
		this.stale.draw = true
		if (!this.drawings) return
		const ctx = context(this.drawings)
		const ops = this.history.active
		// Clipping changes the smoothing of edges a little, so a short history is repeated whole.
		const area =
			box && ops.length > FULL_REPAINT
				? box
				: { left: 0, top: 0, right: this.width, bottom: this.height }
		ctx.save()
		ctx.beginPath()
		ctx.rect(area.left, area.top, area.right - area.left, area.bottom - area.top)
		ctx.clip()
		ctx.clearRect(area.left, area.top, area.right - area.left, area.bottom - area.top)
		for (const op of ops)
			if (op.type !== 'clear' && op.type !== 'blur' && intersects(op.box, area)) paintOp(ctx, op)
		ctx.restore()
		this.drawingsPyramid?.invalidate(box || undefined)
	}
	private get blurs() {
		return this.history.active.filter((op): op is StrokeOp => op.type === 'blur')
	}
	undo() {
		if (this.busy) return this.cancel()
		const op = this.history.undo()
		if (!op) return
		if (op.type === 'clear') {
			this.blur.rebuild(this.blurs)
			this.repaint(null)
			this.stale.base = true
		} else if (op.type === 'blur') {
			if (!this.blur.undo(op)) this.blur.rebuild(this.blurs)
			this.stale.base = true
		} else this.repaint(op.box)
		this.schedule()
		this.report()
	}
	redo() {
		if (this.busy) return
		const op = this.history.redo()
		if (!op) return
		this.perform(op)
		this.schedule()
		this.report()
	}
	clear() {
		if (this.busy) this.cancel()
		if (!this.history.edited) return
		for (const dropped of this.history.push({ type: 'clear' }))
			if (dropped.type === 'blur') this.blur.forget(dropped)
		this.perform({ type: 'clear' })
		this.schedule()
		this.report()
	}
	/** Back to the original without a trace; used when the editor is left. */
	reset() {
		this.cancel()
		this.history = new History()
		this.blur.reset()
		this.dropDrawings()
		this.stale.base = this.stale.draw = true
		this.schedule()
		this.report()
	}
	private dropDrawings() {
		this.drawingsPyramid?.release()
		if (this.drawings) release(this.drawings)
		this.drawings = this.drawingsPyramid = null
	}
	sampleBlur(target: HTMLCanvasElement, at: Point | null, strength: number) {
		this.blur.sample(target, at || { x: this.width / 2, y: this.height / 2 }, strength)
	}

	/* Output */

	/** The finished picture in the original resolution, without loss. */
	async export(): Promise<{ png: Blob; state: number }> {
		this.end()
		const state = this.history.mark()
		const canvas = createCanvas(this.width, this.height)
		const ctx = context(canvas)
		ctx.drawImage(this.base, 0, 0)
		if (this.blur.canvas && !this.blur.empty) ctx.drawImage(this.blur.canvas, 0, 0)
		if (this.drawings) ctx.drawImage(this.drawings, 0, 0)
		try {
			const png = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'))
			if (!png) throw new Error('Не удалось создать PNG: недостаточно памяти.')
			return { png, state }
		} finally {
			release(canvas)
		}
	}
	markSaved(state: number) {
		this.history.markSaved(state)
		this.report()
	}
	private report() {
		this.changed({
			canUndo: this.history.canUndo,
			canRedo: this.history.canRedo,
			edited: this.history.edited,
			dirty: this.history.dirty,
			scale: (this.target || this.view).scale / this.ratio,
			fitted: this.fitted,
		})
	}

	/* Drawing on the screen */

	private schedule() {
		this.frame ||= requestAnimationFrame(() => {
			this.frame = 0
			this.render()
		})
	}
	private render() {
		if (this.target) {
			const { from, start, duration } = this.animation
			const time = Math.min(1, (performance.now() - start) / duration)
			const ease = 1 - (1 - time) ** 3
			const mix = (a: number, b: number) => a + (b - a) * ease
			const to = this.target
			this.view = {
				scale: mix(from.scale, to.scale),
				x: mix(from.x, to.x),
				y: mix(from.y, to.y),
			}
			if (time >= 1) {
				this.view = to
				this.target = null
			}
			this.stale.base = this.stale.draw = true
		}
		if (this.stale.base) {
			this.stale.base = false
			this.show(this.screens.base, [this.basePyramid, this.blur.empty ? null : this.blur.pyramid])
		}
		if (this.stale.draw) {
			this.stale.draw = false
			this.show(this.screens.draw, [this.drawingsPyramid])
		}
		if (this.stroke) this.renderStroke(this.stroke)
		if (this.shape) this.renderShape(this.shape)
		if (this.target) this.schedule()
	}
	private place(ctx: CanvasRenderingContext2D) {
		const { scale, x, y } = this.view
		ctx.setTransform(scale, 0, 0, scale, x, y)
	}
	private show(screen: HTMLCanvasElement, layers: (Pyramid | null)[]) {
		const ctx = context(screen)
		ctx.setTransform(1, 0, 0, 1, 0, 0)
		ctx.clearRect(0, 0, screen.width, screen.height)
		const { scale, x, y } = this.view
		for (const layer of layers) layer?.paint(ctx, scale, x, y)
	}
	/** Nothing may be painted beside the picture. */
	private clipToImage(ctx: CanvasRenderingContext2D) {
		ctx.beginPath()
		ctx.rect(0, 0, this.width, this.height)
		ctx.clip()
	}
	private renderStroke(stroke: LiveStroke) {
		const { op } = stroke
		const count = op.points.length / 2
		if (stroke.drawn && count - 1 <= stroke.drawn) return
		const eraser = op.type === 'eraser'
		const ctx = context(eraser ? this.screens.draw : this.screens.live)
		if (stroke.reveal) this.revealBlur(stroke, stroke.reveal, count)
		ctx.save()
		this.place(ctx)
		this.clipToImage(ctx)
		traceStroke(ctx, op.points, stroke.drawn, false)
		if (eraser) ctx.globalCompositeOperation = 'destination-out'
		if (stroke.pattern) {
			// The pattern is a picture of the stage, so it is used without the image transform.
			ctx.setTransform(1, 0, 0, 1, 0, 0)
			strokeStyle(ctx, op.size * this.view.scale, stroke.pattern)
		} else strokeStyle(ctx, op.size, op.color)
		ctx.stroke()
		ctx.restore()
		stroke.drawn = count - 1
	}
	/** Blurs the tiles that the stroke has reached since the last frame. */
	private revealBlur(stroke: LiveStroke, reveal: HTMLCanvasElement, count: number) {
		const { op, sources } = stroke
		const ctx = context(reveal)
		const { scale, x, y } = this.view
		let added = false
		for (let i = Math.max(0, stroke.drawn - 1); i < count; i++) {
			const from = Math.max(0, i - 1)
			this.blur.touched(
				{ x: op.points[from * 2], y: op.points[from * 2 + 1] },
				{ x: op.points[i * 2], y: op.points[i * 2 + 1] },
				op.size,
				(key) => {
					if (sources.has(key)) return
					const tile = this.blur.source(key, op.radius)
					sources.set(key, tile)
					const box = this.blur.box(key)
					// Rounded edges: neighbouring tiles meet without a seam.
					const left = Math.round(box.left * scale + x)
					const top = Math.round(box.top * scale + y)
					const right = Math.round(box.right * scale + x)
					const bottom = Math.round(box.bottom * scale + y)
					ctx.drawImage(tile, left, top, right - left, bottom - top)
					added = true
				},
			)
		}
		if (added || !stroke.pattern) stroke.pattern = ctx.createPattern(reveal, 'no-repeat')
	}
	private renderShape({ op }: LiveShape) {
		this.clearLive()
		if (op.from.x === op.to.x && op.from.y === op.to.y) return
		const ctx = context(this.screens.live)
		ctx.save()
		this.place(ctx)
		this.clipToImage(ctx)
		paintShape(ctx, op)
		ctx.restore()
	}
	destroy() {
		cancelAnimationFrame(this.frame)
		this.dropStroke()
		this.shape = null
		this.blur.reset()
		this.dropDrawings()
		this.basePyramid.release()
		this.base.close()
		for (const canvas of Object.values(this.screens)) release(canvas)
	}
}
