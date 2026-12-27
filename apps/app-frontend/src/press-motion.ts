import { onScopeDispose, watch } from 'vue'

const PRESSABLE =
	'button:not(:disabled), a[href], summary, .loader-chips label, [role="option"], [role="menuitem"]'
/** Links and buttons that cover a card answer with the whole card. */
const COVERED: [control: string, surface: string][] = [
	['.instance-card-link', '.instance-card'],
	['.accounts-open', 'li'],
]
const SPRING = 'cubic-bezier(0.2, 1.5, 0.4, 1)'

function surfaceOf(event: Event) {
	const control =
		event.target instanceof Element ? event.target.closest<HTMLElement>(PRESSABLE) : null
	if (!control || control.closest('.window-controls')) return null
	const cover = COVERED.find(([selector]) => control.matches(selector))
	return (cover && control.closest<HTMLElement>(cover[1])) || control
}
/** Small controls grow by up to 9 %, wide ones by about the same few pixels. */
export const pressGrowth = (width: number) => Math.min(0.09, 8 / Math.max(width, 1))

/**
 * High performance mode: a pressed element grows and springs back. Uses the separate
 * `scale` property, so it does not touch the transforms and transitions of the styles.
 */
export function usePressMotion(enabled: () => boolean | undefined) {
	let held: { element: HTMLElement; motion: Animation; growth: number } | null = null

	function press(event: PointerEvent) {
		if (event.button !== 0) return
		const element = surfaceOf(event)
		if (!element) return
		held?.motion.cancel()
		const growth = pressGrowth(element.offsetWidth)
		held = {
			element,
			growth,
			motion: element.animate(
				{ scale: ['1', String(1 + growth)] },
				{ duration: 140, easing: 'ease-out', fill: 'forwards' },
			),
		}
	}
	function release() {
		if (!held) return
		const { element, motion, growth } = held
		held = null
		const from = getComputedStyle(element).scale
		motion.cancel()
		element.animate(
			[
				{ scale: from === 'none' ? '1' : from, easing: 'ease-out' },
				{ scale: String(1 + growth * 1.5), offset: 0.3, easing: SPRING },
				{ scale: '1' },
			],
			{ duration: 420 },
		)
	}
	function stop() {
		held?.motion.cancel()
		held = null
		document.removeEventListener('pointerdown', press, true)
		document.removeEventListener('pointerup', release, true)
		document.removeEventListener('pointercancel', release, true)
		window.removeEventListener('blur', release)
	}
	watch(
		enabled,
		(on) => {
			stop()
			if (!on) return
			document.addEventListener('pointerdown', press, true)
			document.addEventListener('pointerup', release, true)
			document.addEventListener('pointercancel', release, true)
			window.addEventListener('blur', release)
		},
		{ immediate: true },
	)
	onScopeDispose(stop)
}
