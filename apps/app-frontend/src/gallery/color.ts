export type Hsv = { h: number; s: number; v: number }

export const basicColors = [
	'#ffffff',
	'#000000',
	'#848488',
	'#c12926',
	'#ff5c39',
	'#ffb52e',
	'#ffe94a',
	'#4fd16a',
	'#2fc7d6',
	'#3b82f6',
	'#8b5cf6',
	'#f062b4',
] as const
export const RECENT_LIMIT = 6

/** Accepts `#abc`, `abc` and `#aabbcc`; everything else is `null`. */
export function parseHex(text: string): string | null {
	const value = text.trim().replace(/^#/, '').toLowerCase()
	if (/^[0-9a-f]{3}$/.test(value)) return `#${[...value].map((digit) => digit + digit).join('')}`
	return /^[0-9a-f]{6}$/.test(value) ? `#${value}` : null
}
export function hsvToHex({ h, s, v }: Hsv): string {
	const channel = (offset: number) => {
		const k = (offset + h / 60) % 6
		const value = v - v * s * Math.max(0, Math.min(k, 4 - k, 1))
		return Math.round(value * 255)
			.toString(16)
			.padStart(2, '0')
	}
	return `#${channel(5)}${channel(3)}${channel(1)}`
}
export function hexToHsv(hex: string): Hsv {
	const number = parseInt(hex.slice(1), 16)
	const r = (number >> 16) / 255
	const g = ((number >> 8) & 255) / 255
	const b = (number & 255) / 255
	const v = Math.max(r, g, b)
	const range = v - Math.min(r, g, b)
	let h = 0
	if (range) {
		if (v === r) h = ((g - b) / range + 6) % 6
		else if (v === g) h = (b - r) / range + 2
		else h = (r - g) / range + 4
	}
	return { h: h * 60, s: v ? range / v : 0, v }
}
export function rememberColor(recent: readonly string[], color: string): string[] {
	return [color, ...recent.filter((item) => item !== color)].slice(0, RECENT_LIMIT)
}
