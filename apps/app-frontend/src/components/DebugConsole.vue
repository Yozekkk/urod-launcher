<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getVersion } from '@tauri-apps/api/app'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import AsciiBanner from './AsciiBanner.vue'
import AppIcon from './AppIcon.vue'

type Level = 'TRACE' | 'DEBUG' | 'INFO' | 'SUCCESS' | 'WARN' | 'ERROR' | 'FATAL'
type Event = {
	id: number
	timestamp_ms: number
	level: Level
	source: string
	code: string
	message: string
	duration_ms: number | null
}
const version = ref('2.2.0')
const events = ref<Event[]>([])
const query = ref('')
const level = ref<Level | 'ALL'>('ALL')
const autoScroll = ref(true)
const clearedBefore = ref(0)
const status = ref('')
const log = ref<HTMLElement>()
const startedAt = new Date().toLocaleString()
let timer: ReturnType<typeof setInterval> | undefined
let inFlight = false
const visible = computed(() =>
	events.value.filter(
		(event) =>
			event.id > clearedBefore.value &&
			(level.value === 'ALL' || event.level === level.value) &&
			`${event.source} ${event.code} ${event.message}`
				.toLocaleLowerCase()
				.includes(query.value.toLocaleLowerCase()),
	),
)
async function refresh() {
	if (inFlight) return
	inFlight = true
	try {
		const since = events.value[events.value.length - 1]?.id || 0
		const additions = await invoke<Event[]>('diagnostic_events', { since })
		if (additions.length) events.value = [...events.value, ...additions].slice(-500)
	} catch {
		status.value = 'Не удалось прочитать журнал диагностики'
	} finally {
		inFlight = false
	}
}
watch(visible, async () => {
	if (!autoScroll.value) return
	await nextTick()
	log.value?.scrollTo({ top: log.value.scrollHeight })
})
async function copyLogs() {
	try {
		await writeText(
			visible.value
				.map(
					(event) =>
						`${new Date(event.timestamp_ms).toISOString()} [${event.level}] ${event.source}: ${event.message}${event.duration_ms == null ? '' : ` (${event.duration_ms} ms)`}`,
				)
				.join('\n'),
		)
		status.value = 'Журнал скопирован'
	} catch {
		status.value = 'Не удалось скопировать журнал'
	}
}
async function copyReport() {
	try {
		const report = await invoke<unknown>('diagnostic_report')
		await writeText(JSON.stringify(report, null, 2))
		status.value = 'AI-Ready отчёт скопирован'
	} catch {
		status.value = 'Не удалось скопировать отчёт'
	}
}
async function exportFile(command: 'diagnostic_export' | 'diagnostic_export_logs') {
	try {
		status.value = (await invoke<string | null>(command)) || ''
	} catch (reason) {
		status.value = `Не удалось сохранить файл: ${String(reason)}`
	}
}
async function closeConsole() {
	try {
		await getCurrentWindow().close()
	} catch (reason) {
		status.value = `Не удалось закрыть консоль: ${String(reason)}`
	}
}
onMounted(() => {
	void getVersion()
		.then((value) => {
			version.value = value
		})
		.catch(() => {})
	void refresh()
	timer = setInterval(() => {
		void refresh()
	}, 700)
})
onUnmounted(() => clearInterval(timer))
</script>

<template>
	<div class="debug-console-window">
		<main class="debug-console" aria-label="Debug Console">
			<AsciiBanner :version="version" mode="Debug Console" :started-at="startedAt" />
			<header class="debug-console-header">
				<div>
					<span class="debug-console-eyebrow">URODLAUNCHER</span>
					<h2>Debug Console</h2>
				</div>
				<button class="icon-button" aria-label="Закрыть Debug Console" @click="closeConsole">
					<AppIcon name="close" :size="18" />
				</button>
			</header>
			<div class="debug-console-toolbar">
				<input
					v-model="query"
					type="search"
					aria-label="Поиск по диагностическому журналу"
					placeholder="Поиск событий"
				/>
				<select v-model="level" aria-label="Уровень журнала">
					<option>ALL</option>
					<option>TRACE</option>
					<option>DEBUG</option>
					<option>INFO</option>
					<option>SUCCESS</option>
					<option>WARN</option>
					<option>ERROR</option>
					<option>FATAL</option>
				</select>
				<label><input v-model="autoScroll" type="checkbox" /> Автопрокрутка</label>
			</div>
			<div
				ref="log"
				class="debug-console-events"
				role="log"
				aria-live="polite"
				aria-label="События лаунчера"
			>
				<p
					v-for="event in visible"
					:key="event.id"
					:class="`debug-level-${event.level.toLowerCase()}`"
				>
					<time>{{ new Date(event.timestamp_ms).toLocaleTimeString() }}</time>
					<strong>[{{ event.level }}]</strong>
					<span>{{ event.source }} · {{ event.message }}</span>
					<small v-if="event.duration_ms != null">{{ event.duration_ms }} ms</small>
				</p>
				<p v-if="!visible.length" class="debug-console-empty">Нет событий по выбранному фильтру</p>
			</div>
			<footer class="debug-console-footer">
				<button @click="clearedBefore = events[events.length - 1]?.id || clearedBefore">
					Очистить экран
				</button>
				<button @click="copyLogs">Копировать лог</button>
				<button @click="exportFile('diagnostic_export_logs')">Экспорт логов</button>
				<button @click="copyReport">Копировать AI-Ready отчёт</button>
				<button @click="exportFile('diagnostic_export')">Экспорт JSON</button>
				<span role="status">{{ status }}</span>
			</footer>
		</main>
	</div>
</template>
