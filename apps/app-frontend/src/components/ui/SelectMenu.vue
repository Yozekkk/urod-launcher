<!--
	Listbox with the dropdown motion of Modrinth's `floating-expand` transition
	(packages/ui/src/styles/tailwind-utilities.css, GPL-3.0-only, Copyright Rinth, Inc. and contributors).
	Component logic written for UrodLauncher.
-->
<script setup lang="ts" generic="Value extends string">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'
import { placeUnder } from '../../floating'

const props = defineProps<{
	label: string
	options: readonly { value: Value; label: string }[]
	/** Value that does not count as an active filter. */
	neutral?: Value
	disabled?: boolean
}>()
const model = defineModel<Value>({ required: true })
const id = `select-${Math.random().toString(36).slice(2, 9)}`
const open = ref(false)
const cursor = ref(0)
const trigger = ref<HTMLButtonElement | null>(null)
const panel = ref<HTMLElement | null>(null)
const style = ref<Record<string, string>>({})
const selected = computed(() => props.options.find((option) => option.value === model.value))
async function show() {
	if (props.disabled || open.value) return
	cursor.value = Math.max(
		0,
		props.options.findIndex((option) => option.value === model.value),
	)
	style.value = { visibility: 'hidden' }
	open.value = true
	await nextTick()
	const element = panel.value
	const anchor = trigger.value?.getBoundingClientRect()
	if (!element || !anchor) return
	const place = placeUnder(
		anchor,
		{ width: Math.max(element.offsetWidth, anchor.width), height: element.offsetHeight },
		{ width: window.innerWidth, height: window.innerHeight },
	)
	style.value = {
		left: `${place.left}px`,
		top: `${place.top}px`,
		minWidth: `${anchor.width}px`,
		transformOrigin: place.origin,
	}
	reveal()
}
function reveal() {
	void nextTick(() =>
		panel.value?.querySelector('[data-cursor="true"]')?.scrollIntoView({ block: 'nearest' }),
	)
}
function hide() {
	open.value = false
}
function choose(index: number) {
	const option = props.options[index]
	if (option) model.value = option.value
	hide()
	trigger.value?.focus({ preventScroll: true })
}
function keydown(event: KeyboardEvent) {
	const last = props.options.length - 1
	if (!open.value) {
		if (['ArrowDown', 'ArrowUp'].includes(event.key)) {
			event.preventDefault()
			void show()
		}
		return
	}
	const moves: Record<string, number> = {
		ArrowDown: Math.min(last, cursor.value + 1),
		ArrowUp: Math.max(0, cursor.value - 1),
		Home: 0,
		End: last,
	}
	if (event.key in moves) {
		event.preventDefault()
		cursor.value = moves[event.key]
		reveal()
	} else if (event.key === 'Enter' || event.key === ' ') {
		event.preventDefault()
		choose(cursor.value)
	} else if (event.key === 'Escape') {
		event.preventDefault()
		event.stopPropagation()
		hide()
	} else if (event.key === 'Tab') hide()
	else if (event.key.length === 1) {
		const key = event.key.toLocaleLowerCase()
		const start = cursor.value + 1
		const order = [...props.options.keys()].map((index) => (index + start) % props.options.length)
		const match = order.find((index) =>
			props.options[index].label.toLocaleLowerCase().startsWith(key),
		)
		if (match !== undefined) {
			cursor.value = match
			reveal()
		}
	}
}
function outside(event: Event) {
	const target = event.target as Node
	if (open.value && !panel.value?.contains(target) && !trigger.value?.contains(target)) hide()
}
onMounted(() => {
	document.addEventListener('pointerdown', outside, true)
	document.addEventListener('wheel', outside, { capture: true, passive: true })
	window.addEventListener('resize', hide)
})
onUnmounted(() => {
	document.removeEventListener('pointerdown', outside, true)
	document.removeEventListener('wheel', outside, true)
	window.removeEventListener('resize', hide)
})
</script>

<template>
	<button
		ref="trigger"
		type="button"
		class="select-trigger"
		role="combobox"
		:class="{ open, active: neutral !== undefined && model !== neutral }"
		:aria-label="`${label}: ${selected?.label || ''}`"
		aria-haspopup="listbox"
		:aria-expanded="open"
		:aria-controls="`${id}-list`"
		:aria-activedescendant="open ? `${id}-${cursor}` : undefined"
		:disabled="disabled"
		@click="open ? hide() : show()"
		@keydown="keydown"
	>
		<span>{{ selected?.label || label }}</span>
		<i aria-hidden="true" />
	</button>
	<Teleport to=".launcher">
		<Transition name="floating">
			<ul
				v-if="open"
				:id="`${id}-list`"
				ref="panel"
				class="floating-panel select-list"
				role="listbox"
				:aria-label="label"
				:style="style"
			>
				<li
					v-for="(option, index) in options"
					:id="`${id}-${index}`"
					:key="option.value"
					role="option"
					:aria-selected="option.value === model"
					:data-cursor="index === cursor"
					@pointerenter="cursor = index"
					@click="choose(index)"
				>
					{{ option.label }}
				</li>
			</ul>
		</Transition>
	</Teleport>
</template>
