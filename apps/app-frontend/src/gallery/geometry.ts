/** Geometry of the screenshot editor. Pure, in image pixels, so it can be unit tested. */
export type Point = { x: number; y: number }
export type Box = { left: number; top: number; right: number; bottom: number }
export type View = { scale: number; x: number; y: number }
export type ShapeKind =
	'arrow' | 'line' | 'rectangle' | 'square' | 'ellipse' | 'circle' | 'triangle'

const EQUILATERAL = Math.sqrt(3) / 2
const signOf = (value: number) => (value < 0 ? -1 : 1)

/** The end point of a drag after the rules of the shape and Shift are applied. */
export function constrain(kind: ShapeKind, from: Point, to: Point, shift: boolean): Point {
	const dx = to.x - from.x
	const dy = to.y - from.y
	if (kind === 'line' || kind === 'arrow') {
		if (!shift) return to
		const step = Math.PI / 4
		const angle = Math.round(Math.atan2(dy, dx) / step) * step
		// The projection keeps the end under the pointer instead of running ahead of it.
		const length = dx * Math.cos(angle) + dy * Math.sin(angle)
		return { x: from.x + Math.cos(angle) * length, y: from.y + Math.sin(angle) * length }
	}
	if (kind === 'triangle') {
		if (!shift) return to
		const side = Math.max(Math.abs(dx), Math.abs(dy) / EQUILATERAL)
		return { x: from.x + signOf(dx) * side, y: from.y + signOf(dy) * side * EQUILATERAL }
	}
	if (!shift && kind !== 'square' && kind !== 'circle') return to
	const side = Math.max(Math.abs(dx), Math.abs(dy))
	return { x: from.x + signOf(dx) * side, y: from.y + signOf(dy) * side }
}

/** Corners of the triangle: the apex is on the side where the drag began. */
export function trianglePoints(from: Point, to: Point): [Point, Point, Point] {
	return [
		{ x: (from.x + to.x) / 2, y: from.y },
		{ x: to.x, y: to.y },
		{ x: from.x, y: to.y },
	]
}

/** The head shrinks on short arrows, so it never becomes longer than the arrow itself. */
export function arrowHead(from: Point, to: Point, size: number) {
	const length = Math.hypot(to.x - from.x, to.y - from.y)
	if (!length) return null
	const head = Math.min(length, size * 3.4 + 6)
	const half = head * 0.42
	const ux = (to.x - from.x) / length
	const uy = (to.y - from.y) / length
	const neck = { x: to.x - ux * head, y: to.y - uy * head }
	return {
		neck,
		left: { x: neck.x - uy * half, y: neck.y + ux * half },
		right: { x: neck.x + uy * half, y: neck.y - ux * half },
	}
}

/** Bounds of a flat `[x, y, x, y…]` list grown by `pad`. */
export function boundsOf(points: ArrayLike<number>, pad: number): Box {
	const box = { left: Infinity, top: Infinity, right: -Infinity, bottom: -Infinity }
	for (let i = 0; i + 1 < points.length; i += 2) {
		box.left = Math.min(box.left, points[i])
		box.right = Math.max(box.right, points[i])
		box.top = Math.min(box.top, points[i + 1])
		box.bottom = Math.max(box.bottom, points[i + 1])
	}
	return {
		left: Math.floor(box.left - pad),
		top: Math.floor(box.top - pad),
		right: Math.ceil(box.right + pad),
		bottom: Math.ceil(box.bottom + pad),
	}
}
/** The smallest box around both. */
export const joined = (a: Box, b: Box): Box => ({
	left: Math.min(a.left, b.left),
	top: Math.min(a.top, b.top),
	right: Math.max(a.right, b.right),
	bottom: Math.max(a.bottom, b.bottom),
})
export const intersects = (a: Box, b: Box) =>
	a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom

/** Calls `visit` for every tile that a round brush touches on the way from `a` to `b`. */
export function tilesAlong(
	a: Point,
	b: Point,
	radius: number,
	tile: number,
	columns: number,
	rows: number,
	visit: (column: number, row: number) => void,
) {
	const steps = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / (tile / 4)))
	// Samples are at most a quarter tile apart; half of that closes the gaps between them.
	const reach = radius + tile / 8 + 1
	for (let i = 0; i <= steps; i++) {
		const x = a.x + ((b.x - a.x) * i) / steps
		const y = a.y + ((b.y - a.y) * i) / steps
		const right = Math.min(columns - 1, Math.floor((x + reach) / tile))
		const bottom = Math.min(rows - 1, Math.floor((y + reach) / tile))
		for (let row = Math.max(0, Math.floor((y - reach) / tile)); row <= bottom; row++)
			for (let column = Math.max(0, Math.floor((x - reach) / tile)); column <= right; column++)
				visit(column, row)
	}
}

/** The whole image centred in the window; small images are not enlarged. */
/** Edited screenshots are Full HD at most: 1920 on the long side, 1080 on the short one. */
export const LIMIT = { long: 1920, short: 1080 }
/** Proportions are kept and small pictures are never enlarged. The launcher checks the same. */
export function limitSize(width: number, height: number): Point {
	const scale = Math.min(
		LIMIT.long / Math.max(width, height),
		LIMIT.short / Math.max(1, Math.min(width, height)),
	)
	if (scale >= 1) return { x: width, y: height }
	return { x: Math.max(1, Math.round(width * scale)), y: Math.max(1, Math.round(height * scale)) }
}
export function fitView(image: Point, stage: Point, padding: number, maximum = 1): View {
	const scale = Math.min(
		maximum,
		Math.max(0.01, (stage.x - padding * 2) / image.x),
		Math.max(0.01, (stage.y - padding * 2) / image.y),
	)
	return { scale, x: (stage.x - image.x * scale) / 2, y: (stage.y - image.y * scale) / 2 }
}
/** Changes the scale while the image point under `at` stays where it is. */
export function zoomView(view: View, scale: number, at: Point): View {
	const ratio = scale / view.scale
	return { scale, x: at.x - (at.x - view.x) * ratio, y: at.y - (at.y - view.y) * ratio }
}
/** A small image stays centred, a large one cannot be pushed out of the window. */
export function clampView(view: View, image: Point, stage: Point, margin: number): View {
	const axis = (offset: number, size: number, room: number) =>
		size + margin * 2 <= room
			? (room - size) / 2
			: Math.min(margin, Math.max(room - size - margin, offset))
	return {
		scale: view.scale,
		x: axis(view.x, image.x * view.scale, stage.x),
		y: axis(view.y, image.y * view.scale, stage.y),
	}
}
