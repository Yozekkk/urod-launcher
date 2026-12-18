/*
 * Adapted from Modrinth App: packages/ui/src/components/skin/use-skin-preview-renderer.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: on-demand rendering for reduced motion, missing WebGL
 * is reported instead of breaking the page.
 */
import * as THREE from 'three'
import { type ComputedRef, onMounted, onUnmounted, type Ref, ref, watch } from 'vue'

import { releaseGeometry } from './scene.ts'
import { createRadialSpotlightShader } from './shader.ts'
import type { SkinPreviewTuple } from './types.ts'

const MIN_PIXEL_RATIO = 1
const MAX_PIXEL_RATIO = 1.5

type MaybeReadonlyRef<T> = Ref<T> | ComputedRef<T>

function getOwnerWindow(element: HTMLElement) {
	return element.ownerDocument.defaultView ?? window
}

export function useSkinPreviewRenderer({
	canvasElement,
	scene,
	cameraConfig,
	modelGroupRotation,
	modelGroupPosition,
	modelGroupScale,
	modelOffset,
	spotlightPosition,
	spotlightScale,
	paused,
	revision,
	onBeforeRender,
}: {
	canvasElement: MaybeReadonlyRef<HTMLCanvasElement | null>
	scene: MaybeReadonlyRef<THREE.Object3D | null>
	cameraConfig: MaybeReadonlyRef<{
		fov: number
		position: SkinPreviewTuple
		target: SkinPreviewTuple
	}>
	modelGroupRotation: MaybeReadonlyRef<SkinPreviewTuple>
	modelGroupPosition: MaybeReadonlyRef<SkinPreviewTuple>
	modelGroupScale: MaybeReadonlyRef<SkinPreviewTuple>
	modelOffset: MaybeReadonlyRef<SkinPreviewTuple>
	spotlightPosition: MaybeReadonlyRef<SkinPreviewTuple>
	spotlightScale: MaybeReadonlyRef<SkinPreviewTuple>
	/** Draw only when something changes (reduced motion). */
	paused: MaybeReadonlyRef<boolean>
	/** Changes when a texture or animation state was replaced. */
	revision: MaybeReadonlyRef<unknown>
	onBeforeRender: () => void
}) {
	const root = new THREE.Scene()
	const camera = new THREE.PerspectiveCamera()
	const modelGroup = new THREE.Group()
	const modelOffsetGroup = new THREE.Group()
	const spotlight = new THREE.Mesh(
		new THREE.CircleGeometry(1, 128),
		new THREE.ShaderMaterial(createRadialSpotlightShader()),
	)
	const directionalLight = new THREE.DirectionalLight(0xffffff, 1.2)
	const drawingBufferSize = new THREE.Vector2()

	spotlight.rotation.x = -Math.PI / 2
	directionalLight.position.set(-3, 4, -2)
	modelGroup.add(modelOffsetGroup)
	root.add(modelGroup, spotlight, camera, new THREE.AmbientLight(0xffffff, 2), directionalLight)

	let renderer: THREE.WebGLRenderer | null = null
	let resizeObserver: ResizeObserver | undefined
	let mountedModel: THREE.Object3D | null = null
	let canvasSize = { width: 0, height: 0 }
	let frameWindow: Window | null = null
	let frameHandle: number | null = null
	const isUnavailable = ref(false)

	function syncDrawingBuffer(activeRenderer: THREE.WebGLRenderer, canvas: HTMLCanvasElement) {
		const pixelRatio = THREE.MathUtils.clamp(
			getOwnerWindow(canvas).devicePixelRatio,
			MIN_PIXEL_RATIO,
			MAX_PIXEL_RATIO,
		)
		if (pixelRatio !== activeRenderer.getPixelRatio()) {
			activeRenderer.setPixelRatio(pixelRatio)
		}

		const { x: width, y: height } = activeRenderer.getSize(drawingBufferSize)
		if (width !== canvasSize.width || height !== canvasSize.height) {
			activeRenderer.setSize(canvasSize.width, canvasSize.height, false)
			camera.aspect = canvasSize.width / canvasSize.height
		}
	}

	function syncSceneGraph() {
		const model = scene.value
		if (model !== mountedModel) {
			if (mountedModel) {
				modelOffsetGroup.remove(mountedModel)
				releaseGeometry(mountedModel)
			}
			if (model) modelOffsetGroup.add(model)
			mountedModel = model
		}

		modelGroup.rotation.set(...modelGroupRotation.value)
		modelGroup.position.set(...modelGroupPosition.value)
		modelGroup.scale.set(...modelGroupScale.value)
		modelOffsetGroup.position.set(...modelOffset.value)
		spotlight.position.set(...spotlightPosition.value)
		spotlight.scale.set(...spotlightScale.value)

		const { fov, position, target } = cameraConfig.value
		camera.fov = fov
		camera.position.set(...position)
		camera.lookAt(...target)
		camera.updateProjectionMatrix()
	}

	function renderFrame() {
		const canvas = canvasElement.value
		if (!renderer || !canvas || canvasSize.width === 0 || canvasSize.height === 0) return

		syncDrawingBuffer(renderer, canvas)
		syncSceneGraph()
		renderer.render(root, camera)
	}

	function requestFrame() {
		const canvas = canvasElement.value
		if (!canvas || !renderer || frameHandle !== null) return

		frameWindow = getOwnerWindow(canvas)
		frameHandle = frameWindow.requestAnimationFrame(() => {
			frameHandle = null
			onBeforeRender()
			renderFrame()
			if (!paused.value) requestFrame()
		})
	}

	onMounted(() => {
		const canvas = canvasElement.value
		if (!canvas) return

		try {
			renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true })
		} catch {
			isUnavailable.value = true
			return
		}
		renderer.outputColorSpace = THREE.SRGBColorSpace
		renderer.toneMapping = THREE.NoToneMapping
		renderer.toneMappingExposure = 10

		resizeObserver = new ResizeObserver(([entry]) => {
			canvasSize = { width: entry.contentRect.width, height: entry.contentRect.height }
			renderFrame()
		})
		resizeObserver.observe(canvas)

		requestFrame()
	})

	watch(
		[
			paused,
			scene,
			cameraConfig,
			modelGroupRotation,
			modelGroupPosition,
			modelGroupScale,
			modelOffset,
			revision,
		],
		requestFrame,
		{ flush: 'post' },
	)

	onUnmounted(() => {
		if (frameHandle !== null) frameWindow?.cancelAnimationFrame(frameHandle)
		resizeObserver?.disconnect()

		if (mountedModel) {
			modelOffsetGroup.remove(mountedModel)
			releaseGeometry(mountedModel)
		}
		mountedModel = null
		spotlight.geometry.dispose()
		spotlight.material.dispose()

		renderer?.dispose()
		renderer?.forceContextLoss()
		renderer = null
	})

	return { isUnavailable }
}
