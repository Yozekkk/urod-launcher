<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import type { Shot } from '../../gallery/api'
import AppIcon from '../AppIcon.vue'

const props = defineProps<{ shot: Shot; date: string; source?: string; failed: boolean }>()
/** The card is close to the visible area (`true`) or has left it. */
const emit = defineEmits<{ near: [value: boolean]; open: [] }>()
const root = ref<HTMLElement | null>(null)
let near = false
let observer: IntersectionObserver | undefined
onMounted(() => {
	if (!root.value) return
	observer = new IntersectionObserver(
		(entries) => {
			near = entries[entries.length - 1].isIntersecting
			emit('near', near)
		},
		{ root: root.value.closest('.main-area'), rootMargin: '400px 0px' },
	)
	observer.observe(root.value)
})
// An overwritten file needs a new preview although the card has not moved.
watch(
	() => props.shot,
	() => near && emit('near', true),
)
onUnmounted(() => {
	observer?.disconnect()
	emit('near', false)
})
</script>

<template>
	<button ref="root" class="gallery-card" @click="emit('open')">
		<img v-if="source" :src="source" :alt="shot.name" decoding="async" draggable="false" />
		<em v-else-if="failed"><AppIcon name="image" :size="26" />Не удалось прочитать файл</em>
		<i v-else />
		<span
			><strong>{{ shot.instance_name }}</strong
			><small>{{ date }}</small></span
		>
	</button>
</template>

<style scoped>
.gallery-card {
	position: relative;
	aspect-ratio: 235 / 132;
	padding: 0;
	border: 1.5px solid transparent;
	border-radius: calc(22px * var(--ui-round, 1));
	background: var(--figma-control);
	overflow: hidden;
	text-align: left;
	cursor: pointer;
	transition:
		border-color var(--motion-base),
		opacity var(--motion-base),
		transform var(--motion-base) var(--ease-out-expo);
}
.gallery-card:is(:hover, :focus-visible) {
	border-color: var(--figma-accent);
	transform: translateY(-2px);
}
.gallery-card:active {
	transform: scale(0.985);
}
img {
	width: 100%;
	height: 100%;
	object-fit: cover;
	transition: transform calc(400ms * var(--ui-motion, 1)) var(--ease-out-expo);
	animation: gallery-appear var(--motion-slow) ease-out;
}
.gallery-card:hover img {
	transform: scale(1.04);
}
i {
	display: block;
	width: 100%;
	height: 100%;
	background: var(--figma-control);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
em {
	display: grid;
	place-content: center;
	justify-items: center;
	gap: 8px;
	height: 100%;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
	font-style: normal;
}
span {
	position: absolute;
	right: 0;
	bottom: 0;
	left: 0;
	padding: 26px 14px 10px;
	background: linear-gradient(transparent, #000c);
	color: #fff;
	opacity: 0;
	transition: opacity var(--motion-base);
}
.gallery-card:is(:hover, :focus-visible) span {
	opacity: 1;
}
:is(strong, small) {
	display: block;
	overflow: hidden;
	font-size: calc(12px * var(--ui-text, 1));
	font-weight: 500;
	text-overflow: ellipsis;
	white-space: nowrap;
}
small {
	color: #c9c9cc;
	font-size: calc(10px * var(--ui-text, 1));
	font-weight: 400;
}
@keyframes gallery-appear {
	from {
		opacity: 0;
	}
}
</style>
