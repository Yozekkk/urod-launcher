/*
 * Adapted from Modrinth App: packages/ui/src/composables/skin-rendering/use-skin-preview-scene.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: Ears mod support removed, parsed models are
 * shared between previews (geometries stay cached), failures are reported to the page.
 */
import * as THREE from 'three'
import { type GLTF, GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js'
import { clone as cloneSkeleton } from 'three/examples/jsm/utils/SkeletonUtils.js'
import {
	type ComputedRef,
	markRaw,
	onBeforeMount,
	onUnmounted,
	type Ref,
	ref,
	type ShallowRef,
	shallowRef,
	watch,
} from 'vue'

import {
	applyCapeTexture,
	applyTexture,
	createTransparentTexture,
	loadTexture as loadSkinTexture,
} from './materials.ts'
import type { SkinPreviewBounds, SkinPreviewTuple } from './types.ts'

const SKIN_LAYER_DEPTH_BIAS = -1

function configureSkinPreviewMesh(mesh: THREE.Mesh) {
	const isSkinLayer = mesh.name.endsWith('_Layer')
	mesh.renderOrder = 0

	const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material]
	materials.forEach((material) => {
		if (!(material instanceof THREE.MeshStandardMaterial) || material.name === 'cape') return

		material.transparent = isSkinLayer
		material.alphaTest = 0.1
		material.depthTest = true
		material.depthWrite = true
		material.polygonOffset = isSkinLayer
		material.polygonOffsetFactor = isSkinLayer ? SKIN_LAYER_DEPTH_BIAS : 0
		material.polygonOffsetUnits = isSkinLayer ? SKIN_LAYER_DEPTH_BIAS : 0
		material.needsUpdate = true
	})
}

const playerModels = new Map<string, Promise<GLTF>>()

/** Both player models are parsed once and cloned for every preview. */
export function loadPlayerModel(src: string) {
	let model = playerModels.get(src)
	if (!model) {
		model = new GLTFLoader().loadAsync(src)
		model.catch(() => playerModels.delete(src))
		playerModels.set(src, model)
	}
	return model
}

export function cloneSceneForRenderer(source: THREE.Object3D) {
	const cloned = cloneSkeleton(source)

	cloned.traverse((object) => {
		const mesh = object as THREE.Mesh
		if (!mesh.isMesh || !mesh.material) return

		mesh.material = Array.isArray(mesh.material)
			? mesh.material.map((material) => material.clone())
			: mesh.material.clone()

		configureSkinPreviewMesh(mesh)
	})

	return markRaw(cloned)
}

export function disposeScene(root: THREE.Object3D | null) {
	if (!root) return

	const resources = new Set<THREE.Material>()

	root.traverse((object) => {
		const mesh = object as THREE.Mesh
		if (!mesh.isMesh) return

		if (!mesh.material) return

		const meshMaterials = Array.isArray(mesh.material) ? mesh.material : [mesh.material]
		meshMaterials.forEach((material) => resources.add(material))
	})

	resources.forEach((resource) => resource.dispose())
}

/**
 * Parsed models are cached, so their geometry outlives a preview. Each renderer subscribes to the
 * geometry it drew; without this call the cache would keep every closed renderer and its page alive.
 */
export function releaseGeometry(model: THREE.Object3D) {
	model.traverse((object) => (object as THREE.Mesh).geometry?.dispose())
}

function getMappedTextures(root: THREE.Object3D | null) {
	const textures = new Set<THREE.Texture>()

	root?.traverse((object) => {
		const mesh = object as THREE.Mesh
		if (!mesh.isMesh || !mesh.material) return

		const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material]
		materials.forEach((material) => {
			const map = (material as THREE.MeshStandardMaterial).map
			if (map) textures.add(map)
		})
	})

	return textures
}

function getVisibleMeshBox(
	root: THREE.Object3D,
	includeMesh: (mesh: THREE.Mesh) => boolean = () => true,
): THREE.Box3 | null {
	root.updateWorldMatrix(true, true)

	const result = new THREE.Box3()
	const meshBox = new THREE.Box3()
	const rootParentInverse = new THREE.Matrix4()
	const meshToRootParent = new THREE.Matrix4()
	let found = false

	if (root.parent) {
		rootParentInverse.copy(root.parent.matrixWorld).invert()
	}

	root.traverse((object) => {
		const mesh = object as THREE.Mesh
		if (!mesh.isMesh || !mesh.geometry || mesh.visible === false || !includeMesh(mesh)) return

		const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material]
		if (materials.length && materials.every((material) => material.visible === false)) return

		if (!mesh.geometry.boundingBox) {
			mesh.geometry.computeBoundingBox()
		}

		if (!mesh.geometry.boundingBox) return

		meshToRootParent.multiplyMatrices(rootParentInverse, mesh.matrixWorld)
		meshBox.copy(mesh.geometry.boundingBox).applyMatrix4(meshToRootParent)
		result.union(meshBox)
		found = true
	})

	return found && !result.isEmpty() ? result.clone() : null
}

function isPlayerMesh(mesh: THREE.Mesh) {
	const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material]
	return materials.some((material) => material.name !== 'cape')
}

type MaybeReadonlyRef<T> = Ref<T> | ComputedRef<T>

export function useSkinPreviewScene({
	selectedModelSrc,
	textureSrc,
	capeSrc,
	initializeAnimations,
	cleanupAnimationState,
}: {
	selectedModelSrc: MaybeReadonlyRef<string>
	textureSrc: MaybeReadonlyRef<string>
	capeSrc: MaybeReadonlyRef<string | undefined>
	initializeAnimations: (loadedScene: THREE.Object3D, clips: THREE.AnimationClip[]) => void
	cleanupAnimationState: (root: THREE.Object3D | null) => void
}) {
	const scene = shallowRef<THREE.Object3D | null>(null)
	const lastCapeSrc = ref<string | undefined>(undefined)
	const loadedModelSrc = ref<string | undefined>(undefined)
	const loadedTextureSrc = ref<string | undefined>(undefined)
	const loadedCapeSrc = ref<string | undefined>(undefined)
	const texture = shallowRef<THREE.Texture | null>(null)
	const capeTexture = shallowRef<THREE.Texture | null>(null)
	const transparentTexture = createTransparentTexture()
	const retiredTextures = new Set<THREE.Texture>()
	const modelCenter = ref<SkinPreviewTuple>([0, 1, 0])
	const modelSize = ref<SkinPreviewTuple>([1, 2, 1])
	const visibleBounds = ref<SkinPreviewBounds>({
		min: [-0.5, 0, -0.5],
		max: [0.5, 2, 0.5],
	})
	const isModelLoaded = ref(false)
	const isTextureLoaded = ref(false)
	const hasFailed = ref(false)
	let modelLoadVersion = 0
	let textureLoadVersion = 0
	let capeLoadVersion = 0
	let isUnmounted = false

	function applyTextureToLoadedModel() {
		if (
			!scene.value ||
			!texture.value ||
			loadedModelSrc.value !== selectedModelSrc.value ||
			loadedTextureSrc.value !== textureSrc.value
		) {
			return
		}

		applyTexture(scene.value, texture.value)
	}

	function applyCapeTextureToLoadedModel() {
		if (!scene.value || loadedModelSrc.value !== selectedModelSrc.value) return

		applyCapeTexture(
			scene.value,
			loadedCapeSrc.value === capeSrc.value ? capeTexture.value : null,
			transparentTexture,
		)
	}

	async function loadModel(src: string) {
		const loadVersion = ++modelLoadVersion
		hasFailed.value = false

		try {
			isModelLoaded.value = false
			const { scene: loadedScene, animations } = await loadPlayerModel(src)
			const clonedScene = cloneSceneForRenderer(loadedScene)
			if (isUnmounted || loadVersion !== modelLoadVersion) {
				disposeScene(clonedScene)
				return
			}

			const previousScene = scene.value
			cleanupAnimationState(previousScene)
			disposeScene(previousScene)
			scene.value = clonedScene
			loadedModelSrc.value = src

			applyTextureToLoadedModel()

			applyCapeTextureToLoadedModel()
			disposeRetiredTextures()

			if (animations && animations.length > 0) {
				initializeAnimations(clonedScene, animations)
			}

			updateModelInfo()
			isModelLoaded.value = true
		} catch {
			if (!isUnmounted && loadVersion === modelLoadVersion) {
				isModelLoaded.value = false
				hasFailed.value = true
			}
		}
	}

	async function loadAndApplyTexture(src: string) {
		if (!src) return null

		try {
			const loadedTexture = await loadSkinTexture(src)
			if (isUnmounted) {
				loadedTexture.dispose()
				return null
			}
			return loadedTexture
		} catch {
			hasFailed.value = true
			return null
		}
	}

	function replaceTexture(
		slot: ShallowRef<THREE.Texture | null>,
		nextTexture: THREE.Texture | null,
	) {
		if (slot.value) retiredTextures.add(slot.value)
		slot.value = nextTexture
	}

	function disposeRetiredTextures() {
		if (retiredTextures.size === 0) return

		const mappedTextures = getMappedTextures(scene.value)
		retiredTextures.forEach((retiredTexture) => {
			if (mappedTextures.has(retiredTexture)) return

			retiredTexture.dispose()
			retiredTextures.delete(retiredTexture)
		})
	}

	async function loadAndApplyCapeTexture(src: string | undefined) {
		if (src === lastCapeSrc.value) return

		const loadVersion = ++capeLoadVersion
		lastCapeSrc.value = src

		let loadedCapeTexture: THREE.Texture | null = null
		if (src) {
			loadedCapeTexture = await loadAndApplyTexture(src)
		}
		if (isUnmounted || loadVersion !== capeLoadVersion) {
			loadedCapeTexture?.dispose()
			return
		}

		replaceTexture(capeTexture, loadedCapeTexture)
		loadedCapeSrc.value = src
		applyCapeTextureToLoadedModel()
		disposeRetiredTextures()
		updateModelInfo()
	}

	function updateModelInfo() {
		const box = scene.value ? getVisibleMeshBox(scene.value) : null
		const playerBox = scene.value ? getVisibleMeshBox(scene.value, isPlayerMesh) : null

		if (!box) {
			modelCenter.value = [0, 1, 0]
			modelSize.value = [1, 2, 1]
			visibleBounds.value = {
				min: [-0.5, 0, -0.5],
				max: [0.5, 2, 0.5],
			}
			return
		}

		const center = new THREE.Vector3()
		const playerCenter = new THREE.Vector3()
		const rotationCenterBox = playerBox ?? box

		box.getCenter(center)
		rotationCenterBox.getCenter(playerCenter)

		const halfWidth = Math.max(
			Math.abs(box.min.x - playerCenter.x),
			Math.abs(box.max.x - playerCenter.x),
		)
		const halfDepth = Math.max(
			Math.abs(box.min.z - playerCenter.z),
			Math.abs(box.max.z - playerCenter.z),
		)

		modelCenter.value = [playerCenter.x, center.y, playerCenter.z]
		modelSize.value = [
			Math.max(halfWidth * 2, 0.001),
			Math.max(box.max.y - box.min.y, 0.001),
			Math.max(halfDepth * 2, 0.001),
		]
		visibleBounds.value = {
			min: [box.min.x, box.min.y, box.min.z],
			max: [box.max.x, box.max.y, box.max.z],
		}
	}

	watch(
		() => selectedModelSrc.value,
		(src) => loadModel(src),
	)
	watch(
		() => textureSrc.value,
		async (newSrc) => {
			const loadVersion = ++textureLoadVersion
			hasFailed.value = false

			isTextureLoaded.value = false
			const loadedTexture = await loadAndApplyTexture(newSrc)
			if (isUnmounted || loadVersion !== textureLoadVersion) {
				loadedTexture?.dispose()
				return
			}

			replaceTexture(texture, loadedTexture)
			loadedTextureSrc.value = newSrc
			applyTextureToLoadedModel()
			disposeRetiredTextures()
			updateModelInfo()
			isTextureLoaded.value = true
		},
	)
	watch(
		() => capeSrc.value,
		async (newCapeSrc) => {
			await loadAndApplyCapeTexture(newCapeSrc)
		},
	)

	onBeforeMount(async () => {
		try {
			isTextureLoaded.value = false
			replaceTexture(texture, await loadAndApplyTexture(textureSrc.value))
			loadedTextureSrc.value = textureSrc.value
			isTextureLoaded.value = true

			await loadModel(selectedModelSrc.value)

			if (capeSrc.value) {
				await loadAndApplyCapeTexture(capeSrc.value)
			}
		} catch {
			hasFailed.value = true
		}
	})

	onUnmounted(() => {
		isUnmounted = true
		modelLoadVersion++
		textureLoadVersion++
		capeLoadVersion++

		cleanupAnimationState(scene.value)
		disposeScene(scene.value)
		scene.value = null
		transparentTexture.dispose()
		replaceTexture(texture, null)
		replaceTexture(capeTexture, null)
		disposeRetiredTextures()
	})

	return {
		hasFailed,
		isModelLoaded,
		isTextureLoaded,
		modelCenter,
		modelSize,
		scene,
		visibleBounds,
	}
}
