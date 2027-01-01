<script setup lang="ts">
import { tagIcons } from '../../catalog/tag-icons'

defineProps<{ name: string; size?: number }>()
</script>

<template>
	<!-- The markup is a constant from tag-icons.ts, never text from the network. -->
	<!-- eslint-disable vue/no-v-html -->
	<svg
		v-if="tagIcons[name]"
		:viewBox="tagIcons[name].box"
		:width="size || 14"
		:height="size || 14"
		fill="none"
		aria-hidden="true"
		v-html="tagIcons[name].body"
	/>
	<!-- eslint-enable vue/no-v-html -->
</template>
