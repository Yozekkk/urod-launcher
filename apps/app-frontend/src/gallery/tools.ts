import { reactive, watch } from 'vue'
import { parseHex, RECENT_LIMIT, rememberColor } from './color.ts'
import type { ShapeKind } from './geometry.ts'

export type Tool = 'brush' | 'eraser' | 'blur' | 'shape'
export const shapeKinds: readonly ShapeKind[] = [
	'arrow',
	'line',
	'rectangle',
	'square',
	'ellipse',
	'circle',
	'triangle',
]
export const limits = {
	brush: { min: 1, max: 120 },
	eraser: { min: 4, max: 240 },
	blur: { min: 12, max: 300 },
	shape: { min: 1, max: 60 },
} as const
const STORAGE = 'urod:screenshot-editor'
const defaults = {
	color: '#c12926',
	recent: [] as string[],
	sizes: { brush: 10, eraser: 48, blur: 90, shape: 8 } as Record<Tool, number>,
	/** Percent. */
	opacity: { brush: 100, shape: 100 },
	strength: 60,
	shape: 'arrow' as ShapeKind,
	fill: false,
}
export type ToolSettings = typeof defaults

/** Settings come from an editable local file, so every value is checked. */
export function restoreSettings(text: string | null): ToolSettings {
	const result = structuredClone(defaults)
	let saved: Partial<Record<keyof ToolSettings, unknown>>
	try {
		saved = Object(JSON.parse(text || '{}'))
	} catch {
		return result
	}
	const number = (value: unknown, fallback: number, min: number, max: number) =>
		typeof value === 'number' && Number.isFinite(value)
			? Math.round(Math.min(max, Math.max(min, value)))
			: fallback
	const color = (value: unknown) => (typeof value === 'string' ? parseHex(value) : null)
	const sizes = Object(saved.sizes)
	for (const tool of Object.keys(limits) as Tool[])
		result.sizes[tool] = number(sizes[tool], result.sizes[tool], limits[tool].min, limits[tool].max)
	const opacity = Object(saved.opacity)
	result.opacity.brush = number(opacity.brush, 100, 5, 100)
	result.opacity.shape = number(opacity.shape, 100, 5, 100)
	result.strength = number(saved.strength, result.strength, 1, 100)
	result.color = color(saved.color) || result.color
	if (Array.isArray(saved.recent))
		result.recent = [...new Set(saved.recent.map(color).filter((item) => item !== null))].slice(
			0,
			RECENT_LIMIT,
		)
	if (shapeKinds.includes(saved.shape as ShapeKind)) result.shape = saved.shape as ShapeKind
	result.fill = saved.fill === true
	return result
}

let shared: ToolSettings | undefined
export function useToolSettings() {
	if (!shared) {
		shared = reactive(restoreSettings(localStorage.getItem(STORAGE)))
		watch(shared, (value) => localStorage.setItem(STORAGE, JSON.stringify(value)))
	}
	const settings = shared
	return {
		settings,
		/** Colours become "recent" when they are used on the picture, not while dragging. */
		rememberColor() {
			if (settings.recent[0] !== settings.color)
				settings.recent = rememberColor(settings.recent, settings.color)
		},
	}
}
