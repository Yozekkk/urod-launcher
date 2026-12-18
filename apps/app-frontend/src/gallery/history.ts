import type { Box, Point, ShapeKind } from './geometry.ts'

/** Everything that can be undone. Operations are kept as data, never as copies of the picture. */
export type StrokeOp = {
	type: 'brush' | 'eraser' | 'blur'
	/** Flat `[x, y, x, y…]` in image pixels. */
	points: number[]
	size: number
	color: string
	alpha: number
	/** Blur only. */
	radius: number
	box: Box
}
export type ShapeOp = {
	type: 'shape'
	kind: ShapeKind
	from: Point
	to: Point
	size: number
	color: string
	alpha: number
	fill: boolean
	box: Box
}
export type ClearOp = { type: 'clear' }
export type Op = StrokeOp | ShapeOp | ClearOp

type Entry = { id: number; op: Op }

export class History {
	private done: Entry[] = []
	private undone: Entry[] = []
	private next = 1
	private saved = 0

	get canUndo() {
		return this.done.length > 0
	}
	get canRedo() {
		return this.undone.length > 0
	}
	/** Operations that form the current picture: everything after the last clearing. */
	get active(): Op[] {
		const ops = this.done.map((entry) => entry.op)
		return ops.slice(ops.map((op) => op.type).lastIndexOf('clear') + 1)
	}
	/** Zero is the untouched original, also after a clearing. */
	private get state() {
		const last = this.done[this.done.length - 1]
		return !last || last.op.type === 'clear' ? 0 : last.id
	}
	get edited() {
		return this.state !== 0
	}
	get dirty() {
		return this.state !== 0 && this.state !== this.saved
	}
	/** Returns the undone operations that can no longer be repeated. */
	push(op: Op): Op[] {
		const dropped = this.undone.map((entry) => entry.op)
		this.done.push({ id: this.next++, op })
		this.undone = []
		return dropped
	}
	undo(): Op | null {
		const entry = this.done.pop()
		if (!entry) return null
		this.undone.push(entry)
		return entry.op
	}
	redo(): Op | null {
		const entry = this.undone.pop()
		if (!entry) return null
		this.done.push(entry)
		return entry.op
	}
	/** Identifies the current picture, so a slow save does not cover later edits. */
	mark() {
		return this.state
	}
	markSaved(state: number) {
		this.saved = state
	}
}
