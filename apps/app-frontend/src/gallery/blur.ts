/**
 * Pixel blur of the screenshot editor. `CanvasRenderingContext2D.filter` is missing in WebKitGTK,
 * so the same code runs on Windows and Linux. Three box passes are visually a Gaussian blur.
 */
export function boxBlur(data: Uint8ClampedArray, width: number, height: number, radius: number) {
	if (radius < 1 || !width || !height) return
	const buffer = new Uint8ClampedArray(data.length)
	for (let pass = 0; pass < 3; pass++) {
		blurLines(data, buffer, width, height, 4, width * 4, radius)
		blurLines(buffer, data, height, width, width * 4, 4, radius)
	}
}
/** Running mean over every line; pixels outside the picture repeat its edge. */
function blurLines(
	source: Uint8ClampedArray,
	target: Uint8ClampedArray,
	length: number,
	lines: number,
	step: number,
	lineStep: number,
	radius: number,
) {
	const scale = 1 / (radius * 2 + 1)
	const last = length - 1
	for (let line = 0; line < lines; line++) {
		const start = line * lineStep
		for (let channel = 0; channel < 4; channel++) {
			const base = start + channel
			const end = base + last * step
			let sum = source[base] * (radius + 1)
			for (let i = 1; i <= radius; i++) sum += source[base + Math.min(i, last) * step]
			for (let i = 0; i < length; i++) {
				const at = base + i * step
				target[at] = sum * scale
				const enter = i + radius + 1 > last ? end : at + (radius + 1) * step
				const leave = i - radius < 0 ? base : at - radius * step
				sum += source[enter] - source[leave]
			}
		}
	}
}
/** Large radii work on a reduced copy: the result looks the same and costs a fraction. */
export function reduction(radius: number) {
	return radius < 6 ? 1 : radius < 14 ? 2 : radius < 28 ? 4 : 8
}
/** 1–100 % becomes a radius that looks equal on every resolution. */
export function blurRadius(strength: number, imageWidth: number) {
	return Math.max(2, Math.round((2 + strength * 0.34) * Math.max(0.5, imageWidth / 1920)))
}
