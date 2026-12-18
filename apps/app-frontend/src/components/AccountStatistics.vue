<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '../ipc-diagnostics.ts'
import { library } from '../library-store'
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
// Sessions remember the name at launch; an instance renamed since then shows its current one.
const instanceName = (item: { instance: string; name: string }) =>
	library.instances.value.find(({ id }) => id === item.instance)?.name || item.name
const longest = computed(() =>
	Math.max(1, ...(data.value?.instances.map((item) => item.elapsed_ms) || [])),
)
</script>
<template>
	<section class="account-statistics">
		<h1>
			Статистика<small>{{ nickname }}</small>
		</h1>
		<p v-if="error" class="statistics-error" role="alert">{{ error }}</p>
		<template v-if="data">
			<dl>
				<div class="wide">
					<dt>Общее игровое время</dt>
					<dd>{{ duration(data.elapsed_ms) }}</dd>
				</div>
				<div>
					<dt>Запусков Minecraft</dt>
					<dd>{{ data.launches }}</dd>
				</div>
				<div>
					<dt>Последняя сессия</dt>
					<dd>{{ data.last_session_ms === null ? 'Пока нет' : duration(data.last_session_ms) }}</dd>
				</div>
				<div>
					<dt>Последний запуск</dt>
					<dd>
						{{
							data.last_started === null
								? 'Пока нет'
								: new Date(data.last_started * 1000).toLocaleString('ru')
						}}
					</dd>
				</div>
				<div>
					<dt>Самая используемая сборка</dt>
					<dd>{{ data.instances[0] ? instanceName(data.instances[0]) : 'Пока нет' }}</dd>
				</div>
			</dl>
			<template v-if="data.instances.length">
				<h2>Время по сборкам</h2>
				<ul>
					<li v-for="item in data.instances" :key="item.instance">
						<span
							><strong>{{ instanceName(item) }}</strong
							><small>{{ duration(item.elapsed_ms) }} · запусков: {{ item.launches }}</small></span
						>
						<i :style="{ transform: `scaleX(${item.elapsed_ms / longest})` }" />
					</li>
				</ul>
			</template>
			<p class="statistics-note">
				Учитывается только наблюдаемое время процесса Minecraft. Старые незаписанные сессии не
				восстанавливаются.
			</p>
		</template>
		<dl v-else-if="!error" class="loading" aria-label="Загрузка статистики">
			<div class="wide" />
			<div />
			<div />
			<div />
			<div />
		</dl>
	</section>
</template>
<style scoped>
.account-statistics {
	padding: 31px 35px 36px 38px;
}
h1 {
	margin: 0 0 22px;
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 500;
	line-height: 26px;
}
h1 small {
	margin-left: 10px;
	color: var(--figma-accent);
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 400;
}
h2 {
	margin: 26px 0 12px;
	font-size: calc(15px * var(--ui-text, 1));
	font-weight: 500;
}
dl {
	display: grid;
	grid-template-columns: repeat(2, minmax(0, 1fr));
	gap: 10px;
	margin: 0;
}
dl > div {
	min-height: 74px;
	padding: 14px 18px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
}
dl > .wide {
	grid-column: 1 / -1;
}
dl.loading > div {
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
dt {
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
dd {
	margin: 6px 0 0;
	overflow: hidden;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 500;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.wide dd {
	font-size: calc(24px * var(--ui-text, 1));
}
ul {
	display: grid;
	gap: 8px;
	margin: 0;
	padding: 0;
	list-style: none;
}
li {
	padding: 11px 16px 12px;
	border-radius: calc(14px * var(--ui-round, 1));
	background: var(--figma-control);
	font-size: calc(12px * var(--ui-text, 1));
}
li span {
	display: flex;
	justify-content: space-between;
	gap: 14px;
}
li strong {
	overflow: hidden;
	font-weight: 500;
	text-overflow: ellipsis;
	white-space: nowrap;
}
li small {
	flex: none;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
li i {
	display: block;
	height: 4px;
	margin-top: 9px;
	border-radius: 2px;
	background: var(--figma-accent);
	transform-origin: left;
	transition: transform var(--motion-slow) var(--ease-out-expo);
}
.statistics-note {
	margin: 18px 0 0;
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
}
.statistics-error {
	color: var(--tone-danger);
	font-size: calc(12px * var(--ui-text, 1));
}
</style>
