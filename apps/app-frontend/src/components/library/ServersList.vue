<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import AppIcon from '../AppIcon.vue'
import ConfirmDialog from '../ui/ConfirmDialog.vue'
import MenuIcon from '../ui/MenuIcon.vue'
import {
	displayError,
	gameApi,
	type Instance,
	type Server,
	type ServerStatus,
} from '../../game-api'
import { useInstanceActions } from '../../instance-actions'
import { isReady } from '../../library-view'

const props = defineProps<{ instance: Instance; hasAccount: boolean }>()
const { play, isBusy } = useInstanceActions()
const servers = ref<Server[]>([])
const statuses = ref<Record<string, ServerStatus | 'checking' | 'offline'>>({})
const loading = ref(true)
const saving = ref(false)
const error = ref('')
const name = ref('')
const address = ref('')
const confirm = ref<InstanceType<typeof ConfirmDialog> | null>(null)
let mounted = true
// The game rewrites its server list on exit, so a change made during play would be lost.
const locked = computed(
	() => props.instance.status === 'running' || saving.value || isBusy(props.instance.id),
)
function describe(server: Server) {
	const status = statuses.value[server.address]
	if (!status || status === 'checking') return { text: 'Проверяем сервер…', detail: '' }
	if (status === 'offline') return { text: 'Сервер не ответил', detail: '' }
	return {
		text:
			status.online === null
				? 'В сети'
				: `Игроков: ${status.online}${status.max === null ? '' : ` из ${status.max}`}`,
		detail: [status.version, `${status.latency_ms} мс`, status.motd].filter(Boolean).join(' · '),
	}
}
async function ping() {
	const addresses = [...new Set(servers.value.map((server) => server.address))]
	statuses.value = Object.fromEntries(addresses.map((item) => [item, 'checking']))
	const queue = [...addresses]
	// A long list must not open dozens of connections at once.
	const worker = async () => {
		for (let next = queue.shift(); next && mounted; next = queue.shift()) {
			const target = next
			const status = await gameApi.pingServer(target).catch(() => 'offline' as const)
			if (mounted) statuses.value = { ...statuses.value, [target]: status }
		}
	}
	await Promise.all(Array.from({ length: 4 }, worker))
}
async function load() {
	loading.value = true
	error.value = ''
	try {
		servers.value = await gameApi.servers(props.instance.id)
		void ping()
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		loading.value = false
	}
}
async function change(action: () => Promise<Server[]>) {
	saving.value = true
	error.value = ''
	try {
		servers.value = await action()
		void ping()
		return true
	} catch (reason) {
		error.value = displayError(reason)
		return false
	} finally {
		saving.value = false
	}
}
async function add() {
	const target = address.value.trim()
	if (!target) return
	if (
		await change(() => gameApi.addServer(props.instance.id, name.value.trim() || target, target))
	) {
		name.value = ''
		address.value = ''
	}
}
async function remove(server: Server) {
	const confirmed = await confirm.value?.ask({
		title: 'Убрать сервер?',
		text: `«${server.name}» (${server.address}) исчезнет из списка серверов этой сборки.`,
		action: 'Убрать',
		danger: true,
	})
	if (confirmed) await change(() => gameApi.removeServer(props.instance.id, server))
}
onMounted(load)
onUnmounted(() => (mounted = false))
</script>

<template>
	<form class="server-form" @submit.prevent="add">
		<input v-model="name" maxlength="80" aria-label="Название сервера" placeholder="Название" />
		<input
			v-model="address"
			maxlength="255"
			spellcheck="false"
			autocomplete="off"
			aria-label="Адрес сервера"
			placeholder="Адрес, например play.example.net"
			required
		/>
		<button :disabled="locked || !address.trim()">Добавить</button>
		<button
			type="button"
			class="world-open"
			aria-label="Проверить серверы ещё раз"
			title="Проверить серверы ещё раз"
			:disabled="!servers.length"
			@click="ping"
		>
			<AppIcon name="refresh" :size="16" />
		</button>
	</form>
	<p v-if="instance.status === 'running'" class="pack-list-hint">
		Пока игра запущена, список менять нельзя: Minecraft перезапишет его при выходе.
	</p>
	<p v-if="error" class="pack-list-hint" role="alert">
		{{ error }} <button class="button subtle" @click="load">Повторить</button>
	</p>
	<div class="figma-pack-list" aria-label="Серверы сборки">
		<template v-if="loading">
			<div v-for="index in 2" :key="index" class="figma-pack-item skeleton" aria-hidden="true">
				<span class="figma-pack-item-icon" /><i /><i />
			</div>
		</template>
		<p v-else-if="!servers.length && !error" class="figma-pack-empty">
			Список серверов пуст. Добавленный сервер появится и в меню самой игры.
		</p>
		<div v-for="server in servers" v-else :key="server.index" class="figma-pack-item">
			<span class="figma-pack-item-icon"
				><img v-if="server.icon" :src="server.icon" alt="" /><MenuIcon
					v-else
					name="server"
					:size="17"
			/></span>
			<div class="figma-pack-item-name">
				<strong>{{ server.name }}</strong
				><small>{{ server.address }}</small>
			</div>
			<div class="figma-pack-item-version" :title="describe(server).detail">
				<span>{{ describe(server).text }}</span
				><small>{{ describe(server).detail }}</small>
			</div>
			<button
				class="world-open"
				:aria-label="`Играть на сервере ${server.name}`"
				:title="hasAccount ? 'Запустить игру и войти на сервер' : 'Сначала добавьте аккаунт'"
				:disabled="locked || !hasAccount || !isReady(instance)"
				@click="play(instance, { server: server.address })"
			>
				<MenuIcon name="play" :size="17" />
			</button>
			<button
				class="world-open"
				:aria-label="`Убрать сервер ${server.name}`"
				title="Убрать из списка"
				:disabled="locked"
				@click="remove(server)"
			>
				<MenuIcon name="trash" :size="17" />
			</button>
		</div>
	</div>
	<ConfirmDialog ref="confirm" />
</template>
