export type Flake = { x: number; y: number; depth: number; phase: number; crystal: boolean }
export type Ball = {
	x: number
	y: number
	vx: number
	vy: number
	radius: number
	angle: number
	/** Seconds until a resting ball starts to melt. Only the lowest ball of a figure counts. */
	rest: number
	/** Gives every ball its own crumpled outline. */
	seed: number
	/** The ball this one is stuck to, and the place it takes there. */
	base: Ball | null
	side: Side
	offsetX: number
	offsetY: number
}
type Side = 'top' | 'left' | 'right'
export type Spark = { x: number; y: number; vx: number; vy: number; life: number; size: number }
export type Sleigh = { x: number; y: number; direction: 1 | -1; time: number }

export const SLEIGH_WIDTH = 270
const SLEIGH_SPEED = 135
const FIRST_SLEIGH = 15
const MAX_BALLS = 14
const MAX_SPARKS = 80
export const MAX_RADIUS = 38
const BURST_RADIUS = 5
const BURST_SPEED = 620
const GRAVITY = 1100
const REST_SECONDS = 45
const FIGURE_SECONDS = 120
const SNOWMAN_SECONDS = 600
const HIT_SPEED = 450
const MELT_SPEED = 9
/** A press has to travel this far before it starts a ball, so ordinary clicks leave nothing. */
const ROLL_START = 18
const CLICK_DISTANCE = 5

type Sample = { x: number; y: number; time: number }

/** Snow, snowballs and the sleigh. Holds no DOM objects; coordinates are CSS pixels. */
export class SnowWorld {
	readonly flakes: Flake[] = []
	readonly balls: Ball[] = []
	readonly sparks: Spark[] = []
	sleigh: Sleigh | null = null
	held: Ball | null = null
	/** The ball that the held one sticks to when it is let go. */
	target: Ball | null = null
	private rolling = false
	private travelled = 0
	private grip = { x: 0, y: 0 }
	private samples: Sample[] = []
	private spawning = true
	private nextSleigh = FIRST_SLEIGH
	private time = 0
	private width = 0
	private height = 0
	private count = 0
	private readonly density: number
	private readonly random: () => number

	constructor(density = 1, random: () => number = Math.random) {
		this.density = density
		this.random = random
	}

	resize(width: number, height: number) {
		const scaleX = this.width ? width / this.width : 1
		this.width = width
		this.height = height
		for (const flake of this.flakes) flake.x *= scaleX
		for (const ball of this.balls) {
			ball.x = Math.min(ball.x, width - ball.radius)
			ball.y = Math.min(ball.y, height - ball.radius)
		}
		const count = Math.round(Math.min(110, (width * height) / 13_000) * this.density)
		this.flakes.length = Math.min(this.flakes.length, count)
		while (this.spawning && this.flakes.length < count)
			this.flakes.push(this.flake(this.random() * height))
		this.count = count
	}

	/** Without new flakes the last ones fall out of the window and the world becomes idle. */
	setSpawning(on: boolean) {
		if (this.spawning === on) return
		this.spawning = on
		if (!on) {
			this.release()
			for (const ball of this.balls) if (!this.keeps(ball)) ball.rest = Math.min(ball.rest, 1)
			return
		}
		// Returning snow starts above the window instead of popping up in the middle of it.
		while (this.flakes.length < this.count)
			this.flakes.push(this.flake(-this.random() * this.height))
	}

	get idle() {
		return (
			!this.spawning &&
			!this.flakes.length &&
			this.balls.every((ball) => this.keeps(ball) && this.lies(ball)) &&
			!this.sparks.length &&
			!this.sleigh
		)
	}

	ballAt(x: number, y: number) {
		return [...this.balls]
			.reverse()
			.find((ball) => Math.hypot(ball.x - x, ball.y - y) <= Math.max(ball.radius, 12) + 4)
	}

	/** Picks up the ball under the pointer or, on an empty place, gets ready to roll a new one. */
	press(x: number, y: number, canRoll: boolean) {
		this.held = this.ballAt(x, y) || null
		this.grip = this.held ? { x: this.held.x - x, y: this.held.y - y } : { x: 0, y: 0 }
		this.rolling = !this.held && canRoll
		this.travelled = 0
		this.samples = [{ x, y, time: this.time }]
		return !!this.held || this.rolling
	}

	move(x: number, y: number) {
		if (!this.held && !this.rolling) return
		const last = this.samples[this.samples.length - 1]!
		const distance = Math.hypot(x - last.x, y - last.y)
		this.travelled += distance
		this.samples.push({ x, y, time: this.time })
		if (this.samples.length > 6) this.samples.shift()
		if (!this.held) {
			if (this.travelled < ROLL_START) return
			this.held = {
				x,
				y,
				vx: 0,
				vy: 0,
				radius: 4,
				angle: 0,
				rest: REST_SECONDS,
				seed: this.random() * 100,
				base: null,
				side: 'top',
				offsetX: 0,
				offsetY: 0,
			}
			if (this.balls.length >= MAX_BALLS)
				this.burst(this.balls.find((item) => !this.keeps(item)) || this.balls[0]!)
			this.balls.push(this.held)
		}
		const ball = this.held
		// Pulling a ball out of a figure takes along only what stands on it.
		if (ball.base && this.travelled >= CLICK_DISTANCE) this.detach(ball)
		if (ball.base) return
		ball.x = x + this.grip.x
		ball.y = y + this.grip.y
		if (!this.balls.some((item) => item.base === ball))
			ball.angle += (x - last.x) / Math.max(ball.radius, 6)
		// The thicker the ball, the longer the way to the next layer of snow.
		if (this.rolling)
			ball.radius = Math.min(MAX_RADIUS, ball.radius + (distance * 0.2) / ball.radius)
	}

	/** Lets go of the ball: a moving pointer throws it, a press without movement breaks it. */
	release() {
		const ball = this.held
		const target = this.target
		this.target = null
		const wasClick = !this.rolling && this.travelled < CLICK_DISTANCE
		this.held = null
		this.rolling = false
		if (!ball) return
		if (wasClick) {
			this.burst(ball)
			return
		}
		if (ball.base) return
		const last = this.samples[this.samples.length - 1]!
		const first = this.samples.find((sample) => this.time - sample.time < 0.12)
		const elapsed = first ? Math.max(this.time - first.time, 0.016) : 0
		const limit = (value: number) => Math.max(-2200, Math.min(2200, value))
		ball.vx = first ? limit((last.x - first.x) / elapsed) : 0
		ball.vy = first ? limit((last.y - first.y) / elapsed) : 0
		ball.rest = Math.max(ball.rest, REST_SECONDS)
		if (target && Math.abs(ball.vx) < HIT_SPEED) this.stick(ball, target)
	}

	step(seconds: number) {
		this.time += seconds
		this.stepFlakes(seconds)
		for (const ball of [...this.balls])
			if (!ball.base && ball !== this.held && this.balls.includes(ball))
				this.stepBall(ball, seconds)
		this.layout(seconds)
		this.target = this.held && !this.held.base ? this.neighbour(this.held, 14) : null
		for (let index = this.sparks.length - 1; index >= 0; index--) {
			const spark = this.sparks[index]!
			spark.life -= seconds * 1.6
			spark.vy += GRAVITY * 0.35 * seconds
			spark.x += spark.vx * seconds
			spark.y += spark.vy * seconds
			if (spark.life <= 0) this.sparks.splice(index, 1)
		}
		this.stepSleigh(seconds)
	}

	private flake(y: number): Flake {
		const depth = 0.35 + this.random() * 0.65
		return {
			x: this.random() * this.width,
			y,
			depth,
			phase: this.random() * Math.PI * 2,
			crystal: depth > 0.8,
		}
	}

	private stepFlakes(seconds: number) {
		const held = this.rolling ? this.held : null
		for (let index = this.flakes.length - 1; index >= 0; index--) {
			const flake = this.flakes[index]!
			flake.phase += seconds * (0.5 + flake.depth * 0.6)
			flake.y += (18 + flake.depth * 44) * seconds
			flake.x += Math.sin(flake.phase) * 14 * flake.depth * seconds
			let gone = flake.y > this.height + 8
			if (held) {
				const dx = held.x - flake.x
				const dy = held.y - flake.y
				const distance = Math.hypot(dx, dy)
				if (distance < held.radius + 4) {
					held.radius = Math.min(MAX_RADIUS, held.radius + 0.7)
					gone = true
				} else if (distance < 120) {
					const pull = (420 * seconds * (1 - distance / 120)) / distance
					flake.x += dx * pull
					flake.y += dy * pull
				}
			}
			if (!gone) continue
			if (this.spawning) this.flakes[index] = this.flake(-8)
			else this.flakes.splice(index, 1)
		}
	}

	rootOf(ball: Ball): Ball {
		return ball.base ? this.rootOf(ball.base) : ball
	}
	/** The balls standing on each other, from the lowest to the highest. */
	stack(bottom: Ball): Ball[] {
		const above = this.balls.find((item) => item.base === bottom && item.side === 'top')
		return above ? [bottom, ...this.stack(above)] : [bottom]
	}
	/** Every stack of three or more balls is a snowman. */
	snowmen() {
		return this.balls
			.filter((ball) => !ball.base || ball.side !== 'top')
			.map((ball) => this.stack(ball))
			.filter((stack) => stack.length >= 3)
	}
	private keeps(ball: Ball) {
		const root = this.rootOf(ball)
		return this.snowmen().some((stack) => this.rootOf(stack[0]!) === root)
	}
	private lies(ball: Ball) {
		const root = this.rootOf(ball)
		return root !== this.held && root.y >= this.height - root.radius - 1
	}
	/** The closest ball of another figure within reach. */
	private neighbour(ball: Ball, reach: number) {
		let best: Ball | null = null
		let shortest = Infinity
		for (const other of this.balls) {
			if (this.rootOf(other) === ball) continue
			const gap = Math.hypot(other.x - ball.x, other.y - ball.y) - other.radius - ball.radius
			if (gap < reach && gap < shortest) {
				shortest = gap
				best = other
			}
		}
		return best
	}
	private stick(ball: Ball, other: Ball) {
		const dx = ball.x - other.x
		const above = ball.y < other.y - (ball.radius + other.radius) * 0.35
		const side: Side = above ? 'top' : dx < 0 ? 'left' : 'right'
		let base = other
		for (;;) {
			const taken = this.balls.find((item) => item.base === base && item.side === side)
			if (!taken) break
			base = taken
		}
		ball.base = base
		ball.side = side
		ball.offsetX = ball.x - base.x
		ball.offsetY = ball.y - base.y
		ball.vx = ball.vy = 0
		const root = this.rootOf(ball)
		const snowman = this.keeps(ball)
		root.rest = Math.max(root.rest, snowman ? SNOWMAN_SECONDS : FIGURE_SECONDS)
		this.spray(ball.x, ball.y + ball.radius * 0.8, snowman ? 16 : 6)
	}
	private detach(ball: Ball) {
		ball.base = null
		ball.vx = ball.vy = 0
		ball.rest = REST_SECONDS
	}
	/** Stuck balls slide to their place and follow the ball they are stuck to. */
	private layout(seconds: number) {
		const place = (base: Ball) => {
			for (const ball of this.balls) {
				if (ball.base !== base) continue
				const reach = (ball.radius + base.radius) * 0.84
				const x = ball.side === 'top' ? 0 : ball.side === 'left' ? -reach : reach
				// Side by side, both balls lie on the same ground.
				const y = ball.side === 'top' ? -reach : base.radius - ball.radius
				const ease = Math.min(1, seconds * 14)
				ball.offsetX += (x - ball.offsetX) * ease
				ball.offsetY += (y - ball.offsetY) * ease
				ball.x = base.x + ball.offsetX
				ball.y = base.y + ball.offsetY
				place(ball)
			}
		}
		for (const ball of this.balls) if (!ball.base) place(ball)
	}

	private stepBall(ball: Ball, seconds: number) {
		const floor = this.height - ball.radius
		ball.vy += GRAVITY * seconds
		ball.x += ball.vx * seconds
		ball.y += ball.vy * seconds
		const other = this.neighbour(ball, -2)
		if (other && this.rootOf(other) !== this.held) {
			if (Math.abs(ball.vx) > HIT_SPEED) {
				this.burst(other)
				return this.burstAll(ball)
			}
			return this.stick(ball, other)
		}
		const side = ball.x < ball.radius || ball.x > this.width - ball.radius
		if (side) {
			if (Math.abs(ball.vx) > BURST_SPEED) return this.burstAll(ball)
			ball.x = Math.max(ball.radius, Math.min(this.width - ball.radius, ball.x))
			ball.vx *= -0.35
		}
		if (ball.y < ball.radius && ball.vy < -BURST_SPEED) return this.burstAll(ball)
		if (ball.y >= floor) {
			// A dropped ball lands softly; only a thrown one breaks against the edge.
			if (Math.hypot(ball.vx, ball.vy) > BURST_SPEED * 2.2) return this.burstAll(ball)
			ball.y = floor
			ball.vy = ball.vy > 160 ? -ball.vy * 0.22 : 0
			const loaded = this.balls.some((item) => item.base === ball)
			ball.vx *= Math.exp((loaded ? -9 : -2.2) * seconds)
			if (!loaded) ball.angle += (ball.vx * seconds) / ball.radius
			ball.rest -= seconds
			if (ball.rest <= 0) {
				ball.radius -= MELT_SPEED * seconds
				if (ball.radius < 2) this.remove(ball)
			}
		}
	}

	/** What stood on the ball falls down as a figure of its own. */
	private remove(ball: Ball) {
		const index = this.balls.indexOf(ball)
		if (index >= 0) this.balls.splice(index, 1)
		for (const item of this.balls) if (item.base === ball) this.detach(item)
	}
	private burstAll(ball: Ball) {
		for (const item of this.balls.filter((other) => this.rootOf(other) === ball)) this.burst(item)
	}
	private burst(ball: Ball) {
		this.remove(ball)
		this.spray(ball.x, ball.y, Math.round(8 + Math.max(0, ball.radius - BURST_RADIUS) * 0.6))
	}
	private spray(x: number, y: number, wanted: number) {
		const count = Math.min(wanted, MAX_SPARKS - this.sparks.length)
		for (let item = 0; item < count; item++) {
			const angle = this.random() * Math.PI * 2
			const speed = 60 + this.random() * 220
			this.sparks.push({
				x,
				y,
				vx: Math.cos(angle) * speed,
				vy: Math.sin(angle) * speed - 90,
				life: 0.6 + this.random() * 0.4,
				size: 1.5 + this.random() * 3,
			})
		}
	}

	private stepSleigh(seconds: number) {
		if (this.sleigh) {
			const sleigh = this.sleigh
			sleigh.time += seconds
			sleigh.x += sleigh.direction * SLEIGH_SPEED * seconds
			if (sleigh.x < -SLEIGH_WIDTH || sleigh.x > this.width + SLEIGH_WIDTH) this.sleigh = null
			return
		}
		if (!this.spawning) return
		this.nextSleigh -= seconds
		if (this.nextSleigh > 0) return
		this.nextSleigh = 110 + this.random() * 60
		const direction = this.random() < 0.5 ? 1 : -1
		this.sleigh = {
			x: direction === 1 ? -SLEIGH_WIDTH / 2 : this.width + SLEIGH_WIDTH / 2,
			y: this.height * (0.16 + this.random() * 0.22),
			direction,
			time: 0,
		}
	}
}
