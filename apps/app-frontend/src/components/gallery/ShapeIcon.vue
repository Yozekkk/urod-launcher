<script setup lang="ts">
import { Circle, MoveUpRight, RectangleHorizontal, Slash, Square, Triangle } from 'lucide-vue-next'
import type { ShapeKind } from '../../gallery/geometry'

withDefaults(defineProps<{ kind: ShapeKind; size?: number }>(), { size: 18 })
const icons = {
	arrow: MoveUpRight,
	line: Slash,
	rectangle: RectangleHorizontal,
	square: Square,
	circle: Circle,
	triangle: Triangle,
} as const
</script>

<template>
	<!-- Lucide has no ellipse; the same grid and stroke are used. -->
	<svg
		v-if="kind === 'ellipse'"
		:width="size"
		:height="size"
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="1.8"
		aria-hidden="true"
	>
		<ellipse cx="12" cy="12" rx="10" ry="6.5" />
	</svg>
	<component :is="icons[kind]" v-else :size="size" :stroke-width="1.8" aria-hidden="true" />
</template>
