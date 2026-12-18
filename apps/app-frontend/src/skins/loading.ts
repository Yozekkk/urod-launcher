/*
 * Adapted from Modrinth App: packages/ui/src/composables/skin-rendering/use-skin-preview-loading.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: failed state ends the loading indicator.
 */
import { computed, type ComputedRef, onUnmounted, type Ref, ref, watch } from 'vue'

const LOADING_INDICATOR_DELAY_MS = 200
const LOADING_INDICATOR_MIN_MS = 250

type MaybeReadonlyRef<T> = Ref<T> | ComputedRef<T>

export function useSkinPreviewLoading(
	isReady: MaybeReadonlyRef<boolean>,
	hasFailed: MaybeReadonlyRef<boolean>,
) {
	const showLoading = ref(false)
	const isPreviewVisible = computed(() => isReady.value && !showLoading.value)
	let loadingIndicatorDelayTimer: number | null = null
	let loadingIndicatorMinTimer: number | null = null
	let loadingIndicatorShownAt = 0

	function clearLoadingIndicatorDelayTimer() {
		if (loadingIndicatorDelayTimer !== null) {
			clearTimeout(loadingIndicatorDelayTimer)
			loadingIndicatorDelayTimer = null
		}
	}

	function clearLoadingIndicatorMinTimer() {
		if (loadingIndicatorMinTimer !== null) {
			clearTimeout(loadingIndicatorMinTimer)
			loadingIndicatorMinTimer = null
		}
	}

	function hideLoadingIndicatorAfterMinimum() {
		const visibleFor = Date.now() - loadingIndicatorShownAt
		const remaining = LOADING_INDICATOR_MIN_MS - visibleFor

		if (remaining <= 0) {
			showLoading.value = false
			return
		}

		loadingIndicatorMinTimer = window.setTimeout(() => {
			showLoading.value = false
			loadingIndicatorMinTimer = null
		}, remaining)
	}

	watch(
		() => isReady.value || hasFailed.value,
		(ready) => {
			clearLoadingIndicatorDelayTimer()

			if (ready) {
				if (showLoading.value) {
					clearLoadingIndicatorMinTimer()
					hideLoadingIndicatorAfterMinimum()
				}

				return
			}

			clearLoadingIndicatorMinTimer()

			if (showLoading.value || typeof window === 'undefined') {
				return
			}

			loadingIndicatorDelayTimer = window.setTimeout(() => {
				loadingIndicatorDelayTimer = null

				if (isReady.value || hasFailed.value) {
					return
				}

				showLoading.value = true
				loadingIndicatorShownAt = Date.now()
			}, LOADING_INDICATOR_DELAY_MS)
		},
		{ immediate: true },
	)

	onUnmounted(() => {
		clearLoadingIndicatorDelayTimer()
		clearLoadingIndicatorMinTimer()
	})

	return {
		isPreviewVisible,
		showLoading,
	}
}
