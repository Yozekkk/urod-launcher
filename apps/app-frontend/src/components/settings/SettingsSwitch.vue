<script setup lang="ts">
defineProps<{ label: string; disabled?: boolean }>()
const model = defineModel<boolean>({ required: true })
</script>

<template>
	<button
		type="button"
		class="settings-switch"
		role="switch"
		:aria-checked="model"
		:aria-label="label"
		:disabled="disabled"
		@click="model = !model"
	/>
</template>

<style scoped>
.settings-switch {
	position: relative;
	flex: none;
	width: 40px;
	height: 22px;
	padding: 0;
	border: 0;
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--figma-border);
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.settings-switch::before {
	position: absolute;
	top: 4px;
	left: 4px;
	width: 14px;
	height: 14px;
	border-radius: 50%;
	background: var(--figma-muted);
	content: '';
	transition:
		transform var(--motion-slow) var(--ease-spring),
		background-color var(--motion-base);
}
.settings-switch[aria-checked='true'] {
	background: var(--figma-accent);
}
.settings-switch[aria-checked='true']::before {
	background: var(--figma-text);
	transform: translateX(18px);
}
.settings-switch:disabled {
	cursor: not-allowed;
	opacity: 0.5;
}
</style>
