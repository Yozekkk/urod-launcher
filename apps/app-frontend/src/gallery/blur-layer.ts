import { blurRadius, boxBlur, reduction } from './blur.ts'
import { tilesAlong, type Box, type Point } from './geometry.ts'
import type { StrokeOp } from './history.ts'
import { context, createCanvas, release, strokeStyle, traceStroke } from './paint.ts'
import { Pyramid } from './pyramid.ts'

export const TILE = 256
/** About 190 MB of tiles for undo; older steps are calculated again when they are needed. */
const TILE_BUDGET = 760

type Tiles = Map<number, HTMLCanvasElement>
type Step = { op: StrokeOp; before: Tiles; after: Tiles }

/**
 * Blurred pixels above the original. Only touched 256 px tiles exist. A finished stroke replaces
 * whole tiles and never changes old ones, so undo just puts the previous tiles back.
 */
export class BlurLayer {
	/** The layer in image resolution, created by the first stroke. */
	canvas: HTMLCanvasElement | null = null
	/** The same layer for the screen. */
	pyramid: Pyramid | null = null
	private tiles: Tiles = new Map()
	private steps = new Map<StrokeOp, Step>()
	private readonly columns: number
	private readonly rows: number
	private readonly base: ImageBitmap
	private scratch: HTMLCanvasElement | null = null

	constructor(base: ImageBitmap) {
		this.base = base
		this.columns = Math.ceil(base.width / TILE)
		this.rows = Math.ceil(base.height / TILE)
	}
	get empty() {
		return !this.tiles.size
	}
	/** Tile numbers that the stroke covers between two points. */
	touched(a: Point, b: Point, size: number, visit: (key: number) => void) {
		tilesAlong(a, b, size / 2, TILE, this.columns, this.rows, (column, row) =>
			visit(row * this.columns + column),
		)
	}
	box(key: number): Box {
		const left = (key % this.columns) * TILE
		const top = Math.floor(key / this.columns) * TILE
		return { left, top, right: left + TILE, bottom: top + TILE }
	}
	/** One tile of the current picture (original and earlier blur) after blurring. */
	source(key: number, radius: number): HTMLCanvasElement {
		const { left, top } = this.box(key)
		const result = createCanvas(TILE, TILE)
		this.blurred(context(result, true), left, top, TILE, TILE, radius)
		return result
	}
	private blurred(
		target: CanvasRenderingContext2D,
		left: number,
		top: number,
		width: number,
		height: number,
		radius: number,
	) {
		const step = reduction(radius)
		const margin = radius * 3 + step * 2
		const x = Math.max(0, Math.floor((left - margin) / step) * step)
		const y = Math.max(0, Math.floor((top - margin) / step) * step)
		const w = Math.min(this.base.width, Math.ceil((left + width + margin) / step) * step) - x
		const h = Math.min(this.base.height, Math.ceil((top + height + margin) / step) * step) - y
		const sw = Math.ceil(w / step)
		const sh = Math.ceil(h / step)
		this.scratch ||= createCanvas(1, 1)
		const scratch = this.scratch
		scratch.width = sw
		scratch.height = sh
		const ctx = context(scratch, true)
		ctx.imageSmoothingQuality = 'high'
		ctx.setTransform(sw / w, 0, 0, sh / h, 0, 0)
		ctx.drawImage(this.base, x, y, w, h, 0, 0, w, h)
		for (const [key, tile] of this.tiles) {
			const box = this.box(key)
			if (box.left < x + w && box.right > x && box.top < y + h && box.bottom > y)
				ctx.drawImage(tile, box.left - x, box.top - y)
		}
		const pixels = ctx.getImageData(0, 0, sw, sh)
		boxBlur(pixels.data, sw, sh, Math.max(1, Math.round(radius / step)))
		ctx.putImageData(pixels, 0, 0)
		target.imageSmoothingQuality = 'high'
		target.drawImage(scratch, 0, 0, sw, sh, x - left, y - top, w, h)
	}
	/** `sources` are tiles that the live stroke has already calculated. */
	apply(op: StrokeOp, sources: Tiles = new Map()) {
		const keys = new Set<number>()
		const { points } = op
		for (let i = 0; i < points.length; i += 2) {
			const from = Math.max(0, i - 2)
			this.touched(
				{ x: points[from], y: points[from + 1] },
				{ x: points[i], y: points[i + 1] },
				op.size,
				(key) => keys.add(key),
			)
		}
		const before: Tiles = new Map()
		const after: Tiles = new Map()
		for (const key of keys) {
			const previous = this.tiles.get(key)
			if (previous) before.set(key, previous)
			const { left, top } = this.box(key)
			const source = sources.get(key) || this.source(key, op.radius)
			const tile = createCanvas(TILE, TILE)
			const ctx = context(tile, true)
			if (previous) ctx.drawImage(previous, 0, 0)
			const pattern = ctx.createPattern(source, 'no-repeat')
			if (!pattern) throw new Error('Не удалось применить размытие.')
			ctx.setTransform(1, 0, 0, 1, -left, -top)
			traceStroke(ctx, points)
			// The path is already placed; the pattern belongs to the tile itself.
			ctx.setTransform(1, 0, 0, 1, 0, 0)
			strokeStyle(ctx, op.size, pattern)
			ctx.stroke()
			after.set(key, tile)
		}
		this.steps.set(op, { op, before, after })
		this.swap(keys, after)
		this.trim()
	}
	/** Returns `false` when the earlier tiles are gone and the layer has to be rebuilt. */
	undo(op: StrokeOp): boolean {
		const step = this.steps.get(op)
		if (!step) return false
		this.swap(step.after.keys(), step.before)
		return true
	}
	redo(op: StrokeOp) {
		const step = this.steps.get(op)
		if (step) this.swap(step.after.keys(), step.after)
		else this.apply(op)
	}
	/** Shows exactly the given strokes; used by clearing and by undo beyond the tile budget. */
	rebuild(ops: readonly StrokeOp[]) {
		this.clear()
		for (const op of ops) this.redo(op)
	}
	clear() {
		this.swap([...this.tiles.keys()], new Map())
	}
	forget(op: StrokeOp) {
		this.steps.delete(op)
	}
	private swap(keys: Iterable<number>, tiles: Tiles) {
		this.canvas ||= createCanvas(this.base.width, this.base.height)
		this.pyramid ||= new Pyramid(this.canvas)
		const ctx = context(this.canvas)
		for (const key of keys) {
			const { left, top } = this.box(key)
			const tile = tiles.get(key)
			ctx.clearRect(left, top, TILE, TILE)
			this.pyramid.invalidate(this.box(key))
			if (tile) {
				ctx.drawImage(tile, left, top)
				this.tiles.set(key, tile)
			} else this.tiles.delete(key)
		}
	}
	private trim() {
		let total = 0
		for (const step of this.steps.values()) total += step.after.size
		for (const [op, step] of this.steps) {
			if (total <= TILE_BUDGET || this.steps.size === 1) break
			total -= step.after.size
			this.steps.delete(op)
		}
	}
	/** Left half as it is, right half blurred: a sample for the settings panel. */
	sample(target: HTMLCanvasElement, center: Point, strength: number) {
		const { width, height } = target
		const left = Math.round(Math.max(0, Math.min(this.base.width - width, center.x - width / 2)))
		const top = Math.round(Math.max(0, Math.min(this.base.height - height, center.y - height / 2)))
		const ctx = context(target)
		const half = Math.floor(width / 2)
		ctx.clearRect(0, 0, width, height)
		ctx.drawImage(this.base, left, top, width, height, 0, 0, width, height)
		if (this.canvas) ctx.drawImage(this.canvas, left, top, width, height, 0, 0, width, height)
		const blurred = createCanvas(width - half, height)
		this.blurred(
			context(blurred),
			left + half,
			top,
			width - half,
			height,
			blurRadius(strength, this.base.width),
		)
		ctx.clearRect(half, 0, width - half, height)
		ctx.drawImage(blurred, half, 0)
		release(blurred)
	}
	/** Drops every stroke and its memory. */
	reset() {
		for (const step of this.steps.values()) {
			step.before.forEach(release)
			step.after.forEach(release)
		}
		this.tiles.forEach(release)
		this.steps.clear()
		this.tiles.clear()
		this.pyramid?.release()
		this.pyramid = null
		if (this.canvas) release(this.canvas)
		if (this.scratch) release(this.scratch)
		this.canvas = this.scratch = null
	}
}
