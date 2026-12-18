<script setup lang="ts">
defineProps<{ title: string; detail?: string; stacked?: boolean }>()
</script>

<template>
	<div class="settings-row" :class="{ stacked }">
		<div>
			<strong>{{ title }}</strong>
			<p v-if="detail">{{ detail }}</p>
		</div>
		<slot />
	</div>
</template>

<style scoped>
.settings-row {
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 20px;
	min-height: 40px;
}
.settings-row.stacked {
	flex-direction: column;
	align-items: stretch;
	gap: 8px;
}
.settings-row > div:first-child {
	min-width: 0;
}
strong {
	display: block;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 600;
	line-height: 1.2;
}
p {
	margin: 3px 0 0;
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
	line-height: 1.3;
	overflow-wrap: anywhere;
}
</style>
