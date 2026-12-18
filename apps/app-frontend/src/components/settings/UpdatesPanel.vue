<script setup lang="ts">
import { computed } from 'vue'
import { formatUpdateBytes, type useLauncherUpdates } from '../../launcher-updates'
import type { Settings } from '../../models'
import { renderProjectMarkdown } from '../../project-markdown'
import AppIcon from '../AppIcon.vue'
import SelectMenu from '../ui/SelectMenu.vue'
import SettingRow from './SettingRow.vue'
import SettingsSwitch from './SettingsSwitch.vue'

const props = defineProps<{
	updates: ReturnType<typeof useLauncherUpdates>
	savedChannel: Settings['release_channel']
	version: string
	online: boolean
	changed: boolean
}>()
const settings = defineModel<Settings>({ required: true })
const channels = [
	{ value: 'stable', label: 'Stable · стабильный' },
	{ value: 'beta', label: 'Beta · предварительный' },
] as const
const phase = computed(() => props.updates.phase.value)
const progress = computed(() => props.updates.progress.value)
const candidate = computed(() => props.updates.candidate.value)
const notes = computed(() => renderProjectMarkdown(candidate.value?.notes || ''))
const working = computed(() => ['downloading', 'installing', 'restarting'].includes(phase.value))
const workTitle = computed(() =>
	phase.value === 'downloading'
		? 'Загрузка обновления'
		: phase.value === 'installing'
			? 'Установка обновления'
			: 'Перезапуск лаунчера',
)
</script>

<template>
	<div class="settings-panel">
		<SettingRow
			title="Автоматическая проверка"
			detail="Искать обновления при запуске. Установка начнётся только после подтверждения."
		>
			<SettingsSwitch v-model="settings.auto_updates" label="Автоматическая проверка обновлений" />
		</SettingRow>
		<SettingRow
			title="Канал версий"
			detail="Stable не получает Beta автоматически. Сохраните выбор перед проверкой."
		>
			<SelectMenu v-model="settings.release_channel" label="Канал версий" :options="channels" />
		</SettingRow>
		<SettingRow
			:title="`Текущая версия — ${version}`"
			:detail="`Канал: ${savedChannel === 'beta' ? 'Beta' : 'Stable'}`"
		>
			<button
				class="settings-button"
				:disabled="!online || changed || working || phase === 'checking'"
				@click="updates.check(savedChannel)"
			>
				<AppIcon name="refresh" :class="{ spinning: phase === 'checking' }" :size="14" />{{
					phase === 'checking' ? 'Проверяем…' : 'Проверить обновления'
				}}
			</button>
		</SettingRow>
		<div v-if="changed || phase !== 'idle'" class="updates-state" aria-live="polite">
			<p v-if="changed">Сохраните настройки, чтобы применить выбранный канал обновлений.</p>
			<p v-if="phase === 'current'">Установлена последняя доступная версия.</p>
			<template v-else-if="phase === 'available'">
				<strong>Доступно обновление {{ candidate?.version }}</strong>
				<p>
					Размер: {{ formatUpdateBytes(candidate?.size_bytes) }} · Подпись будет проверена перед
					установкой.
				</p>
				<details v-if="candidate?.notes">
					<summary>Что нового</summary>
					<!-- Release notes pass through the existing tag allowlist and DOMPurify. -->
					<!-- eslint-disable-next-line vue/no-v-html -->
					<div class="project-markdown" v-html="notes" />
				</details>
				<div class="updates-actions">
					<button class="settings-button primary" @click="updates.install()">Обновить</button>
					<button class="settings-button" @click="updates.later()">Позже</button>
				</div>
			</template>
			<template v-else-if="working">
				<strong>{{ workTitle }}</strong>
				<progress
					v-if="progress?.total_bytes"
					:max="progress.total_bytes"
					:value="progress.downloaded_bytes"
				/>
				<p v-if="phase === 'downloading'">
					{{ formatUpdateBytes(progress?.downloaded_bytes) }} /
					{{ formatUpdateBytes(progress?.total_bytes) }}
					<span v-if="progress?.bytes_per_second">
						· {{ formatUpdateBytes(progress.bytes_per_second) }}/с</span
					>
				</p>
				<p v-else>{{ progress?.message || 'Пожалуйста, подождите…' }}</p>
			</template>
			<p v-else-if="phase === 'error'" class="updates-error" role="alert">
				{{ updates.error.value }}
			</p>
		</div>
	</div>
</template>

<style scoped>
.updates-state {
	padding: 14px 16px;
	border-radius: calc(14px * var(--ui-round, 1));
	background: var(--tone-sunken);
	font-size: calc(13px * var(--ui-text, 1));
}
.updates-state p {
	margin: 4px 0 0;
	color: var(--figma-muted);
}
.updates-state p:first-child {
	margin-top: 0;
}
.updates-state .updates-error {
	color: var(--tone-danger);
}
.updates-state summary {
	margin-top: 10px;
	cursor: pointer;
}
.updates-state progress {
	width: 100%;
	height: 5px;
	margin-top: 10px;
	accent-color: var(--figma-accent);
}
.updates-actions {
	display: flex;
	gap: 8px;
	margin-top: 12px;
}
.spinning {
	animation: spin 0.9s linear infinite;
}
</style>
