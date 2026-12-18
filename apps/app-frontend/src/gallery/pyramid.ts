import { joined, type Box } from './geometry.ts'
import { context, createCanvas, release } from './paint.ts'

type Level = { canvas: HTMLCanvasElement; stale: Box | null }
type Source = HTMLCanvasElement | ImageBitmap

/** How many times the picture can be halved and still be larger than on the screen. */
export function levelFor(scale: number): number {
	let level = 0
	while (level < 6 && scale * 2 ** (level + 1) <= 1) level++
	return level
}

/**
 * Halved copies of one layer for showing it smaller than it is. With smooth downscaling the
 * browser builds such copies for every frame and every layer, which makes zooming stutter.
 * Here they are built once, and later only the changed area is.
 */
export class Pyramid {
	private readonly source: Source
	private levels: Level[] = []

	constructor(source: Source) {
		this.source = source
	}
	/** Everything inside the box has changed; without a box, the whole layer. */
	invalidate(box: Box = this.whole) {
		for (const level of this.levels) level.stale = level.stale ? joined(level.stale, box) : box
	}
	/** Paints the layer with the image transform `scale`, `x`, `y`. */
	paint(ctx: CanvasRenderingContext2D, scale: number, x: number, y: number) {
		const index = levelFor(scale)
		const picture = this.level(index)
		const enlarged = scale * 2 ** index
		ctx.setTransform(enlarged, 0, 0, enlarged, x, y)
		// Enlarged pixels stay sharp, so details can be covered precisely.
		ctx.imageSmoothingEnabled = scale < 3
		ctx.imageSmoothingQuality = scale < 1 ? 'low' : 'high'
		ctx.drawImage(picture, 0, 0)
	}
	private get whole(): Box {
		return { left: 0, top: 0, right: this.source.width, bottom: this.source.height }
	}
	private level(index: number): Source {
		let previous = this.source
		for (let i = 0; i < index; i++) {
			const cell = 2 ** (i + 1)
			const level = (this.levels[i] ||= {
				canvas: createCanvas(
					Math.ceil(this.source.width / cell),
					Math.ceil(this.source.height / cell),
				),
				stale: this.whole,
			})
			if (level.stale) {
				this.halve(previous, level.canvas, level.stale, cell)
				level.stale = null
			}
			previous = level.canvas
		}
		return previous
	}
	/** Between the centres of four pixels, linear smoothing is exactly their average. */
	private halve(from: Source, to: HTMLCanvasElement, box: Box, cell: number) {
		const left = Math.max(0, Math.floor(box.left / cell) - 1)
		const top = Math.max(0, Math.floor(box.top / cell) - 1)
		const width = Math.min(to.width, Math.ceil(box.right / cell) + 1) - left
		const height = Math.min(to.height, Math.ceil(box.bottom / cell) + 1) - top
		if (width <= 0 || height <= 0) return
		const ctx = context(to)
		ctx.imageSmoothingQuality = 'low'
		ctx.clearRect(left, top, width, height)
		ctx.drawImage(from, left * 2, top * 2, width * 2, height * 2, left, top, width, height)
	}
	release() {
		for (const level of this.levels) release(level.canvas)
		this.levels = []
	}
}
