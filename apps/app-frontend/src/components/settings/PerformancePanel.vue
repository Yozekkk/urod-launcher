<script setup lang="ts">
import { ref } from 'vue'
import AppIcon from '../AppIcon.vue'

defineProps<{ still: boolean }>()
const mode = defineModel<string>({ required: true })
const modes = [
	{
		value: 'low',
		title: 'Минимальная',
		detail:
			'Без анимаций, переходов и размытия. Лаунчер отвечает сразу и меньше нагружает компьютер.',
	},
	{
		value: 'standard',
		title: 'Стандартная',
		detail: 'Обычные плавные переходы страниц, меню и окон.',
	},
	{
		value: 'high',
		title: 'Высокая',
		detail: 'Пружинные окна, каскад карточек, элементы увеличиваются при нажатии.',
	},
] as const
const burst = ref(false)
function choose(value: string) {
	burst.value = value === 'high' && mode.value !== 'high'
	mode.value = value
}
</script>

<template>
	<div class="settings-panel">
		<div class="performance-modes" role="radiogroup" aria-label="Режим производительности">
			<label
				v-for="item in modes"
				:key="item.value"
				class="performance-mode"
				:class="{ selected: mode === item.value, burst: burst && item.value === 'high' }"
			>
				<input
					type="radio"
					name="performance"
					class="sr-only"
					:value="item.value"
					:checked="mode === item.value"
					@change="choose(item.value)"
				/>
				<span>
					<strong>{{ item.title }}</strong>
					<small>{{ item.detail }}</small>
				</span>
				<AppIcon v-if="mode === item.value" name="check" :size="16" />
			</label>
		</div>
		<p v-if="mode === 'high' && still" class="performance-note" role="status">
			Анимации сейчас выключены настройками движения во «Внешнем виде» или в системе, поэтому
			эффекты этого режима не видны.
		</p>
		<p v-else class="performance-note">
			Режим применяется сразу и меняет только эффекты интерфейса.
		</p>
	</div>
</template>

<style scoped>
.performance-modes {
	display: flex;
	flex-direction: column;
	gap: 10px;
}
.performance-mode {
	position: relative;
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 16px;
	min-height: 72px;
	padding: 13px 18px;
	border: 1.5px solid transparent;
	border-radius: calc(18px * var(--ui-round, 1));
	background: var(--tone-sunken);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		border-color var(--motion-base);
}
.performance-mode:hover {
	background: var(--tone-raised);
}
.performance-mode.selected {
	border-color: var(--figma-accent);
}
.performance-mode:has(input:focus-visible) {
	outline: 2px solid var(--figma-text);
	outline-offset: 2px;
}
.performance-mode svg {
	flex: none;
	color: var(--figma-accent);
}
strong {
	display: block;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 600;
	line-height: 1.2;
}
small {
	display: block;
	margin-top: 4px;
}
small,
.performance-note {
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
	line-height: 1.35;
}
.performance-note {
	margin: 0;
}
</style>
