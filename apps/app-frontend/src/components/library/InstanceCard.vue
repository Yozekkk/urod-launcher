<script setup lang="ts">
import { computed } from 'vue'
import AppIcon from '../AppIcon.vue'
import InstanceIcon from '../InstanceIcon.vue'
import { loaderNames, statusLabel, type Instance } from '../../game-api'
import { useInstanceActions } from '../../instance-actions'
import { useInstanceMenu } from '../../instance-menu-host'
import { isReady, modCountLabel, playtimeLabel } from '../../library-view'
import type { OfficialUpdateStatus } from '../../models'

const props = defineProps<{
	instance: Instance
	hasAccount: boolean
	update?: OfficialUpdateStatus
}>()
const { busy, isBusy, installOrPlay } = useInstanceActions()
const menu = useInstanceMenu()
const running = computed(() => props.instance.status === 'running')
const ready = computed(() => isReady(props.instance))
const working = computed(() => isBusy(props.instance.id))
const action = computed(() =>
	running.value
		? 'Остановить'
		: ready.value
			? 'Играть'
			: props.instance.kind === 'official'
				? 'Завершить установку'
				: 'Установить',
)
/** Only states worth noticing get a badge; a ready instance stays clean, as in the mockup. */
const badge = computed(() => {
	if (working.value) return { text: 'Выполняется…', tone: 'busy' }
	if (running.value) return { text: 'Запущена', tone: 'running' }
	if (props.update?.phase === 'available' && ready.value)
		return { text: 'Обновление', tone: 'update' }
	if (!ready.value)
		return {
			text: props.instance.status === 'error' ? 'Проверить' : 'Не установлена',
			tone: 'attention',
		}
	return null
})
const dates = new Intl.DateTimeFormat('ru', { day: 'numeric', month: 'short', year: 'numeric' })
const playtime = computed(() => playtimeLabel(props.instance.played_ms))
const hint = computed(() => {
	const played = props.instance.last_played
		? `последний запуск ${dates.format(new Date(props.instance.last_played * 1000))}`
		: 'ещё не запускалась'
	return `${props.instance.name} — ${statusLabel(props.instance.status).toLocaleLowerCase('ru')}, ${played}${
		playtime.value ? `, в игре ${playtime.value}` : ''
	}${props.instance.notes ? `\n${props.instance.notes}` : ''}`
})
</script>

<template>
	<article
		class="instance-card"
		:class="{ running, working }"
		@contextmenu="menu.open($event, instance)"
	>
		<a :href="`#/library/${instance.id}`" class="instance-card-link" :title="hint">
			<div class="instance-cover">
				<InstanceIcon :src="instance.icon" cover />
			</div>
			<h2>
				<svg
					v-if="instance.favorite"
					class="instance-favorite"
					viewBox="0 0 24 24"
					role="img"
					aria-label="В избранном"
				>
					<path
						d="m12 2.6 2.9 6 6.5.9-4.7 4.6 1.1 6.5L12 17.5l-5.8 3.1 1.1-6.5L2.6 9.5l6.5-.9Z"
					/></svg
				>{{ instance.name }}
			</h2>
			<p>
				<span class="instance-version"
					>{{ loaderNames[instance.loader] }} {{ instance.game_version }}</span
				><span v-if="instance.mod_count" class="instance-mod-count">{{
					modCountLabel(instance.mod_count)
				}}</span
				><span v-if="playtime" class="instance-playtime">{{ playtime }}</span>
			</p>
		</a>
		<span v-if="badge" class="instance-badge" :class="badge.tone">{{ badge.text }}</span>
		<span
			v-else-if="instance.kind === 'official'"
			class="instance-badge official"
			title="Сборка сообщества"
			><AppIcon name="check" :size="11"
		/></span>
		<button
			class="instance-play"
			:class="{ stop: running }"
			:aria-label="`${action}: ${instance.name}`"
			:title="ready && !running && !hasAccount ? 'Сначала добавьте аккаунт Minecraft' : action"
			:disabled="busy || working || (ready && !running && !hasAccount)"
			@click="installOrPlay(instance)"
		>
			<span v-if="working" class="spinner" />
			<svg v-else width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
				<rect v-if="running" x="6" y="6" width="12" height="12" rx="2" />
				<path
					v-else-if="ready"
					d="M8 5.2v13.6a1 1 0 0 0 1.5.86l11-6.8a1 1 0 0 0 0-1.72l-11-6.8A1 1 0 0 0 8 5.2Z"
				/>
				<path
					v-else
					d="M11 4h2v8.2l3.3-3.3 1.4 1.4L12 16l-5.7-5.7 1.4-1.4 3.3 3.3V4ZM5 18h14v2H5z"
				/>
			</svg>
		</button>
		<button
			class="instance-more"
			:aria-label="`Действия: ${instance.name}`"
			aria-haspopup="menu"
			@click="menu.open($event, instance, $event.currentTarget as HTMLElement)"
		>
			⋯
		</button>
	</article>
</template>
