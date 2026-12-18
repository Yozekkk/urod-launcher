<script setup lang="ts">
/** User's image, or the default red UrodLauncher icon when the instance has none. */
defineProps<{ src?: string | null; cover?: boolean }>()
</script>
<template>
	<img v-if="src" class="instance-icon-image" :src="src" alt="" draggable="false" />
	<span v-else class="instance-icon-default" :class="{ cover }"
		><img src="/figma/8aecb.png" alt="" draggable="false"
	/></span>
</template>
