<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import AsciiBanner from '../AsciiBanner.vue'
import ConfirmDialog from '../ui/ConfirmDialog.vue'
import MenuIcon from '../ui/MenuIcon.vue'
import { displayError, gameApi } from '../../game-api'
import type { GameOperations } from '../../game-operations'
import { analyzeLog } from '../../log-analysis'
import { notify } from '../../notifications'
import { operationMessage } from '../../operation-labels'

const props = defineProps<{
	instanceId: string
	operations: GameOperations
	version: string
}>()
const emit = defineEmits<{ close: [] }>()
type Level = 'errors' | 'warnings' | 'information'
const filters = [
	['all', 'Всё'],
	['errors', 'Ошибки'],
	['warnings', 'Предупреждения'],
	['information', 'Информация'],
] as const
const search = ref('')
const filter = ref<'all' | Level>('all')
const lines = shallowRef<string[]>([])
const error = ref('')
const sharing = ref(false)
const link = ref('')
const confirm = ref<InstanceType<typeof ConfirmDialog> | null>(null)
let previous = ''
let request = 0
let timer: ReturnType<typeof setInterval> | undefined

async function refresh() {
	const current = ++request
	try {
		const text = await gameApi.gameLogTail(props.instanceId)
		if (current !== request) return
		// The log is read every few seconds; an unchanged one must not redraw its 200 lines.
		if (text !== previous) {
			previous = text
			lines.value = text.split(/\r?\n/).filter(Boolean).slice(-200)
		}
		error.value = ''
	} catch (reason) {
		if (current === request) error.value = displayError(reason)
	}
}
const hints = computed(() => analyzeLog(lines.value))
const visible = computed(() => {
	const operationLines = props.operations.active.value
		.filter((job) => job.instance_id === props.instanceId)
		.map((job) => ({
			text: operationMessage(job),
			level: (job.error ? 'errors' : 'information') as Level,
		}))
	const gameLines = lines.value.map((line) => ({
		text: line,
		level: (/\b(?:ERROR|FATAL)\b/i.test(line)
			? 'errors'
			: /\bWARN(?:ING)?\b/i.test(line)
				? 'warnings'
				: 'information') as Level,
	}))
	const query = search.value.toLocaleLowerCase()
	return [...operationLines, ...gameLines].filter(
		(line) =>
			(filter.value === 'all' || line.level === filter.value) &&
			line.text.toLocaleLowerCase().includes(query),
	)
})
async function copy(text: string, success: string) {
	try {
		await writeText(text)
		notify({ text: success })
	} catch {
		notify({ type: 'error', text: 'Не удалось скопировать' })
	}
}
async function share() {
	const confirmed = await confirm.value?.ask({
		title: 'Отправить журнал на mclo.gs?',
		text: 'Последний журнал игры откроется всем, у кого есть ссылка. Лаунчер скроет ники, токены и имя пользователя компьютера, но названия модов и адреса серверов останутся.',
		action: 'Отправить и скопировать ссылку',
	})
	if (!confirmed) return
	sharing.value = true
	try {
		link.value = await gameApi.shareLog(props.instanceId)
		await copy(link.value, 'Ссылка на журнал скопирована')
	} catch (reason) {
		notify({ type: 'error', text: displayError(reason) })
	} finally {
		sharing.value = false
	}
}
onMounted(() => {
	void refresh()
	timer = setInterval(() => void refresh(), 3000)
})
onUnmounted(() => {
	request++
	clearInterval(timer)
})
</script>

<template>
	<div class="figma-pack-log-controls">
		<input v-model="search" type="search" aria-label="Поиск по журналу" placeholder="Поиск" />
		<button
			class="pack-log-action"
			aria-label="Скопировать показанные строки"
			title="Скопировать показанные строки"
			:disabled="!visible.length"
			@click="copy(visible.map((line) => line.text).join('\n'), 'Строки журнала скопированы')"
		>
			<MenuIcon name="copy" :size="14" />
		</button>
		<button
			class="pack-log-action"
			aria-label="Поделиться журналом"
			title="Отправить журнал на mclo.gs и получить ссылку"
			:disabled="sharing || !lines.length"
			@click="share"
		>
			<span v-if="sharing" class="spinner" /><MenuIcon v-else name="share" :size="14" />
		</button>
		<button class="pack-log-close" aria-label="Закрыть журнал" @click="emit('close')">
			Закрыть
		</button>
	</div>
	<div class="figma-pack-log-filters">
		<button
			v-for="entry in filters"
			:key="entry[0]"
			:class="{ selected: filter === entry[0] }"
			:aria-pressed="filter === entry[0]"
			@click="filter = entry[0]"
		>
			{{ entry[1] }}
		</button>
	</div>
	<p v-if="link" class="pack-log-link">{{ link }}</p>
	<div v-if="hints.length" class="pack-log-hints" role="status">
		<div v-for="hint in hints" :key="hint.id">
			<strong>{{ hint.title }}</strong>
			<p>{{ hint.advice }}</p>
		</div>
	</div>
	<div class="figma-pack-log-lines" role="log" aria-label="Журнал сборки">
		<AsciiBanner :version="version" mode="Minecraft" />
		<p v-if="error" role="alert">{{ error }}</p>
		<p v-for="(line, index) in visible" :key="index" :class="line.level">&gt; {{ line.text }}</p>
		<p v-if="!error && !visible.length">&gt;_консоль</p>
	</div>
	<ConfirmDialog ref="confirm" />
</template>
