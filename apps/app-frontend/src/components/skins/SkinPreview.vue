<!--
	Adapted from Modrinth App: packages/ui/src/components/skin/SkinPreviewRendererImpl.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: Figma layout, keyboard rotation, reduced motion,
	error state; nametag, subtitle and Ears mod support removed.
-->
<script setup lang="ts">
import { computed, toRef, useTemplateRef, watch } from 'vue'
import classicModel from '../../skins/models/classic-player.glb?url'
import slimModel from '../../skins/models/slim-player.glb?url'
import { useSkinPreviewAnimation } from '../../skins/animation'
import { useSkinPreviewControls } from '../../skins/controls'
import { useSkinPreviewFit } from '../../skins/fit'
import { useSkinPreviewLoading } from '../../skins/loading'
import { useSkinPreviewRenderer } from '../../skins/renderer'
import { useSkinPreviewScene } from '../../skins/scene'
import { syncDamageFlashShader } from '../../skins/shader'
import type { SkinPreviewFitPadding, SkinPreviewFraming, SkinPreviewTuple } from '../../skins/types'

const props = withDefaults(
	defineProps<{
		texture: string
		slim: boolean
		cape?: string
		framing?: SkinPreviewFraming
		fitPadding?: Partial<SkinPreviewFitPadding>
		initialRotation?: number
		/** Show a still pose: reduced motion or a dialog covers the preview. */
		paused?: boolean
	}>(),
	{
		cape: undefined,
		framing: 'page',
		fitPadding: undefined,
		initialRotation: Math.PI / 8,
		paused: false,
	},
)
const container = useTemplateRef<HTMLElement>('container')
const canvas = useTemplateRef<HTMLCanvasElement>('canvas')
const animationConfig = computed(() => ({
	baseAnimation: 'idle',
	randomAnimations: ['idle_sub_1', 'idle_sub_2', 'idle_sub_3'],
	randomAnimationInterval: 8000,
	transitionDuration: 0.2,
}))
const {
	cleanupAnimationState,
	clickImpulseOffsetX,
	clickImpulseRotationZ,
	clickImpulseScaleX,
	clickImpulseScaleY,
	damageFlashIntensity,
	initializeAnimations,
	playClickInteraction,
	updateAnimations,
} = useSkinPreviewAnimation(animationConfig)
const { modelRotation, onCanvasClick, onKeyDown, onPointerDown, onPointerMove, onPointerUp } =
	useSkinPreviewControls({
		initialRotation: toRef(props, 'initialRotation'),
		onClickWithoutDrag: () => {
			if (!props.paused) playClickInteraction()
		},
	})
const { hasFailed, isModelLoaded, isTextureLoaded, modelCenter, modelSize, scene, visibleBounds } =
	useSkinPreviewScene({
		selectedModelSrc: computed(() => (props.slim ? slimModel : classicModel)),
		textureSrc: toRef(props, 'texture'),
		capeSrc: toRef(props, 'cape'),
		initializeAnimations,
		cleanupAnimationState,
	})
const { cameraConfig, hasResolvedFit, hintTop, modelOffset, spotlightPosition, spotlightScale } =
	useSkinPreviewFit({
		containerElement: container,
		lockFit: computed(() => true),
		framing: toRef(props, 'framing'),
		fitZoom: computed(() => undefined),
		fitPadding: toRef(props, 'fitPadding'),
		modelRotation,
		modelCenter,
		modelSize,
		visibleBounds,
		isModelLoaded,
	})
const isReady = computed(() => isModelLoaded.value && isTextureLoaded.value && hasResolvedFit.value)
const syncDamageFlash = () => syncDamageFlashShader(scene.value, damageFlashIntensity.value)
watch(scene, syncDamageFlash, { immediate: true })
watch(damageFlashIntensity, syncDamageFlash)
const { isUnavailable } = useSkinPreviewRenderer({
	canvasElement: canvas,
	scene,
	cameraConfig,
	modelGroupRotation: computed<SkinPreviewTuple>(() => [
		0,
		modelRotation.value,
		clickImpulseRotationZ.value,
	]),
	modelGroupPosition: computed<SkinPreviewTuple>(() => [clickImpulseOffsetX.value, 0, 0]),
	modelGroupScale: computed<SkinPreviewTuple>(() => [
		clickImpulseScaleX.value,
		clickImpulseScaleY.value,
		1,
	]),
	modelOffset,
	spotlightPosition,
	spotlightScale,
	paused: toRef(props, 'paused'),
	revision: isReady,
	onBeforeRender: updateAnimations,
})
const failed = computed(() => hasFailed.value || isUnavailable.value)
const { isPreviewVisible, showLoading } = useSkinPreviewLoading(isReady, failed)
</script>

<template>
	<div ref="container" class="skin-viewer">
		<canvas
			ref="canvas"
			:class="{ visible: isPreviewVisible && !failed }"
			role="img"
			tabindex="0"
			aria-label="Трёхмерный просмотр скина. Поворот — стрелки влево и вправо"
			@click="onCanvasClick"
			@keydown="onKeyDown"
			@pointerdown="onPointerDown"
			@pointermove="onPointerMove"
			@pointerup="onPointerUp"
			@pointercancel="onPointerUp"
		/>
		<p v-if="failed" class="skin-viewer-state" role="status">
			{{
				isUnavailable
					? 'Трёхмерный просмотр недоступен на этом устройстве'
					: 'Не удалось показать модель'
			}}
		</p>
		<span v-else-if="showLoading" class="skin-viewer-state" role="status">
			<i class="skin-viewer-spinner" />Загрузка
		</span>
		<p v-else-if="isPreviewVisible" class="skin-viewer-hint" :style="{ top: hintTop }">
			<img src="/figma/8e05e.svg" width="16" height="9" alt="" />Перетащите, чтобы повернуть
		</p>
	</div>
</template>

<style scoped>
.skin-viewer {
	position: relative;
	width: 100%;
	height: 100%;
}
.skin-viewer canvas {
	display: block;
	width: 100%;
	height: 100%;
	border-radius: calc(14px * var(--ui-round, 1));
	opacity: 0;
	cursor: grab;
	touch-action: none;
	transition: opacity var(--motion-slow);
}
.skin-viewer canvas:active {
	cursor: grabbing;
}
.skin-viewer canvas.visible {
	opacity: 1;
}
.skin-viewer canvas:focus-visible {
	outline: 2px solid var(--figma-accent);
	outline-offset: -2px;
}
.skin-viewer-state {
	position: absolute;
	inset: 0;
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	gap: 12px;
	margin: 0;
	padding: 12px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
	text-align: center;
	pointer-events: none;
}
.skin-viewer-spinner {
	width: 22px;
	height: 22px;
	border: 2px solid var(--figma-border);
	border-top-color: var(--figma-accent);
	border-radius: 50%;
	animation: spin 0.9s linear infinite;
}
.skin-viewer-hint {
	position: absolute;
	left: 0;
	right: 0;
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 5px;
	margin: 0;
	color: var(--figma-muted);
	font-size: calc(9px * var(--ui-text, 1));
	white-space: nowrap;
	pointer-events: none;
}
</style>
