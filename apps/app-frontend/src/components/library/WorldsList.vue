<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppIcon from '../AppIcon.vue'
import { displayError, gameApi, type World } from '../../game-api'
import { useInstanceActions } from '../../instance-actions'

const props = defineProps<{ instanceId: string }>()
const { run } = useInstanceActions()
const worlds = ref<World[]>([])
const loading = ref(true)
const error = ref('')
const modes: Record<NonNullable<World['mode']>, string> = {
	survival: 'Выживание',
	creative: 'Творческий',
	adventure: 'Приключение',
	spectator: 'Наблюдатель',
}
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'medium', timeStyle: 'short' })
const numbers = new Intl.NumberFormat('ru', { maximumFractionDigits: 1 })
function details(world: World) {
	return [
		world.hardcore ? 'Хардкор' : world.mode && modes[world.mode],
		world.version,
		world.size_bytes != null && `${numbers.format(world.size_bytes / 1048576)} МБ`,
	]
		.filter(Boolean)
		.join(' · ')
}
async function load() {
	loading.value = true
	error.value = ''
	try {
		worlds.value = await gameApi.worlds(props.instanceId)
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		loading.value = false
	}
}
onMounted(load)
</script>

<template>
	<div class="figma-pack-list worlds-list" aria-label="Миры сборки">
		<template v-if="loading">
			<div v-for="index in 3" :key="index" class="figma-pack-item skeleton" aria-hidden="true">
				<span class="figma-pack-item-icon" /><i /><i />
			</div>
		</template>
		<p v-else-if="error" class="figma-pack-empty" role="alert">
			{{ error }} <button class="button subtle" @click="load">Повторить</button>
		</p>
		<p v-else-if="!worlds.length" class="figma-pack-empty">
			В этой сборке ещё нет миров. Они появятся здесь после создания в игре.
		</p>
		<div v-for="world in worlds" v-else :key="world.folder" class="figma-pack-item">
			<span class="figma-pack-item-icon"
				><img v-if="world.icon" :src="world.icon" alt="" /><AppIcon v-else name="folder" :size="17"
			/></span>
			<div class="figma-pack-item-name">
				<strong>{{ world.name }}</strong
				><small>{{ world.folder }}</small>
			</div>
			<div class="figma-pack-item-version">
				<span>{{
					world.last_played ? dates.format(new Date(world.last_played * 1000)) : 'Дата неизвестна'
				}}</span
				><small>{{ details(world) }}</small>
			</div>
			<button
				class="world-open"
				:aria-label="`Открыть папку мира ${world.name}`"
				title="Открыть папку мира"
				@click="run(() => gameApi.openWorld(instanceId, world.folder), '', false)"
			>
				<AppIcon name="folder" :size="17" />
			</button>
		</div>
	</div>
</template>
