import { arrowHead, trianglePoints, type Point, type ShapeKind } from './geometry.ts'
import type { ShapeOp, StrokeOp } from './history.ts'

type Context = CanvasRenderingContext2D
export function createCanvas(width: number, height: number) {
	const canvas = document.createElement('canvas')
	canvas.width = width
	canvas.height = height
	return canvas
}
export function context(canvas: HTMLCanvasElement, readable = false): Context {
	const result = canvas.getContext('2d', { willReadFrequently: readable })
	if (!result) throw new Error('Не удалось создать холст: недостаточно видеопамяти.')
	return result
}
/**
 * Reduces a picture in steps of at most a half: one large step skips pixels, while every small
 * one averages all of them.
 */
export async function shrink(
	source: ImageBitmap,
	width: number,
	height: number,
): Promise<ImageBitmap> {
	let current: CanvasImageSource = source
	let size = { x: source.width, y: source.height }
	const used: HTMLCanvasElement[] = []
	try {
		while (size.x > width || size.y > height) {
			size = {
				x: Math.max(width, Math.ceil(size.x / 2)),
				y: Math.max(height, Math.ceil(size.y / 2)),
			}
			const step = createCanvas(size.x, size.y)
			const ctx = context(step)
			ctx.imageSmoothingQuality = 'high'
			ctx.drawImage(current, 0, 0, size.x, size.y)
			used.push(step)
			current = step
		}
		return await createImageBitmap(current)
	} finally {
		used.forEach(release)
	}
}
/** Frees the pixels at once instead of waiting for the garbage collector. */
export function release(canvas: HTMLCanvasElement) {
	canvas.width = 0
	canvas.height = 0
}

/**
 * Smooth curve through the middles of the pointer samples.
 * With `start` only the part after that sample is added, which is how a live stroke grows.
 */
export function traceStroke(ctx: Context, points: readonly number[], start = 0, finish = true) {
	const count = points.length / 2
	const x = (i: number) => points[i * 2]
	const y = (i: number) => points[i * 2 + 1]
	const middle = (i: number) => [(x(i) + x(i + 1)) / 2, (y(i) + y(i + 1)) / 2] as const
	ctx.beginPath()
	if (start < 1) ctx.moveTo(x(0), y(0))
	else ctx.moveTo(...middle(start - 1))
	// A click without movement is a dot: round caps need a segment to sit on.
	if (count === 1) ctx.lineTo(x(0) + 0.01, y(0))
	if (start < 1 && count > 1) ctx.lineTo(...middle(0))
	for (let i = Math.max(1, start); i < count - 1; i++)
		ctx.quadraticCurveTo(x(i), y(i), ...middle(i))
	if (finish && count > 1) ctx.lineTo(x(count - 1), y(count - 1))
}
export function strokeStyle(ctx: Context, size: number, style: string | CanvasPattern) {
	ctx.lineWidth = size
	ctx.lineCap = 'round'
	ctx.lineJoin = 'round'
	ctx.strokeStyle = style
}
export function paintStroke(ctx: Context, op: StrokeOp) {
	ctx.save()
	if (op.type === 'eraser') ctx.globalCompositeOperation = 'destination-out'
	else ctx.globalAlpha = op.alpha
	strokeStyle(ctx, op.size, op.type === 'eraser' ? '#000' : op.color)
	traceStroke(ctx, op.points)
	ctx.stroke()
	ctx.restore()
}
/** Opaque shape; transparency is applied to the finished shape, so overlaps do not show. */
export function paintShape(
	ctx: Context,
	shape: { kind: ShapeKind; from: Point; to: Point; size: number; color: string; fill: boolean },
) {
	const { kind, from, to, size, color, fill } = shape
	ctx.save()
	strokeStyle(ctx, size, color)
	ctx.fillStyle = color
	ctx.beginPath()
	if (kind === 'line' || kind === 'arrow') {
		const head = kind === 'arrow' ? arrowHead(from, to, size) : null
		ctx.moveTo(from.x, from.y)
		ctx.lineTo(head ? head.neck.x : to.x, head ? head.neck.y : to.y)
		ctx.stroke()
		if (head) {
			ctx.beginPath()
			ctx.moveTo(to.x, to.y)
			ctx.lineTo(head.left.x, head.left.y)
			ctx.lineTo(head.right.x, head.right.y)
			ctx.closePath()
			ctx.lineWidth = size * 0.5
			ctx.fill()
			ctx.stroke()
		}
		ctx.restore()
		return
	}
	const left = Math.min(from.x, to.x)
	const top = Math.min(from.y, to.y)
	const width = Math.abs(to.x - from.x)
	const height = Math.abs(to.y - from.y)
	if (kind === 'ellipse' || kind === 'circle')
		ctx.ellipse(left + width / 2, top + height / 2, width / 2, height / 2, 0, 0, Math.PI * 2)
	else if (kind === 'triangle') {
		const [apex, right, start] = trianglePoints(from, to)
		ctx.moveTo(apex.x, apex.y)
		ctx.lineTo(right.x, right.y)
		ctx.lineTo(start.x, start.y)
		ctx.closePath()
	} else {
		// Pointed corners are what one expects from a frame around a detail.
		ctx.lineJoin = 'miter'
		ctx.rect(left, top, width, height)
	}
	if (fill) ctx.fill()
	ctx.stroke()
	ctx.restore()
}
export function paintOp(ctx: Context, op: StrokeOp | ShapeOp) {
	if (op.type !== 'shape') return paintStroke(ctx, op)
	if (op.alpha >= 1) return paintShape(ctx, op)
	const { left, top, right, bottom } = op.box
	const group = createCanvas(Math.max(1, right - left), Math.max(1, bottom - top))
	const inner = context(group)
	inner.translate(-left, -top)
	paintShape(inner, op)
	ctx.save()
	ctx.globalAlpha = op.alpha
	ctx.drawImage(group, left, top)
	ctx.restore()
	release(group)
}
