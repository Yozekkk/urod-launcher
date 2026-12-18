<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { basicColors, hexToHsv, hsvToHex, parseHex } from '../../gallery/color'

defineProps<{ recent: readonly string[] }>()
const model = defineModel<string>({ required: true })
// Hue and saturation survive black and white, where the hex value no longer contains them.
const hsv = ref(hexToHsv(model.value))
const text = ref(model.value.slice(1).toUpperCase())
const invalid = ref(false)
watch(model, (value) => {
	if (value !== hsvToHex(hsv.value)) {
		const next = hexToHsv(value)
		if (!next.s) next.h = hsv.value.h
		hsv.value = next
	}
	if (parseHex(text.value) !== value) text.value = value.slice(1).toUpperCase()
	invalid.value = false
})
const pure = computed(() => hsvToHex({ h: hsv.value.h, s: 1, v: 1 }))
function change(next: Partial<typeof hsv.value>) {
	hsv.value = { ...hsv.value, ...next }
	model.value = hsvToHex(hsv.value)
}
const unit = (value: number) => Math.min(1, Math.max(0, value))
function drag(event: PointerEvent, pick: (x: number, y: number) => void) {
	const element = event.currentTarget as HTMLElement
	if (event.type === 'pointerdown') {
		if (event.button) return
		element.setPointerCapture(event.pointerId)
	} else if (!element.hasPointerCapture(event.pointerId)) return
	const box = element.getBoundingClientRect()
	pick((event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height)
}
const pickHue = (event: PointerEvent) =>
	drag(event, (x, y) =>
		change({ h: ((Math.atan2(y - 0.5, x - 0.5) * 180) / Math.PI + 90 + 360) % 360 }),
	)
const pickShade = (event: PointerEvent) =>
	drag(event, (x, y) => change({ s: unit(x), v: 1 - unit(y) }))
function hueKey(event: KeyboardEvent) {
	const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[event.key]
	if (!step) return
	event.preventDefault()
	change({ h: (hsv.value.h + step * (event.shiftKey ? 15 : 3) + 360) % 360 })
}
function shadeKey(event: KeyboardEvent) {
	const step = event.shiftKey ? 0.1 : 0.02
	const move = {
		ArrowRight: [step, 0],
		ArrowLeft: [-step, 0],
		ArrowUp: [0, step],
		ArrowDown: [0, -step],
	}[event.key]
	if (!move) return
	event.preventDefault()
	change({ s: unit(hsv.value.s + move[0]), v: unit(hsv.value.v + move[1]) })
}
function type() {
	const color = parseHex(text.value)
	// Three digits are complete only after Enter: they may be the beginning of six.
	if (color && text.value.replace('#', '').trim().length === 6) model.value = color
	invalid.value = false
}
function submit() {
	const color = parseHex(text.value)
	invalid.value = !color
	if (!color) return
	model.value = color
	text.value = color.slice(1).toUpperCase()
}
</script>

<template>
	<div class="color-picker">
		<div class="color-wheel">
			<div
				class="color-hue"
				role="slider"
				tabindex="0"
				aria-label="Оттенок"
				aria-valuemin="0"
				aria-valuemax="359"
				:aria-valuenow="Math.round(hsv.h) % 360"
				@pointerdown="pickHue"
				@pointermove="pickHue"
				@keydown="hueKey"
			/>
			<i class="color-hue-mark" :style="{ rotate: `${hsv.h}deg` }"
				><b :style="{ background: pure }"
			/></i>
			<div
				class="color-shade"
				role="slider"
				tabindex="0"
				aria-label="Насыщенность и яркость"
				:aria-valuenow="Math.round(hsv.s * 100)"
				:aria-valuetext="`Насыщенность ${Math.round(hsv.s * 100)} %, яркость ${Math.round(hsv.v * 100)} %`"
				:style="{ backgroundColor: pure }"
				@pointerdown="pickShade"
				@pointermove="pickShade"
				@keydown="shadeKey"
			>
				<i :style="{ left: `${hsv.s * 100}%`, top: `${100 - hsv.v * 100}%`, background: model }" />
			</div>
		</div>
		<label class="color-hex" :class="{ invalid }">
			<i :style="{ background: model }" />
			<span>#</span>
			<input
				v-model="text"
				aria-label="HEX-код цвета"
				maxlength="7"
				spellcheck="false"
				autocomplete="off"
				:aria-invalid="invalid"
				@input="type"
				@blur="submit"
				@keydown.enter.prevent="submit"
			/>
		</label>
		<div class="color-swatches" role="group" aria-label="Основные цвета">
			<button
				v-for="color in basicColors"
				:key="color"
				type="button"
				:class="{ active: color === model }"
				:style="{ background: color }"
				:aria-label="color"
				:aria-pressed="color === model"
				@click="model = color"
			/>
		</div>
		<template v-if="recent.length">
			<p>Недавние</p>
			<TransitionGroup
				name="recent-color"
				tag="div"
				class="color-swatches"
				role="group"
				aria-label="Недавние цвета"
			>
				<button
					v-for="color in recent"
					:key="color"
					type="button"
					:class="{ active: color === model }"
					:style="{ background: color }"
					:aria-label="color"
					:aria-pressed="color === model"
					@click="model = color"
				/>
			</TransitionGroup>
		</template>
	</div>
</template>

<style scoped>
.color-picker {
	display: grid;
	gap: 12px;
	width: 196px;
}
.color-wheel {
	position: relative;
	width: 172px;
	height: 172px;
	margin: 0 auto;
	touch-action: none;
}
.color-hue {
	position: absolute;
	inset: 0;
	border-radius: 50%;
	background: conic-gradient(#f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00);
	mask: radial-gradient(closest-side, transparent calc(100% - 17px), #000 calc(100% - 16px));
	cursor: pointer;
}
.color-wheel:has(.color-hue:focus-visible) {
	border-radius: 50%;
	outline: 2px solid var(--figma-text-soft);
	outline-offset: 3px;
}
.color-hue-mark {
	position: absolute;
	inset: 0;
	pointer-events: none;
}
.color-hue-mark b {
	position: absolute;
	top: -2px;
	left: calc(50% - 10px);
	width: 20px;
	height: 20px;
	border: 3px solid #fff;
	border-radius: 50%;
	box-shadow: 0 1px 5px #0009;
}
.color-shade {
	position: absolute;
	inset: 36px;
	border-radius: calc(8px * var(--ui-round, 1));
	background-image:
		linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent);
	cursor: crosshair;
}
.color-shade i {
	position: absolute;
	width: 14px;
	height: 14px;
	margin: -7px;
	border: 2px solid #fff;
	border-radius: 50%;
	box-shadow: 0 1px 4px #0009;
	pointer-events: none;
	transition: scale var(--motion-fast) var(--ease-out-expo);
}
.color-shade:active i {
	scale: 1.3;
}
.color-hex {
	display: flex;
	align-items: center;
	height: 34px;
	padding-right: 10px;
	border: 1px solid transparent;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-muted);
	overflow: hidden;
	transition: border-color var(--motion-base);
}
.color-hex:focus-within {
	border-color: var(--tone-hover);
}
.color-hex.invalid {
	border-color: var(--tone-danger);
}
.color-hex i {
	align-self: stretch;
	width: 44px;
	margin-right: 12px;
}
.color-hex input {
	flex: 1;
	min-width: 0;
	padding: 0 0 0 3px;
	border: 0;
	background: none;
	color: var(--figma-text);
	font: inherit;
	font-size: calc(13px * var(--ui-text, 1));
	letter-spacing: 0.06em;
	text-transform: uppercase;
	outline: none;
	box-shadow: none;
}
.color-swatches {
	display: grid;
	grid-template-columns: repeat(6, 1fr);
	gap: 8px;
}
.color-swatches button {
	width: 26px;
	height: 26px;
	padding: 0;
	border: 0;
	border-radius: 50%;
	box-shadow: inset 0 0 0 1px #ffffff2b;
	cursor: pointer;
	transition:
		transform var(--motion-base) var(--ease-spring),
		box-shadow var(--motion-base);
}
.color-swatches button:hover {
	transform: scale(1.14);
}
.color-swatches button:active {
	transform: scale(0.92);
}
.color-swatches button.active {
	box-shadow:
		inset 0 0 0 1px #ffffff2b,
		0 0 0 2px var(--tone-sunken),
		0 0 0 4px var(--figma-text-soft);
}
.color-picker p {
	margin: 0 0 -4px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.recent-color-move,
.recent-color-enter-active {
	transition:
		transform var(--motion-slow) var(--ease-out-expo),
		opacity var(--motion-base);
}
.recent-color-enter-from {
	opacity: 0;
	transform: scale(0.4);
}
</style>
