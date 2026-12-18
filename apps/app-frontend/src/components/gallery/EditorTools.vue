<script setup lang="ts">
import { Brush, Droplets, Eraser } from 'lucide-vue-next'
import { computed, onUnmounted, ref, watch } from 'vue'
import type { ShapeKind } from '../../gallery/geometry'
import { limits, shapeKinds, type Tool, type ToolSettings } from '../../gallery/tools'
import { vTooltip } from '../../tooltip'
import SettingsSwitch from '../settings/SettingsSwitch.vue'
import ColorPicker from './ColorPicker.vue'
import ShapeIcon from './ShapeIcon.vue'

const props = defineProps<{
	settings: ToolSettings
	/** Draws the blur sample of the open screenshot. */
	sample: (target: HTMLCanvasElement, strength: number) => void
}>()
const emit = defineEmits<{ size: [] }>()
const tool = defineModel<Tool>('tool', { required: true })
const panel = defineModel<'tool' | 'color' | null>('panel', { required: true })
// The stored settings are one shared reactive object; the panel edits it in place.
const settings = computed(() => props.settings)

const tools: { id: Tool; name: string; key: string }[] = [
	{ id: 'brush', name: 'Кисть', key: 'B' },
	{ id: 'eraser', name: 'Ластик', key: 'E' },
	{ id: 'blur', name: 'Размытие', key: 'R' },
	{ id: 'shape', name: 'Фигуры', key: 'S' },
]
const shapeNames: Record<ShapeKind, string> = {
	arrow: 'Стрелка',
	line: 'Линия',
	rectangle: 'Прямоугольник',
	square: 'Квадрат',
	ellipse: 'Эллипс',
	circle: 'Круг',
	triangle: 'Треугольник',
}
const shiftHints: Record<ShapeKind, string> = {
	arrow: 'Shift — шаг 45°',
	line: 'Shift — шаг 45°',
	rectangle: 'Shift — квадрат',
	square: 'Стороны всегда равны',
	ellipse: 'Shift — круг',
	circle: 'Всегда ровный круг',
	triangle: 'Shift — равносторонний',
}
const icons = { brush: Brush, eraser: Eraser, blur: Droplets }
const index = computed(() => tools.findIndex((item) => item.id === tool.value))
const current = computed(() => tools[index.value])
const colored = computed(() => tool.value === 'brush' || tool.value === 'shape')
const hollow = computed(() => settings.value.shape === 'line' || settings.value.shape === 'arrow')
function choose(id: Tool) {
	panel.value = tool.value === id && panel.value === 'tool' ? null : 'tool'
	tool.value = id
}
watch(tool, () => {
	if (!colored.value && panel.value === 'color') panel.value = 'tool'
})

const preview = ref<HTMLCanvasElement | null>(null)
let frame = 0
function drawSample() {
	cancelAnimationFrame(frame)
	frame = requestAnimationFrame(() => {
		if (preview.value) props.sample(preview.value, settings.value.strength)
	})
}
watch([() => settings.value.strength, preview], drawSample, { flush: 'post' })
onUnmounted(() => cancelAnimationFrame(frame))
</script>

<template>
	<aside class="editor-tools">
		<div class="editor-rail" role="toolbar" aria-label="Инструменты" aria-orientation="vertical">
			<i class="editor-rail-mark" :style="{ '--index': index }" />
			<button
				v-for="item in tools"
				:key="item.id"
				v-tooltip="{ text: item.name, detail: `Клавиша ${item.key}`, side: 'right' }"
				type="button"
				:class="{ active: tool === item.id }"
				:aria-label="item.name"
				:aria-pressed="tool === item.id"
				:aria-expanded="tool === item.id && panel === 'tool'"
				@click="choose(item.id)"
			>
				<Transition name="tool-icon" mode="out-in">
					<ShapeIcon v-if="item.id === 'shape'" :key="settings.shape" :kind="settings.shape" />
					<component
						:is="icons[item.id]"
						v-else
						:size="18"
						:stroke-width="1.8"
						aria-hidden="true"
					/>
				</Transition>
			</button>
			<hr />
			<button
				v-tooltip="{ text: 'Цвет', detail: settings.color.toUpperCase(), side: 'right' }"
				type="button"
				class="editor-color"
				:class="{ open: panel === 'color' }"
				aria-label="Выбрать цвет"
				:aria-expanded="panel === 'color'"
				:disabled="!colored"
				@click="panel = panel === 'color' ? null : 'color'"
			>
				<i :style="{ background: settings.color }" />
			</button>
		</div>
		<Transition name="tool-panel" mode="out-in">
			<section
				v-if="panel"
				:key="panel === 'color' ? 'color' : tool"
				class="floating-panel editor-panel"
				:aria-label="panel === 'color' ? 'Цвет' : `Настройки: ${current.name}`"
			>
				<ColorPicker v-if="panel === 'color'" v-model="settings.color" :recent="settings.recent" />
				<template v-else>
					<h3>{{ current.name }}</h3>
					<div v-if="tool === 'shape'" class="editor-shapes" role="group" aria-label="Фигура">
						<button
							v-for="kind in shapeKinds"
							:key="kind"
							v-tooltip="{ text: shapeNames[kind], detail: shiftHints[kind] }"
							type="button"
							:class="{ active: settings.shape === kind }"
							:aria-label="shapeNames[kind]"
							:aria-pressed="settings.shape === kind"
							@click="settings.shape = kind"
						>
							<ShapeIcon :kind="kind" />
						</button>
					</div>
					<canvas
						v-if="tool === 'blur'"
						ref="preview"
						class="editor-sample"
						width="432"
						height="150"
						role="img"
						aria-label="Пример: слева без размытия, справа с размытием"
					/>
					<label class="editor-range">
						<span>{{ tool === 'shape' ? 'Толщина' : 'Размер' }}</span>
						<output>{{ settings.sizes[tool] }}</output>
						<input
							v-model.number="settings.sizes[tool]"
							type="range"
							:min="limits[tool].min"
							:max="limits[tool].max"
							@input="emit('size')"
						/>
					</label>
					<label v-if="tool === 'blur'" class="editor-range">
						<span>Интенсивность</span>
						<output>{{ settings.strength }}%</output>
						<input v-model.number="settings.strength" type="range" min="1" max="100" />
					</label>
					<label v-if="tool === 'brush' || tool === 'shape'" class="editor-range">
						<span>Непрозрачность</span>
						<output>{{ settings.opacity[tool] }}%</output>
						<input
							v-model.number="settings.opacity[tool]"
							type="range"
							min="5"
							max="100"
							@input="emit('size')"
						/>
					</label>
					<div v-if="tool === 'shape'" class="editor-fill" :class="{ off: hollow }">
						<span>Заливка</span>
						<SettingsSwitch v-model="settings.fill" label="Заливка" :disabled="hollow" />
					</div>
					<button v-if="colored" type="button" class="editor-swatch" @click="panel = 'color'">
						<i :style="{ background: settings.color }" />
						<span>Цвет</span>
						<b>{{ settings.color.toUpperCase() }}</b>
					</button>
					<p v-if="tool === 'eraser'">Стирает рисунки и фигуры. Сам снимок не меняется.</p>
				</template>
			</section>
		</Transition>
	</aside>
</template>

<style scoped>
.editor-tools {
	position: relative;
	z-index: 5;
	width: 64px;
	height: 100%;
	background: var(--figma-control);
}
.editor-rail {
	position: relative;
	display: flex;
	flex-direction: column;
	align-items: center;
	gap: 6px;
	width: 64px;
	padding: 14px 0;
}
.editor-rail > button,
.editor-shapes button {
	position: relative;
	display: grid;
	place-items: center;
	width: 40px;
	height: 40px;
	padding: 0;
	border: 0;
	border-radius: calc(12px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-muted);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base),
		transform var(--motion-base) var(--ease-out-expo);
}
.editor-rail > button:hover:not(:disabled, .active),
.editor-shapes button:hover:not(.active) {
	background: var(--tone-raised);
	color: var(--figma-text);
}
.editor-rail > button:active:not(:disabled),
.editor-shapes button:active {
	transform: scale(0.9);
}
.editor-rail > button.active {
	color: #fff;
}
.editor-rail-mark {
	position: absolute;
	top: 14px;
	left: 12px;
	width: 40px;
	height: 40px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-accent);
	transform: translateY(calc(var(--index) * 46px));
	transition: transform calc(320ms * var(--ui-motion, 1)) var(--ease-out-expo);
}
.editor-rail hr {
	width: 24px;
	height: 1px;
	margin: 4px 0;
	border: 0;
	background: var(--figma-border);
}
.editor-color i {
	width: 22px;
	height: 22px;
	border-radius: 50%;
	box-shadow:
		inset 0 0 0 1px #ffffff2b,
		0 0 0 2px var(--figma-control),
		0 0 0 3.5px var(--tone-hover);
	transition:
		transform var(--motion-base) var(--ease-spring),
		opacity var(--motion-base);
}
.editor-color:is(:hover, .open):not(:disabled) i {
	transform: scale(1.12);
}
.editor-color:disabled {
	cursor: not-allowed;
}
.editor-color:disabled i {
	opacity: 0.3;
}
.editor-panel {
	position: absolute;
	top: 14px;
	left: 72px;
	display: grid;
	gap: 14px;
	width: max-content;
	max-height: calc(100% - 28px);
	padding: 16px;
	overflow: hidden auto;
	transform-origin: left 20px;
}
.editor-panel > :not(.color-picker) {
	width: 216px;
}
.editor-panel h3 {
	margin: 0;
	color: var(--figma-text);
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
}
.editor-panel p {
	margin: 0;
	color: var(--figma-muted);
	font-size: calc(11.5px * var(--ui-text, 1));
	line-height: 1.45;
}
.editor-range {
	display: grid;
	grid-template-columns: 1fr auto;
	gap: 4px 8px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.editor-range output {
	color: var(--figma-text);
	font-variant-numeric: tabular-nums;
}
.editor-range input {
	grid-column: 1 / -1;
	width: 100%;
	height: 20px;
	margin: 0;
	background: none;
	appearance: none;
	cursor: pointer;
}
.editor-range input::-webkit-slider-runnable-track {
	height: 5px;
	border-radius: calc(5px * var(--ui-round, 1));
	background: var(--figma-border);
}
.editor-range input::-webkit-slider-thumb {
	width: 6px;
	height: 18px;
	margin-top: -6.5px;
	border-radius: calc(4px * var(--ui-round, 1));
	background: var(--figma-accent);
	appearance: none;
	transition: transform var(--motion-base) var(--ease-spring);
}
.editor-range input:active::-webkit-slider-thumb {
	transform: scale(1.2);
}
.editor-shapes {
	display: grid;
	grid-template-columns: repeat(4, 1fr);
	gap: 6px;
}
.editor-shapes button {
	width: 100%;
	background: var(--tone-raised);
}
.editor-shapes button:hover:not(.active) {
	background: var(--figma-border);
}
.editor-shapes button.active {
	background: color-mix(in srgb, var(--figma-accent) 26%, var(--figma-control));
	color: var(--figma-text);
}
.editor-sample {
	height: 75px;
	border-radius: calc(9px * var(--ui-round, 1));
}
.editor-fill,
.editor-swatch {
	display: flex;
	align-items: center;
	gap: 10px;
	font-size: calc(12px * var(--ui-text, 1));
}
.editor-fill {
	justify-content: space-between;
	color: var(--figma-muted);
	transition: opacity var(--motion-base);
}
.editor-fill.off {
	opacity: 0.45;
}
.editor-swatch {
	height: 34px;
	padding: 0 12px 0 8px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-text-soft);
	font-family: inherit;
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.editor-swatch:hover {
	background: var(--figma-border);
}
.editor-swatch i {
	width: 18px;
	height: 18px;
	border-radius: 50%;
	box-shadow: inset 0 0 0 1px #ffffff2b;
}
.editor-swatch b {
	margin-left: auto;
	color: var(--figma-muted);
	font-weight: 400;
}
.tool-panel-enter-active {
	transition:
		opacity var(--motion-base) ease-out,
		transform var(--motion-slow) var(--ease-out-expo);
}
.tool-panel-leave-active {
	pointer-events: none;
	transition:
		opacity calc(90ms * var(--ui-motion, 1)) ease-in,
		transform calc(90ms * var(--ui-motion, 1)) ease-in;
}
.tool-panel-enter-from,
.tool-panel-leave-to {
	opacity: 0;
	transform: translateX(-10px) scale(0.96);
}
.tool-icon-enter-active,
.tool-icon-leave-active {
	transition:
		opacity calc(90ms * var(--ui-motion, 1)),
		transform var(--motion-fast) var(--ease-out-expo);
}
.tool-icon-enter-from,
.tool-icon-leave-to {
	opacity: 0;
	transform: scale(0.6);
}
</style>
