<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AppIcon from '../AppIcon.vue'
import ConfirmDialog from '../ui/ConfirmDialog.vue'
import MenuIcon from '../ui/MenuIcon.vue'
import { displayError, gameApi, type Instance, type World, type WorldBackup } from '../../game-api'
import { useInstanceActions } from '../../instance-actions'
import { compareGameVersions, isReady } from '../../library-view'
import { notify } from '../../notifications'
import { fileSize } from '../../sizes'

const props = defineProps<{ instance: Instance; hasAccount: boolean }>()
const { run, play, isBusy } = useInstanceActions()
const worlds = ref<World[]>([])
const backups = ref<WorldBackup[]>([])
const loading = ref(true)
const error = ref('')
/** Folder of a world, or file of a copy, whose operation is running. */
const working = ref('')
const confirm = ref<InstanceType<typeof ConfirmDialog> | null>(null)
const modes: Record<NonNullable<World['mode']>, string> = {
	survival: 'Выживание',
	creative: 'Творческий',
	adventure: 'Приключение',
	spectator: 'Наблюдатель',
}
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'medium', timeStyle: 'short' })
const running = computed(() => props.instance.status === 'running')
const locked = computed(() => running.value || !!working.value || isBusy(props.instance.id))
// Snapshots are named by week, so only releases can be compared; the core checks again at launch.
const opensWorlds = computed(
	() =>
		!/^\d+\.\d+/.test(props.instance.game_version) ||
		compareGameVersions(props.instance.game_version, '1.20') >= 0,
)
const playHint = computed(() =>
	!opensWorlds.value
		? 'Сразу открыть мир можно в Minecraft 1.20 и новее'
		: !props.hasAccount
			? 'Сначала добавьте аккаунт Minecraft'
			: running.value
				? 'Игра уже запущена'
				: 'Играть в этом мире',
)
function details(world: World) {
	return [
		world.hardcore ? 'Хардкор' : world.mode && modes[world.mode],
		world.version,
		world.size_bytes != null && fileSize(world.size_bytes),
	]
		.filter(Boolean)
		.join(' · ')
}
async function load(quiet = false) {
	loading.value = !quiet
	error.value = ''
	try {
		;[worlds.value, backups.value] = await Promise.all([
			gameApi.worlds(props.instance.id),
			gameApi.worldBackups(props.instance.id),
		])
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		loading.value = false
	}
}
async function work(key: string, action: () => Promise<unknown>, success: string) {
	working.value = key
	try {
		await action()
		notify({ text: success })
	} catch (reason) {
		notify({ type: 'error', text: displayError(reason) })
	} finally {
		working.value = ''
		await load(true)
	}
}
const backup = (world: World) =>
	work(
		world.folder,
		() => gameApi.backupWorld(props.instance.id, world.folder),
		`Копия мира «${world.name}» создана`,
	)
async function removeWorld(world: World) {
	const confirmed = await confirm.value?.ask({
		title: 'Удалить мир?',
		text: `«${world.name}» переместится в корзину лаунчера. Копии этого мира останутся.`,
		action: 'Удалить мир',
		danger: true,
	})
	if (confirmed)
		await work(
			world.folder,
			() => gameApi.deleteWorld(props.instance.id, world.folder),
			'Мир перемещён в корзину лаунчера',
		)
}
const restore = (copy: WorldBackup) =>
	work(
		copy.file,
		() => gameApi.restoreWorld(props.instance.id, copy.file),
		'Мир восстановлен рядом с остальными',
	)
async function removeBackup(copy: WorldBackup) {
	const confirmed = await confirm.value?.ask({
		title: 'Удалить копию мира?',
		text: `Копия мира «${copy.world}» от ${dates.format(new Date(copy.created_at * 1000))} переместится в корзину лаунчера.`,
		action: 'Удалить копию',
		danger: true,
	})
	if (confirmed)
		await work(
			copy.file,
			() => gameApi.deleteWorldBackup(props.instance.id, copy.file),
			'Копия перемещена в корзину лаунчера',
		)
}
onMounted(() => load())
</script>

<template>
	<div class="figma-pack-list worlds-list" aria-label="Миры сборки">
		<template v-if="loading">
			<div v-for="index in 3" :key="index" class="figma-pack-item skeleton" aria-hidden="true">
				<span class="figma-pack-item-icon" /><i /><i />
			</div>
		</template>
		<p v-else-if="error" class="figma-pack-empty" role="alert">
			{{ error }} <button class="button subtle" @click="load()">Повторить</button>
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
			<span
				v-if="working === world.folder"
				class="spinner"
				role="status"
				aria-label="Выполняется"
			/>
			<button
				class="world-open"
				:aria-label="`Играть в мире ${world.name}`"
				:title="playHint"
				:disabled="locked || !opensWorlds || !hasAccount || !isReady(instance)"
				@click="play(instance, { world: world.folder })"
			>
				<MenuIcon name="play" :size="17" />
			</button>
			<button
				class="world-open"
				:aria-label="`Создать копию мира ${world.name}`"
				:title="running ? 'Закройте игру, чтобы копия была целой' : 'Создать резервную копию'"
				:disabled="locked"
				@click="backup(world)"
			>
				<MenuIcon name="backup" :size="17" />
			</button>
			<button
				class="world-open"
				:aria-label="`Открыть папку мира ${world.name}`"
				title="Открыть папку мира"
				@click="run(() => gameApi.openWorld(instance.id, world.folder), '', false)"
			>
				<MenuIcon name="folder" :size="17" />
			</button>
			<button
				class="world-open"
				:aria-label="`Удалить мир ${world.name}`"
				title="Удалить мир"
				:disabled="locked"
				@click="removeWorld(world)"
			>
				<MenuIcon name="trash" :size="17" />
			</button>
		</div>
		<template v-if="!loading && backups.length">
			<h3 class="pack-list-title">Резервные копии</h3>
			<div v-for="copy in backups" :key="copy.file" class="figma-pack-item">
				<span class="figma-pack-item-icon"><MenuIcon name="backup" :size="17" /></span>
				<div class="figma-pack-item-name">
					<strong>{{ copy.world }}</strong
					><small>{{ fileSize(copy.size_bytes) }}</small>
				</div>
				<div class="figma-pack-item-version">
					<span>{{ dates.format(new Date(copy.created_at * 1000)) }}</span>
				</div>
				<span v-if="working === copy.file" class="spinner" role="status" aria-label="Выполняется" />
				<button
					class="world-open"
					:aria-label="`Восстановить копию мира ${copy.world}`"
					title="Восстановить отдельным миром"
					:disabled="locked"
					@click="restore(copy)"
				>
					<MenuIcon name="restore" :size="17" />
				</button>
				<button
					class="world-open"
					:aria-label="`Удалить копию мира ${copy.world}`"
					title="Удалить копию"
					:disabled="!!working"
					@click="removeBackup(copy)"
				>
					<MenuIcon name="trash" :size="17" />
				</button>
			</div>
		</template>
		<ConfirmDialog ref="confirm" />
	</div>
</template>
