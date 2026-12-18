/*
 * Adapted from Modrinth App: packages/ui/src/composables/skin-rendering/use-skin-preview-controls.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: arrow keys rotate the model, click threshold of 3 px.
 */
import { type ComputedRef, type Ref, ref } from 'vue'

type MaybeReadonlyRef<T> = Ref<T> | ComputedRef<T>

export function useSkinPreviewControls({
	initialRotation,
	onClickWithoutDrag,
}: {
	initialRotation: MaybeReadonlyRef<number | undefined>
	onClickWithoutDrag: () => void
}) {
	const modelRotation = ref((initialRotation.value ?? 15.75) + Math.PI)
	const isDragging = ref(false)
	const previousX = ref(0)
	const hasDragged = ref(false)
	let startX = 0

	function onPointerDown(event: PointerEvent) {
		;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
		isDragging.value = true
		startX = previousX.value = event.clientX
		hasDragged.value = false
	}

	function onPointerMove(event: PointerEvent) {
		if (!isDragging.value) return
		const deltaX = event.clientX - previousX.value
		if (!hasDragged.value && Math.abs(event.clientX - startX) < 3) return
		modelRotation.value += deltaX * 0.01
		previousX.value = event.clientX
		hasDragged.value = true
	}

	function onPointerUp(event: PointerEvent) {
		isDragging.value = false

		const target = event.currentTarget as HTMLElement
		if (target.hasPointerCapture(event.pointerId)) {
			target.releasePointerCapture(event.pointerId)
		}
	}

	function onCanvasClick() {
		if (!hasDragged.value) {
			onClickWithoutDrag()
		}

		hasDragged.value = false
	}

	function onKeyDown(event: KeyboardEvent) {
		const step = { ArrowLeft: -0.2, ArrowRight: 0.2 }[event.key]
		if (!step) return
		event.preventDefault()
		modelRotation.value += step
	}

	return {
		modelRotation,
		onCanvasClick,
		onKeyDown,
		onPointerDown,
		onPointerMove,
		onPointerUp,
	}
}
