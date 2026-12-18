import { onScopeDispose, ref } from 'vue'

/** Follows the `prefers-reduced-motion` system setting while the component is alive. */
export function useSystemReducedMotion() {
	const query = window.matchMedia('(prefers-reduced-motion: reduce)')
	const reduced = ref(query.matches)
	const update = () => (reduced.value = query.matches)
	query.addEventListener('change', update)
	onScopeDispose(() => query.removeEventListener('change', update))
	return reduced
}
