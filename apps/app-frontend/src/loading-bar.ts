import { onScopeDispose, ref, watch, type Ref } from 'vue'

/** Pages register their first load here; the shell shows one shared `PageLoadingBar`. */
const active = ref(0)
export const pageLoading = active
export function usePageLoading(loading: Ref<boolean>) {
	let held = false
	const set = (value: boolean) => {
		if (value === held) return
		held = value
		active.value += value ? 1 : -1
	}
	watch(loading, set, { immediate: true })
	onScopeDispose(() => set(false))
}
