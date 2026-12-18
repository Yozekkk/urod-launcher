<!--
	Adapted from Modrinth App:
	packages/ui/src/components/base/buttons/ContextMenu.vue and button-menu/ButtonMenuPanel.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: no teleport library, native focus handling, own styles.
-->
<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue'
import MenuIcon from './MenuIcon.vue'
import { placeAtPointer, placeUnder } from '../../floating'
import type { MenuItem } from '../../instance-menu'

const emit = defineEmits<{ select: [id: string]; close: [] }>()
const panel = ref<HTMLElement | null>(null)
const open = ref(false)
const title = ref('')
const items = ref<MenuItem[]>([])
const style = ref<Record<string, string>>({})
let returnFocus: HTMLElement | null = null
let session = 0

async function show(event: MouseEvent, nextItems: MenuItem[], label: string, anchor?: HTMLElement) {
	event.preventDefault()
	event.stopPropagation()
	const current = ++session
	items.value = nextItems
	title.value = label
	returnFocus = anchor || (event.currentTarget as HTMLElement | null)
	const rect = returnFocus?.getBoundingClientRect()
	// A keyboard context-menu request has no pointer position.
	const keyboard = event.type === 'contextmenu' && !event.clientX && !event.clientY
	// Restart the entrance animation when the menu moves to another instance.
	open.value = false
	await nextTick()
	if (current !== session) return
	style.value = { visibility: 'hidden' }
	open.value = true
	await nextTick()
	const element = panel.value
	if (!element || current !== session) return
	const size = { width: element.offsetWidth, height: element.offsetHeight }
	const view = { width: window.innerWidth, height: window.innerHeight }
	const place =
		(anchor || keyboard) && rect
			? placeUnder(rect, size, view, 'end')
			: placeAtPointer(event.clientX, event.clientY, size, view)
	style.value = {
		left: `${place.left}px`,
		top: `${place.top}px`,
		transformOrigin: place.origin,
	}
	element.focus({ preventScroll: true })
}
function close(restore = false) {
	if (!open.value) return
	session++
	open.value = false
	if (restore) returnFocus?.focus({ preventScroll: true })
	emit('close')
}
function choose(item: MenuItem) {
	if (item.type === 'divider' || item.disabled) return
	close(true)
	emit('select', item.id)
}
function move(step: 1 | -1 | 'first' | 'last') {
	const buttons = [
		...(panel.value?.querySelectorAll<HTMLButtonElement>('button:not(:disabled)') || []),
	]
	if (!buttons.length) return
	const index = buttons.indexOf(document.activeElement as HTMLButtonElement)
	const next =
		step === 'first'
			? 0
			: step === 'last'
				? buttons.length - 1
				: index < 0
					? step > 0
						? 0
						: buttons.length - 1
					: (index + step + buttons.length) % buttons.length
	buttons[next].focus()
}
function keydown(event: KeyboardEvent) {
	const actions: Record<string, () => void> = {
		ArrowDown: () => move(1),
		ArrowUp: () => move(-1),
		Home: () => move('first'),
		End: () => move('last'),
		Escape: () => close(true),
		Tab: () => close(true),
	}
	const action = actions[event.key]
	if (!action) return
	event.preventDefault()
	event.stopPropagation()
	action()
}
function outside(event: Event) {
	if (open.value && !panel.value?.contains(event.target as Node)) close()
}
const dismiss = () => close()
onMounted(() => {
	document.addEventListener('pointerdown', outside, true)
	document.addEventListener('wheel', outside, { capture: true, passive: true })
	window.addEventListener('resize', dismiss)
	window.addEventListener('blur', dismiss)
	window.addEventListener('hashchange', dismiss)
})
onUnmounted(() => {
	document.removeEventListener('pointerdown', outside, true)
	document.removeEventListener('wheel', outside, true)
	window.removeEventListener('resize', dismiss)
	window.removeEventListener('blur', dismiss)
	window.removeEventListener('hashchange', dismiss)
})
defineExpose({ show, close })
</script>

<template>
	<Transition name="floating">
		<div
			v-if="open"
			ref="panel"
			class="floating-panel context-menu"
			role="menu"
			tabindex="-1"
			:aria-label="title"
			:style="style"
			@keydown="keydown"
			@contextmenu.prevent
		>
			<p class="context-menu-title">{{ title }}</p>
			<template v-for="(item, index) in items" :key="index">
				<hr v-if="item.type === 'divider'" role="separator" />
				<button
					v-else
					role="menuitem"
					type="button"
					:class="item.tone"
					:disabled="item.disabled"
					@click="choose(item)"
					@pointermove="($event.currentTarget as HTMLElement).focus({ preventScroll: true })"
				>
					<MenuIcon :name="item.icon" />{{ item.label }}
				</button>
			</template>
		</div>
	</Transition>
</template>
