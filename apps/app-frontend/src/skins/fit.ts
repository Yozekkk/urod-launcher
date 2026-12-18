/*
 * Adapted from Modrinth App: packages/ui/src/composables/skin-rendering/use-skin-preview-fit.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: legacy manual framing, nametag, subtitle and debug
 * snapshots removed.
 */
import * as THREE from 'three'
import { computed, type ComputedRef, onMounted, onUnmounted, type Ref, ref, watch } from 'vue'

import type {
	SkinPreviewBounds,
	SkinPreviewFitLock,
	SkinPreviewFitPadding,
	SkinPreviewFraming,
	SkinPreviewTuple,
} from './types.ts'

const FRAMING_PRESETS = {
	page: {
		fov: 35,
		zoom: 0.96,
		padding: { top: 0.2, right: 0.14, bottom: 0.3, left: 0.14 },
	},
	modal: {
		fov: 35,
		zoom: 1,
		padding: { top: 0.1, right: 0.1, bottom: 0.18, left: 0.1 },
	},
} satisfies Record<
	SkinPreviewFraming,
	{ fov: number; zoom: number; padding: SkinPreviewFitPadding }
>

const HINT_FOOT_OFFSET = 14

function cloneModelTuple(tuple: SkinPreviewTuple): SkinPreviewTuple {
	return [tuple[0], tuple[1], tuple[2]]
}

function cloneBounds(bounds: SkinPreviewBounds): SkinPreviewBounds {
	return {
		min: cloneModelTuple(bounds.min),
		max: cloneModelTuple(bounds.max),
	}
}

const MODEL_ROTATION_AXIS = new THREE.Vector3(0, 1, 0)

type MaybeReadonlyRef<T> = Ref<T> | ComputedRef<T>

export function useSkinPreviewFit({
	containerElement,
	lockFit,
	framing,
	fitZoom,
	fitPadding,
	modelRotation,
	modelCenter,
	modelSize,
	visibleBounds,
	isModelLoaded,
}: {
	containerElement: MaybeReadonlyRef<HTMLElement | null>
	lockFit: MaybeReadonlyRef<boolean | undefined>
	framing: MaybeReadonlyRef<SkinPreviewFraming | undefined>
	fitZoom: MaybeReadonlyRef<number | undefined>
	fitPadding: MaybeReadonlyRef<Partial<SkinPreviewFitPadding> | undefined>
	modelRotation: MaybeReadonlyRef<number>
	modelCenter: MaybeReadonlyRef<SkinPreviewTuple>
	modelSize: MaybeReadonlyRef<SkinPreviewTuple>
	visibleBounds: MaybeReadonlyRef<SkinPreviewBounds>
	isModelLoaded: MaybeReadonlyRef<boolean>
}) {
	const containerSize = ref({ width: 1, height: 1 })
	const fitLock = ref<SkinPreviewFitLock | null>(null)
	let resizeObserver: ResizeObserver | undefined

	const currentFraming = computed<SkinPreviewFraming>(() => framing.value ?? 'page')
	const lockFitEnabled = computed(() => currentFraming.value === 'page' || (lockFit.value ?? true))
	const hasUsableFitSize = computed(
		() => containerSize.value.width > 1 && containerSize.value.height > 1,
	)
	const hasResolvedFit = computed(() =>
		lockFitEnabled.value ? fitLock.value !== null : hasUsableFitSize.value,
	)

	const fitContainerSize = computed(() =>
		lockFitEnabled.value
			? (fitLock.value?.containerSize ?? containerSize.value)
			: containerSize.value,
	)
	const fitModelCenter = computed(() =>
		lockFitEnabled.value ? (fitLock.value?.modelCenter ?? modelCenter.value) : modelCenter.value,
	)
	const fitModelSize = computed(() =>
		lockFitEnabled.value ? (fitLock.value?.modelSize ?? modelSize.value) : modelSize.value,
	)
	const fitModelRotation = computed(() =>
		lockFitEnabled.value ? (fitLock.value?.rotation ?? modelRotation.value) : modelRotation.value,
	)
	const fitVisibleBounds = computed(() =>
		lockFitEnabled.value
			? (fitLock.value?.visibleBounds ?? visibleBounds.value)
			: visibleBounds.value,
	)

	const resolvedFitPadding = computed<SkinPreviewFitPadding>(() => {
		const preset = FRAMING_PRESETS[currentFraming.value].padding

		return {
			...preset,
			...(fitPadding.value ?? {}),
		}
	})
	const fitResolvedPadding = computed(() =>
		lockFitEnabled.value
			? (fitLock.value?.padding ?? resolvedFitPadding.value)
			: resolvedFitPadding.value,
	)

	const modelOffset = computed<SkinPreviewTuple>(() => {
		const [x, y, z] = fitModelCenter.value
		return [-x, -y, -z]
	})

	const cameraConfig = computed(() => {
		const width = Math.max(fitContainerSize.value.width, 1)
		const height = Math.max(fitContainerSize.value.height, 1)
		const aspect = width / height
		const preset = FRAMING_PRESETS[currentFraming.value]
		const padding = fitResolvedPadding.value

		const usableWidth = Math.max(width * (1 - padding.left - padding.right), 1)
		const usableHeight = Math.max(height * (1 - padding.top - padding.bottom), 1)

		const [sizeX, sizeY, sizeZ] = fitModelSize.value
		const halfWidth = Math.sqrt((sizeX / 2) ** 2 + (sizeZ / 2) ** 2)
		const halfHeight = sizeY / 2

		const resolvedFov = preset.fov
		const verticalFov = THREE.MathUtils.degToRad(resolvedFov)
		const horizontalFov = 2 * Math.atan(Math.tan(verticalFov / 2) * aspect)

		const paddedHalfWidth = halfWidth * (width / usableWidth)
		const paddedHalfHeight = halfHeight * (height / usableHeight)
		const zoom = Math.max((fitZoom.value ?? 1) * preset.zoom, 0.01)

		const distance =
			Math.max(
				paddedHalfHeight / Math.tan(verticalFov / 2),
				paddedHalfWidth / Math.tan(horizontalFov / 2),
			) / zoom

		const visibleHalfHeight = distance * Math.tan(verticalFov / 2)
		const targetY = -(padding.bottom - padding.top) * visibleHalfHeight

		return {
			fov: resolvedFov,
			position: [0, targetY, -distance] as SkinPreviewTuple,
			target: [0, targetY, 0] as SkinPreviewTuple,
		}
	})

	const projectedVisibleBounds = computed(() => {
		const width = Math.max(containerSize.value.width, 1)
		const height = Math.max(containerSize.value.height, 1)
		const { fov: resolvedFov, position, target } = cameraConfig.value
		const camera = new THREE.PerspectiveCamera(resolvedFov, width / height, 0.1, 1000)
		camera.position.set(...position)
		camera.lookAt(...target)
		camera.updateProjectionMatrix()
		camera.updateMatrixWorld(true)

		const bounds = fitVisibleBounds.value
		const [offsetX, offsetY, offsetZ] = modelOffset.value
		let top = Number.POSITIVE_INFINITY
		let bottom = Number.NEGATIVE_INFINITY

		for (const x of [bounds.min[0], bounds.max[0]]) {
			for (const y of [bounds.min[1], bounds.max[1]]) {
				for (const z of [bounds.min[2], bounds.max[2]]) {
					const point = new THREE.Vector3(x + offsetX, y + offsetY, z + offsetZ)
					point.applyAxisAngle(MODEL_ROTATION_AXIS, fitModelRotation.value)
					point.project(camera)

					const screenY = ((1 - point.y) / 2) * height
					top = Math.min(top, screenY)
					bottom = Math.max(bottom, screenY)
				}
			}
		}

		return { bottom, top }
	})

	const hintTop = computed(() => `${projectedVisibleBounds.value.bottom + HINT_FOOT_OFFSET}px`)

	const spotlightY = computed(() => {
		const [, sizeY] = fitModelSize.value
		return -sizeY / 2 - 0.02
	})

	const spotlightPosition = computed<SkinPreviewTuple>(() => [0, spotlightY.value, 0])

	const spotlightScale = computed<SkinPreviewTuple>(() => {
		const [sizeX, , sizeZ] = fitModelSize.value
		const radius = Math.max(sizeX, sizeZ, 1) * 0.8
		return [radius, radius, radius]
	})

	function lockFitState() {
		if (!lockFitEnabled.value || fitLock.value || !isModelLoaded.value) return

		const { width, height } = containerSize.value
		if (width <= 1 || height <= 1) return

		fitLock.value = {
			containerSize: { width, height },
			modelCenter: cloneModelTuple(modelCenter.value),
			modelSize: cloneModelTuple(modelSize.value),
			padding: { ...resolvedFitPadding.value },
			rotation: modelRotation.value,
			visibleBounds: cloneBounds(visibleBounds.value),
		}
	}

	function resetFitLockForLayoutChange() {
		if (!lockFitEnabled.value) return

		fitLock.value = null
		lockFitState()
	}

	onMounted(() => {
		const el = containerElement.value
		if (!el) return

		resizeObserver = new ResizeObserver(([entry]) => {
			const { width, height } = entry.contentRect
			const nextContainerSize = {
				width: Math.max(width, 1),
				height: Math.max(height, 1),
			}
			const didContainerSizeChange =
				nextContainerSize.width !== containerSize.value.width ||
				nextContainerSize.height !== containerSize.value.height

			containerSize.value = nextContainerSize

			if (didContainerSizeChange) {
				resetFitLockForLayoutChange()
			}
		})

		resizeObserver.observe(el)
	})

	watch(
		() => isModelLoaded.value,
		(loaded) => {
			if (loaded) lockFitState()
		},
	)

	watch(
		() => lockFitEnabled.value,
		() => {
			fitLock.value = null
			lockFitState()
		},
	)

	watch([modelCenter, modelSize, visibleBounds, resolvedFitPadding], () => {
		resetFitLockForLayoutChange()
	})

	onUnmounted(() => {
		resizeObserver?.disconnect()
	})

	return {
		cameraConfig,
		hasResolvedFit,
		hintTop,
		modelOffset,
		spotlightPosition,
		spotlightScale,
	}
}
