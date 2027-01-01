<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import ConfirmDialog from '../ui/ConfirmDialog.vue'
import SettingRow from './SettingRow.vue'
import { displayError, gameApi, type StorageUsage } from '../../game-api'
import { notify } from '../../notifications'
import { fileSize } from '../../sizes'

const usage = ref<StorageUsage | null>(null)
const loading = ref(false)
const error = ref('')
const confirm = ref<InstanceType<typeof ConfirmDialog> | null>(null)
const names: { key: keyof StorageUsage; label: string }[] = [
	{ key: 'instances', label: 'Сборки' },
	{ key: 'minecraft', label: 'Файлы Minecraft' },
	{ key: 'java', label: 'Java' },
	{ key: 'backups', label: 'Копии миров и базы' },
	{ key: 'history', label: 'Прежние версии сборок' },
	{ key: 'trash', label: 'Корзина лаунчера' },
	{ key: 'logs', label: 'Журналы лаунчера' },
]
const total = computed(() =>
	usage.value ? names.reduce((sum, item) => sum + usage.value![item.key], 0) : 0,
)
async function load() {
	loading.value = true
	error.value = ''
	try {
		usage.value = await gameApi.storageUsage()
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		loading.value = false
	}
}
async function clean(action: () => Promise<void>, success: string) {
	loading.value = true
	try {
		await action()
		notify({ text: success })
	} catch (reason) {
		notify({ type: 'error', text: displayError(reason) })
	}
	await load()
}
async function emptyTrash() {
	const confirmed = await confirm.value?.ask({
		title: 'Очистить корзину лаунчера?',
		text: `Удалённые сборки, миры и копии (${fileSize(usage.value?.trash || 0)}) сотрутся с диска. Вернуть их будет нельзя.`,
		action: 'Стереть навсегда',
		danger: true,
	})
	if (confirmed) await clean(gameApi.emptyTrash, 'Корзина лаунчера очищена')
}
onMounted(load)
</script>

<template>
	<SettingRow
		stacked
		title="Место на диске"
		:detail="usage ? `Всего ${fileSize(total)}.` : 'Считаем размер файлов лаунчера…'"
	>
		<div class="storage">
			<p v-if="error" role="alert">
				{{ error }} <button class="settings-button" @click="load">Повторить</button>
			</p>
			<dl v-if="usage">
				<div v-for="item in names" :key="item.key">
					<dt>{{ item.label }}</dt>
					<dd>{{ fileSize(usage[item.key]) }}</dd>
					<span
						class="storage-bar"
						:style="{ width: `${total ? (usage[item.key] / total) * 100 : 0}%` }"
						aria-hidden="true"
					/>
				</div>
			</dl>
			<div class="storage-actions">
				<button class="settings-button" :disabled="loading || !usage?.trash" @click="emptyTrash">
					Очистить корзину
				</button>
				<button
					class="settings-button"
					:disabled="loading || !usage?.logs"
					@click="clean(gameApi.clearLogs, 'Старые журналы удалены')"
				>
					Удалить старые журналы
				</button>
				<button class="settings-button" :disabled="loading" @click="load">
					{{ loading ? 'Считаем…' : 'Пересчитать' }}
				</button>
			</div>
		</div>
		<ConfirmDialog ref="confirm" />
	</SettingRow>
</template>

<style scoped>
.storage {
	padding: 14px 18px;
	border-radius: calc(18px * var(--ui-round, 1));
	background: var(--tone-sunken);
	font-size: calc(13px * var(--ui-text, 1));
}
dl {
	margin: 0;
}
dl > div {
	display: grid;
	grid-template-columns: minmax(0, 1fr) auto;
	padding: 4px 0;
}
dd {
	margin: 0;
	color: var(--figma-muted);
	font-variant-numeric: tabular-nums;
}
.storage-bar {
	grid-column: 1 / -1;
	height: 3px;
	min-width: 2px;
	margin-top: 4px;
	border-radius: 2px;
	background: var(--figma-accent);
}
.storage-actions {
	display: flex;
	flex-wrap: wrap;
	gap: 8px;
	margin-top: 12px;
}
p {
	margin: 0 0 10px;
}
</style>
