import { shallowRef, type Directive } from 'vue'

/**
 * `v-tooltip="'text'"` or `v-tooltip="{ text, detail, side }"`. One shared bubble is rendered by
 * `TooltipHost.vue`; its timing follows Modrinth's floating-vue theme (50 ms delay, 100 ms scale-in).
 */
export type Tip = { text: string; detail?: string; side?: 'right' | 'left' | 'bottom' }
export const tooltip = shallowRef<(Tip & { target: HTMLElement }) | null>(null)
const values = new WeakMap<HTMLElement, Tip>()
const normalize = (value: string | Tip): Tip =>
	typeof value === 'string' ? { text: value } : value
function show(event: Event) {
	const target = event.currentTarget as HTMLElement
	if (event.type === 'focus' && !target.matches(':focus-visible')) return
	const value = values.get(target)
	if (value?.text) tooltip.value = { ...value, target }
}
function hide(event: Event) {
	if (tooltip.value?.target === event.currentTarget) tooltip.value = null
}
const shown = ['pointerenter', 'focus']
const hidden = ['pointerleave', 'blur', 'pointerdown', 'contextmenu']
export const vTooltip: Directive<HTMLElement, string | Tip> = {
	mounted(element, binding) {
		values.set(element, normalize(binding.value))
		for (const name of shown) element.addEventListener(name, show)
		for (const name of hidden) element.addEventListener(name, hide)
	},
	updated(element, binding) {
		const value = normalize(binding.value)
		values.set(element, value)
		const current = tooltip.value
		if (current?.target === element && current.text !== value.text)
			tooltip.value = { ...value, target: element }
	},
	beforeUnmount(element) {
		if (tooltip.value?.target === element) tooltip.value = null
		for (const name of shown) element.removeEventListener(name, show)
		for (const name of hidden) element.removeEventListener(name, hide)
	},
}
