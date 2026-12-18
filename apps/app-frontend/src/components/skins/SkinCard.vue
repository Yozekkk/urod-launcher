<!--
	Adapted from Modrinth App: packages/ui/src/components/skin/SkinButton.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: UrodLauncher palette and Figma card size, name row,
	translations, head image as a fallback when WebGL is unavailable.
-->
<script setup lang="ts">
import { ref, watch } from 'vue'

const props = defineProps<{
	name: string
	image?: string
	fallback?: string | null
	selected: boolean
	active: boolean
	disabled?: boolean
}>()
const emit = defineEmits<{ select: [] }>()
const loaded = ref(false)
watch(
	() => props.image || props.fallback,
	() => (loaded.value = false),
)
</script>

<template>
	<div class="skin-card" :class="{ selected, active }">
		<button
			class="skin-card-select"
			:aria-label="`Выбрать скин ${name}${active ? ', активный' : ''}`"
			:aria-pressed="selected"
			:disabled="disabled"
			@click="emit('select')"
		/>
		<Transition name="skin-card-fade">
			<span v-if="!loaded" class="skin-card-skeleton" aria-hidden="true" />
		</Transition>
		<img
			v-if="image || fallback"
			class="skin-card-image"
			:class="{ loaded, head: !image }"
			:src="image || fallback || ''"
			alt=""
			draggable="false"
			@load="loaded = true"
		/>
		<span v-if="active" class="skin-card-active">Активный</span>
		<span class="skin-card-name">{{ name }}</span>
		<span class="skin-card-actions"><slot /></span>
	</div>
</template>

<style scoped>
.skin-card {
	position: relative;
	display: flex;
	align-items: flex-end;
	justify-content: center;
	aspect-ratio: 136 / 176;
	border: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(22px * var(--ui-round, 1));
	background: var(--figma-control);
	isolation: isolate;
	overflow: hidden;
	transition:
		border-color var(--motion-base),
		background-color var(--motion-base),
		transform var(--motion-slow) var(--ease-out-expo);
}
.skin-card::after {
	position: absolute;
	inset: 0;
	z-index: 2;
	background: linear-gradient(180deg, transparent 55%, #101010d9 100%);
	content: '';
	opacity: 0;
	pointer-events: none;
	transition: opacity var(--motion-base);
}
.skin-card:hover,
.skin-card:focus-within {
	border-color: var(--tone-hover);
	background: var(--tone-raised);
}
.skin-card:is(:hover, :focus-within)::after {
	opacity: 1;
}
.skin-card:active:not(:has(.skin-card-actions :active)) {
	transform: scale(0.985);
}
.skin-card.selected {
	border-color: var(--figma-accent);
}
.skin-card:has(.skin-card-select:focus-visible) {
	outline: 2px solid var(--figma-accent);
	outline-offset: 2px;
}
.skin-card-select {
	position: absolute;
	inset: 0;
	z-index: 3;
	padding: 0;
	border: 0;
	background: transparent;
	cursor: pointer;
}
.skin-card-select:focus-visible {
	outline: none;
}
.skin-card-skeleton {
	position: absolute;
	inset: 0;
	background: linear-gradient(145deg, var(--figma-control), var(--tone-raised));
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.skin-card-fade-leave-active {
	transition: opacity 0.1s;
}
.skin-card-fade-leave-to {
	opacity: 0;
}
.skin-card-image {
	width: 100%;
	height: 95%;
	object-fit: contain;
	object-position: bottom;
	filter: drop-shadow(0 4px 8px #0006);
	opacity: 0;
	transition:
		opacity 0.1s,
		filter 0.2s ease-in-out;
}
.skin-card-image.loaded {
	opacity: 1;
}
.skin-card-image.head {
	width: 64px;
	height: 64px;
	margin: auto;
	border-radius: calc(12px * var(--ui-round, 1));
	image-rendering: pixelated;
}
.skin-card:hover .skin-card-image {
	filter: drop-shadow(0 2px 4px #0003);
}
.skin-card-active {
	position: absolute;
	z-index: 4;
	top: 9px;
	left: 9px;
	padding: 3px 8px;
	border-radius: calc(8px * var(--ui-round, 1));
	background: var(--figma-accent);
	color: #fff;
	font-size: calc(8px * var(--ui-text, 1));
	pointer-events: none;
}
.skin-card-name,
.skin-card-actions {
	position: absolute;
	z-index: 4;
	transform: translateY(8px);
	opacity: 0;
	transition:
		opacity var(--motion-base),
		transform var(--motion-base);
}
.skin-card-name {
	right: 10px;
	bottom: 10px;
	left: 10px;
	overflow: hidden;
	font-size: calc(11px * var(--ui-text, 1));
	text-align: center;
	text-overflow: ellipsis;
	white-space: nowrap;
	pointer-events: none;
}
.skin-card-actions {
	top: 8px;
	right: 8px;
	display: flex;
	gap: 5px;
	transform: translateY(-6px);
}
.skin-card:is(:hover, :focus-within) :is(.skin-card-name, .skin-card-actions) {
	transform: none;
	opacity: 1;
}
.skin-card-actions :slotted(button) {
	display: grid;
	place-items: center;
	width: 26px;
	height: 26px;
	padding: 0;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: #111d;
	color: var(--figma-text-soft);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base);
}
.skin-card-actions :slotted(button:hover:not(:disabled)) {
	background: var(--figma-accent);
	color: #fff;
}
</style>
