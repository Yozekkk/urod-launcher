<!--
	Adapted from Modrinth App: packages/ui/src/components/skin/{CapeButton,CapeLikeTextButton}.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: both buttons merged, Figma size, UrodLauncher palette.
-->
<script setup lang="ts">
import { vTooltip } from '../../tooltip'

defineProps<{ name: string; texture?: string; selected: boolean; disabled?: boolean }>()
const emit = defineEmits<{ select: [] }>()
</script>

<template>
	<button
		v-tooltip="texture ? name : ''"
		type="button"
		class="cape-button"
		:class="{ selected }"
		:aria-label="texture ? `Плащ ${name}` : name"
		:aria-pressed="selected"
		:disabled="disabled"
		@click="emit('select')"
	>
		<span v-if="texture" class="cape-image"><img :src="texture" alt="" draggable="false" /></span>
		<span v-else class="cape-text"><slot /></span>
	</button>
</template>

<style scoped>
.cape-button {
	width: 52px;
	height: 84px;
	padding: 3px;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		transform var(--motion-base);
}
.cape-button:hover:not(:disabled) {
	background: var(--tone-hover);
}
.cape-button:active:not(:disabled) {
	transform: scale(0.95);
}
.cape-button.selected {
	background: var(--figma-accent);
}
.cape-button:disabled {
	cursor: not-allowed;
	opacity: 0.6;
}
.cape-image,
.cape-text {
	position: relative;
	display: block;
	width: 100%;
	height: 100%;
	border-radius: calc(6px * var(--ui-round, 1));
	overflow: hidden;
}
.cape-text {
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	gap: 3px;
	background: var(--figma-border);
	font-size: calc(9px * var(--ui-text, 1));
	line-height: 1.2;
}
.cape-image img {
	position: absolute;
	object-fit: cover;
	image-rendering: pixelated;
	/* The front of a cape is 10x16 px at (1, 1) of the 64x32 texture. */
	width: calc(64 / 10 * 100%);
	height: calc(32 / 16 * 100%);
	left: calc(1 / 10 * -100%);
	top: calc(1 / 16 * -100%);
	/* Hide neighbouring pixels that appear because of rounding. */
	scale: 1.01;
	transform-origin: calc(10 / 2 / 64 * 100%) calc(16 / 2 / 32 * 100%);
}
.cape-button.selected .cape-image::before {
	position: absolute;
	inset: 0;
	z-index: 2;
	box-shadow: inset 0 0 4px 4px #0006;
	content: '';
}
</style>
