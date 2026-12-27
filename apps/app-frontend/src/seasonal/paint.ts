import type { Ball, Sleigh, SnowWorld } from './snow'

type Context = CanvasRenderingContext2D
export type SnowPalette = { flake: string; ball: string; shade: string; outline: string }
export const palettes: Record<'dark' | 'light', SnowPalette> = {
	dark: { flake: '#ffffff', ball: '#f4f9ff', shade: '#b9cfe6', outline: '#8fa9c455' },
	light: { flake: '#7f9dbd', ball: '#ffffff', shade: '#c3d5e8', outline: '#7f9dbd' },
}

const SPRITE = 32
/** Flakes are copied from these two small pictures, so a frame draws no paths for them. */
export function snowSprites(palette: SnowPalette) {
	const draw = (paint: (context: Context) => void) => {
		const canvas = document.createElement('canvas')
		canvas.width = canvas.height = SPRITE
		const context = canvas.getContext('2d')
		if (context) {
			context.translate(SPRITE / 2, SPRITE / 2)
			paint(context)
		}
		return canvas
	}
	return {
		dot: draw((context) => {
			const glow = context.createRadialGradient(0, 0, 2, 0, 0, SPRITE / 2)
			glow.addColorStop(0, palette.flake)
			glow.addColorStop(0.45, `${palette.flake}cc`)
			glow.addColorStop(1, `${palette.flake}00`)
			context.fillStyle = glow
			context.fillRect(-SPRITE / 2, -SPRITE / 2, SPRITE, SPRITE)
		}),
		crystal: draw((context) => {
			context.strokeStyle = palette.flake
			context.lineWidth = 2
			context.lineCap = 'round'
			for (let arm = 0; arm < 6; arm++) {
				context.beginPath()
				context.moveTo(0, 0)
				context.lineTo(0, -13)
				context.moveTo(-4, -11)
				context.lineTo(0, -7)
				context.lineTo(4, -11)
				context.stroke()
				context.rotate(Math.PI / 3)
			}
		}),
	}
}

/** A hand-pressed ball is never round: the outline waves a little around the radius. */
function crumpled(context: Context, ball: Ball) {
	const steps = 26
	context.beginPath()
	for (let step = 0; step < steps; step++) {
		const turn = (step / steps) * Math.PI * 2
		const radius =
			ball.radius *
			(1 +
				0.045 * Math.sin(turn * 3 + ball.seed) +
				0.035 * Math.sin(turn * 5 + ball.seed * 2) +
				0.022 * Math.sin(turn * 8 + ball.seed * 3))
		context.lineTo(Math.cos(turn) * radius, Math.sin(turn) * radius)
	}
	context.closePath()
}

function paintBall(context: Context, ball: Ball, palette: SnowPalette, marked: boolean) {
	const { radius } = ball
	context.save()
	context.translate(ball.x, ball.y)
	context.lineJoin = 'round'
	context.rotate(ball.angle)
	crumpled(context, ball)
	context.fillStyle = palette.ball
	context.fill()
	context.strokeStyle = marked ? '#ffcf5c' : palette.outline
	context.lineWidth = marked ? 3 : 1
	context.stroke()
	context.clip()
	// The shade stays below while the ball turns under it.
	context.rotate(-ball.angle)
	context.beginPath()
	context.arc(-radius * 0.35, -radius * 0.4, radius * 1.25, 0, Math.PI * 2)
	context.rect(radius * 2, -radius * 2, -radius * 4, radius * 4)
	context.globalAlpha = 0.6
	context.fillStyle = palette.shade
	context.fill('evenodd')
	context.rotate(ball.angle)
	// Creases and dents left by the fingers.
	context.strokeStyle = palette.shade
	context.lineCap = 'round'
	context.lineWidth = Math.max(1, radius * 0.07)
	context.globalAlpha = 0.8
	for (let crease = 0; crease < 5; crease++) {
		const turn = ball.seed + crease * 1.35
		const distance = radius * (0.3 + 0.1 * (crease % 4))
		const start = turn * 1.7
		context.beginPath()
		context.arc(
			Math.cos(turn) * distance,
			Math.sin(turn) * distance,
			radius * (0.16 + 0.05 * (crease % 3)),
			start,
			start + 1.9,
		)
		context.stroke()
	}
	context.restore()
}

/** Dresses a stack of balls: hat, face, scarf, buttons and twig arms. */
function paintSnowman(context: Context, stack: Ball[]) {
	const head = stack[stack.length - 1]!
	const body = stack[stack.length - 2]!
	const coal = '#262b33'
	context.save()
	context.lineCap = 'round'
	context.lineJoin = 'round'
	for (const side of [-1, 1]) {
		const at = (x: number, y: number): [number, number] => [
			body.x + side * body.radius * x,
			body.y + body.radius * y,
		]
		const width = Math.max(1.6, body.radius * 0.1)
		line(context, '#7a5233', width, [at(0.85, -0.2), at(1.5, -0.6), at(1.85, -1)])
		line(context, '#7a5233', width * 0.7, [at(1.5, -0.6), at(1.9, -0.62)])
	}
	for (const ball of stack.slice(0, -1))
		for (const y of ball === body ? [-0.15, 0.25] : [-0.25, 0.15])
			shape(
				context,
				coal,
				oval(ball.x, ball.y + ball.radius * y, ball.radius * 0.09, ball.radius * 0.09),
			)
	context.translate(head.x, head.y)
	context.scale(head.radius, head.radius)
	shape(context, '#c12926', (path) => path.roundRect(-0.82, 0.62, 1.64, 0.34, 0.17))
	shape(context, '#a81f1d', (path) => path.roundRect(0.28, 0.72, 0.32, 0.95, 0.1))
	shape(context, coal, oval(-0.3, -0.18, 0.1, 0.12))
	shape(context, coal, oval(0.3, -0.18, 0.1, 0.12))
	shape(context, '#f08a24', (path) => {
		path.moveTo(-0.04, -0.06)
		path.lineTo(0.78, 0.14)
		path.lineTo(-0.02, 0.2)
	})
	context.beginPath()
	context.arc(0, 0.08, 0.42, 0.75, Math.PI - 0.75)
	context.strokeStyle = coal
	context.lineWidth = 0.08
	context.stroke()
	context.translate(0, -0.66)
	context.rotate(0.08)
	shape(context, '#20262f', (path) => path.roundRect(-0.95, -0.16, 1.9, 0.2, 0.1))
	shape(context, '#20262f', (path) => path.roundRect(-0.6, -1.05, 1.2, 0.95, 0.08))
	shape(context, '#c12926', (path) => path.rect(-0.6, -0.36, 1.2, 0.2))
	context.strokeStyle = '#8fa9c466'
	context.lineWidth = 0.04
	context.strokeRect(-0.6, -1.05, 1.2, 0.95)
	context.restore()
}

function shape(context: Context, fill: string, path: (context: Context) => void) {
	context.beginPath()
	path(context)
	context.fillStyle = fill
	context.fill()
}
function line(context: Context, color: string, width: number, points: [number, number][]) {
	context.beginPath()
	points.forEach(([x, y], index) => (index ? context.lineTo(x, y) : context.moveTo(x, y)))
	context.strokeStyle = color
	context.lineWidth = width
	context.stroke()
}
const oval =
	(x: number, y: number, rx: number, ry: number, turn = 0) =>
	(context: Context) =>
		context.ellipse(x, y, rx, ry, turn, 0, Math.PI * 2)

function paintReindeer(context: Context, time: number) {
	const coat = '#8a5a3a'
	const dark = '#6d4329'
	const swing = Math.sin(time * 9)
	for (const [x, phase, color] of [
		[62, 1, dark],
		[92, -1, dark],
		[66, -1, coat],
		[96, 1, coat],
	] as const) {
		const knee = swing * phase * 6
		line(context, color, 4, [
			[x, 6],
			[x + knee, 17],
			[x + knee * 1.7 - 3, 28],
		])
	}
	shape(context, '#e9d8c4', oval(55, -5, 4.5, 3, -0.6))
	shape(context, coat, oval(79, 0, 24, 11.5))
	shape(context, coat, (path) => {
		path.moveTo(90, -5)
		path.lineTo(103, -29)
		path.lineTo(114, -24)
		path.lineTo(103, 5)
	})
	shape(context, coat, oval(114, -29, 11, 7, 0.25))
	shape(context, dark, oval(102, -36, 5.5, 2.6, -0.5))
	for (const side of [0, 6])
		line(context, '#d9b98c', 2.4, [
			[106 + side, -34],
			[102 + side, -46],
			[95 + side, -52],
		])
	for (const side of [0, 6])
		line(context, '#d9b98c', 2.2, [
			[102 + side, -46],
			[108 + side, -55],
		])
	shape(context, '#1d1512', oval(114, -31, 1.6, 1.8))
	shape(context, '#ff3b3059', oval(125, -26, 7, 7))
	shape(context, '#ff3b30', oval(125, -26, 3.6, 3.6))
	line(context, '#c12926', 4, [
		[96, -14],
		[108, -8],
	])
	shape(context, '#f2c14e', oval(106, -5, 2.6, 2.6))
}

function paintSanta(context: Context, time: number) {
	const wave = Math.sin(time * 5) * 0.35
	shape(context, '#8b5e34', (path) => {
		path.moveTo(-112, 4)
		path.quadraticCurveTo(-124, -36, -98, -38)
		path.quadraticCurveTo(-74, -36, -80, 4)
	})
	line(context, '#f2c14e', 2.5, [
		[-104, -35],
		[-92, -35],
	])
	shape(context, '#c12926', oval(-62, -12, 19, 23))
	shape(context, '#ffffff', (path) => path.rect(-64, -34, 5, 40))
	context.save()
	context.translate(-52, -24)
	context.rotate(-0.9 + wave)
	line(context, '#a81f1d', 9, [
		[0, 0],
		[19, 0],
	])
	shape(context, '#ffffff', oval(20, 0, 3, 5.5))
	shape(context, '#2f7d4a', oval(25, 0, 4.5, 4.5))
	context.restore()
	shape(context, '#f1c7a5', oval(-57, -42, 10, 10))
	shape(context, '#ffffff', (path) => {
		path.moveTo(-67, -42)
		path.quadraticCurveTo(-68, -20, -52, -22)
		path.quadraticCurveTo(-43, -28, -46, -39)
		path.quadraticCurveTo(-56, -35, -67, -42)
	})
	shape(context, '#e58d78', oval(-47, -42, 2.6, 2.4))
	shape(context, '#1d1512', oval(-52, -45, 1.4, 1.6))
	shape(context, '#c12926', (path) => {
		path.moveTo(-68, -48)
		path.quadraticCurveTo(-64, -68, -78, -64)
		path.quadraticCurveTo(-60, -78, -46, -49)
	})
	shape(context, '#ffffff', oval(-57, -49, 12.5, 3.6, -0.05))
	shape(context, '#ffffff', oval(-79, -63, 4.5, 4.5))
}

function paintSleigh(context: Context, sleigh: Sleigh) {
	context.save()
	context.translate(sleigh.x, sleigh.y + Math.sin(sleigh.time * 1.7) * 9)
	context.rotate(Math.cos(sleigh.time * 1.7) * 0.05 * sleigh.direction)
	context.scale(sleigh.direction, 1)
	context.lineCap = 'round'
	context.lineJoin = 'round'
	for (let index = 0; index < 9; index++) {
		const drift = (sleigh.time * 1.4 + index / 9) % 1
		context.globalAlpha = (1 - drift) * 0.9
		shape(
			context,
			index % 2 ? '#ffe39a' : '#ffffff',
			oval(-118 - drift * 90, 10 + Math.sin(index * 2.4) * 14 + drift * 10, 2.2, 2.2),
		)
	}
	context.globalAlpha = 1
	line(context, '#d6b06a', 1.6, [
		[-38, -16],
		[30, -14],
		[106, -10],
	])
	paintReindeer(context, sleigh.time)
	paintSanta(context, sleigh.time)
	shape(context, '#a81f1d', (path) => {
		path.moveTo(-122, -22)
		path.quadraticCurveTo(-112, -8, -84, -8)
		path.lineTo(-46, -8)
		path.quadraticCurveTo(-32, -10, -28, -24)
		path.quadraticCurveTo(-20, 16, -48, 18)
		path.lineTo(-96, 18)
		path.quadraticCurveTo(-120, 14, -122, -22)
	})
	context.beginPath()
	context.moveTo(-122, -22)
	context.quadraticCurveTo(-112, -8, -84, -8)
	context.lineTo(-46, -8)
	context.quadraticCurveTo(-32, -10, -28, -24)
	context.moveTo(-116, 28)
	context.lineTo(-34, 28)
	context.quadraticCurveTo(-14, 28, -18, 14)
	context.moveTo(-96, 18)
	context.lineTo(-98, 28)
	context.moveTo(-52, 18)
	context.lineTo(-50, 28)
	context.strokeStyle = '#f2c14e'
	context.lineWidth = 3
	context.stroke()
	context.restore()
}

export function paintSnow(
	context: Context,
	world: SnowWorld,
	sprites: ReturnType<typeof snowSprites>,
	palette: SnowPalette,
) {
	if (world.sleigh) paintSleigh(context, world.sleigh)
	for (const flake of world.flakes) {
		const size = flake.crystal ? 6 + flake.depth * 8 : 3 + flake.depth * 6
		context.globalAlpha = 0.25 + flake.depth * 0.5
		if (!flake.crystal) {
			context.drawImage(sprites.dot, flake.x - size / 2, flake.y - size / 2, size, size)
			continue
		}
		context.save()
		context.translate(flake.x, flake.y)
		context.rotate(flake.phase * 0.6)
		context.drawImage(sprites.crystal, -size / 2, -size / 2, size, size)
		context.restore()
	}
	context.fillStyle = palette.flake
	for (const spark of world.sparks) {
		context.globalAlpha = Math.max(0, Math.min(1, spark.life * 1.5))
		context.beginPath()
		context.arc(spark.x, spark.y, spark.size, 0, Math.PI * 2)
		context.fill()
	}
	context.globalAlpha = 1
	const paintFigure = (ball: Ball) => {
		paintBall(context, ball, palette, ball === world.target)
		for (const item of world.balls) if (item.base === ball) paintFigure(item)
	}
	for (const ball of world.balls) if (!ball.base) paintFigure(ball)
	for (const stack of world.snowmen()) paintSnowman(context, stack)
}
