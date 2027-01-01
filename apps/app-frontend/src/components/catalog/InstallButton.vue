<script setup lang="ts">
import { computed } from 'vue'
import { Check, Download, Ellipsis, LoaderCircle } from 'lucide-vue-next'
import type { InstallState } from '../../catalog/installs'
import { vTooltip } from '../../tooltip'

const props = defineProps<{
	state: InstallState
	title: string
	disabled?: boolean
	/** Adds the button that opens the choice of instance and version. */
	choice?: boolean
	/** Primary action of the page, or a row of a list. */
	look?: 'filled' | 'small'
}>()
const emit = defineEmits<{ install: []; choose: [] }>()
const label = computed(
	() =>
		({ idle: 'Установить', installing: 'Устанавливается', installed: 'Установлено' })[props.state],
)
const size = computed(() => (props.look === 'small' ? 18 : 24))
</script>

<template>
	<div class="install-button" :class="[state, look]">
		<!-- A disabled button gets no pointer events, so the hint belongs to its wrapper. -->
		<span v-tooltip="label">
			<button
				type="button"
				:disabled="disabled || state !== 'idle'"
				:aria-label="`${label}: ${title}`"
				@click="emit('install')"
			>
				<LoaderCircle
					v-if="state === 'installing'"
					class="turning"
					:size="size"
					aria-hidden="true"
				/>
				<Check v-else-if="state === 'installed'" :size="size" aria-hidden="true" />
				<Download v-else :size="size" aria-hidden="true" />
			</button>
		</span>
		<button
			v-if="choice && state === 'idle'"
			v-tooltip="'Выбрать версию и сборку'"
			type="button"
			class="install-choice"
			:disabled="disabled"
			:aria-label="`Выбрать версию и сборку: ${title}`"
			@click="emit('choose')"
		>
			<Ellipsis :size="16" aria-hidden="true" />
		</button>
	</div>
</template>

<style scoped>
.install-button {
	--install-size: 52px;
	display: grid;
	flex: none;
	gap: 4px;
	width: var(--install-size);
}
.install-button.small {
	--install-size: 36px;
}
span {
	display: block;
}
button {
	display: grid;
	place-items: center;
	width: 100%;
	height: var(--install-size);
	padding: 0;
	border: 0;
	border-radius: calc(12px * var(--ui-round, 1));
	background: color-mix(in srgb, var(--figma-accent) 24%, transparent);
	color: var(--tone-danger);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base),
		transform var(--motion-base);
}
.small button {
	border-radius: calc(8px * var(--ui-round, 1));
}
button:hover:not(:disabled),
.filled.idle span button {
	background: var(--figma-accent);
	color: #fff;
}
.filled.idle span button:hover:not(:disabled) {
	background: var(--tone-accent-hover);
}
button:active:not(:disabled) {
	transform: scale(0.96);
}
button:disabled {
	cursor: default;
}
.idle button:disabled {
	opacity: 0.5;
}
:is(.installed, .installing) button {
	background: var(--tone-sunken);
	color: var(--figma-muted);
}
.install-button .install-choice {
	height: 20px;
	border-radius: calc(8px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-muted);
}
.install-button .install-choice:hover:not(:disabled) {
	background: var(--tone-hover);
	color: var(--figma-text);
}
.turning {
	animation: install-turn 0.9s linear infinite;
}
@keyframes install-turn {
	to {
		transform: rotate(1turn);
	}
}
@media (prefers-reduced-motion: reduce) {
	.turning {
		animation: none;
	}
}
</style>
