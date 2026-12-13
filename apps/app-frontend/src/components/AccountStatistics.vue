<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '../ipc-diagnostics.ts'
const props = defineProps<{ account: string; nickname: string }>()
type Statistics = {
	elapsed_ms: number
	launches: number
	last_started: number | null
	last_session_ms: number | null
	instances: { instance: string; name: string; elapsed_ms: number; launches: number }[]
}
const data = ref<Statistics | null>(null)
const error = ref('')
let stopped = false
let timer: ReturnType<typeof setTimeout> | undefined
const duration = (ms: number) =>
	`${Math.floor(ms / 3600000)} ч ${Math.floor(ms / 60000) % 60} мин ${Math.floor(ms / 1000) % 60} с`
async function refresh() {
	try {
		data.value = await invoke<Statistics>('account_statistics', { account: props.account })
		error.value = ''
	} catch (reason) {
		error.value = String(reason)
	} finally {
		if (!stopped) timer = setTimeout(refresh, 10000)
	}
}
onMounted(refresh)
onUnmounted(() => {
	stopped = true
	clearTimeout(timer)
})
</script>
<template>
	<section class="page account-statistics">
		<h1>Статистика · {{ nickname }}</h1>
		<p v-if="error" role="alert">{{ error }}</p>
		<template v-if="data">
			<dl>
				<dt>Общее игровое время</dt>
				<dd>{{ duration(data.elapsed_ms) }}</dd>
				<dt>Запусков Minecraft</dt>
				<dd>{{ data.launches }}</dd>
				<dt>Последняя сессия</dt>
				<dd>{{ data.last_session_ms === null ? 'Пока нет' : duration(data.last_session_ms) }}</dd>
				<dt>Последний запуск</dt>
				<dd>
					{{
						data.last_started === null
							? 'Пока нет'
							: new Date(data.last_started * 1000).toLocaleString()
					}}
				</dd>
				<dt>Самая используемая сборка</dt>
				<dd>{{ data.instances[0]?.name || 'Пока нет' }}</dd>
			</dl>
			<h2>Время по сборкам</h2>
			<ul>
				<li v-for="item in data.instances" :key="item.instance">
					{{ item.name }} — {{ duration(item.elapsed_ms) }} · {{ item.launches }} запусков
				</li>
			</ul>
			<p>
				Учитывается только наблюдаемое время процесса Minecraft. Старые незаписанные сессии не
				восстанавливаются.
			</p>
		</template>
		<p v-else-if="!error">Загрузка статистики…</p>
	</section>
</template>
<style scoped>
dl {
	display: grid;
	grid-template-columns: minmax(180px, 1fr) 2fr;
	gap: 14px;
}
dt,
p {
	color: #848488;
}
dd {
	margin: 0;
	color: #e7e7e7;
}
li {
	margin-block: 12px;
}
</style>
