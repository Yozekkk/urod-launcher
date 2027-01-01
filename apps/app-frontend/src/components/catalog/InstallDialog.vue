<!--
	Choice of the instance for a project: existing instances with one button each, or a new one.
	The flow follows Modrinth's
	packages/ui/src/layouts/shared/content-tab/components/modals/ContentInstallModal.vue
	(Copyright Rinth, Inc. and contributors, GPL-3.0-only). Rewritten for UrodLauncher in December 2026.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Eye, EyeOff, Search } from 'lucide-vue-next'
import {
	displayError,
	gameApi,
	loaderNames,
	type ContentKind,
	type GameVersion,
	type Instance,
	type Loader,
	type ProjectVersion,
} from '../../game-api'
import type { GameOperations } from '../../game-operations'
import { bestVersion, onChannel, type CatalogInstalls, type Channel } from '../../catalog/installs'
import { library } from '../../library-store'
import type { Settings } from '../../models'
import { notify } from '../../notifications'
import { vTooltip } from '../../tooltip'
import AppIcon from '../AppIcon.vue'
import InstanceIcon from '../InstanceIcon.vue'
import InstallButton from './InstallButton.vue'

export type InstallTarget = {
	id: string
	title: string
	icon: string | null
	author?: string
	kind: ContentKind
}
const props = defineProps<{
	installs: CatalogInstalls
	operations: GameOperations
	settings: Settings
	channel: Channel
	gameVersions: GameVersion[]
}>()
const dialog = ref<HTMLDialogElement | null>(null)
const project = ref<InstallTarget | null>(null)
const versions = ref<ProjectVersion[]>([])
const loading = ref(false)
const busy = ref(false)
const error = ref('')
const tab = ref<'existing' | 'new'>('existing')
const query = ref('')
const hideUnavailable = ref(false)
/** Id of the version, or an empty string for the newest compatible one. */
const chosen = ref('')
const name = ref('')
const loader = ref<Loader>('fabric')
const gameVersion = ref('')
let generation = 0

const isModpack = computed(() => project.value?.kind === 'modpack')
const available = computed(() => onChannel(versions.value, props.channel))
const candidates = computed(() =>
	chosen.value ? available.value.filter((item) => item.id === chosen.value) : available.value,
)
const rows = computed(() => {
	const target = project.value
	if (!target) return []
	const text = query.value.trim().toLocaleLowerCase()
	const order = { ready: 0, installed: 1, busy: 2, incompatible: 3 }
	return library.instances.value
		.filter((instance) => instance.name.toLocaleLowerCase().includes(text))
		.map((instance) => {
			const state = props.installs.state(instance.id, target.id)
			const fits = !!bestVersion(candidates.value, instance, target.kind, props.channel)
			const status =
				state === 'installed'
					? 'installed'
					: !fits
						? 'incompatible'
						: ['running', 'installing'].includes(instance.status) && state === 'idle'
							? 'busy'
							: 'ready'
			return { instance, state, status: status as keyof typeof order }
		})
		.sort(
			(a, b) =>
				order[a.status] - order[b.status] || a.instance.name.localeCompare(b.instance.name, 'ru'),
		)
})
const visible = computed(() =>
	rows.value.filter((row) => !hideUnavailable.value || row.status === 'ready'),
)
const compatible = computed(() => rows.value.filter((row) => row.status !== 'incompatible').length)
const plural = new Intl.PluralRules('ru')
const compatibleText = computed(() => {
	const word = { one: 'совместимая сборка', few: 'совместимые сборки' }[
		plural.select(compatible.value) as 'one' | 'few'
	]
	return `${compatible.value} ${word || 'совместимых сборок'}`
})
const loaders = computed(() =>
	(Object.keys(loaderNames) as Loader[]).filter((item) =>
		project.value?.kind === 'mod'
			? candidates.value.some((version) => version.loaders.includes(item))
			: true,
	),
)
const newVersions = computed(() =>
	props.gameVersions.filter(({ id }) =>
		candidates.value.some(
			(version) =>
				version.game_versions.includes(id) &&
				(project.value?.kind !== 'mod' || version.loaders.includes(loader.value)),
		),
	),
)
watch(loaders, (list) => {
	if (list.length && !list.includes(loader.value)) loader.value = list[0]
})
watch(newVersions, (list) => {
	if (!list.some((item) => item.id === gameVersion.value))
		gameVersion.value = list.find((item) => item.type === 'release')?.id || list[0]?.id || ''
})

async function open(target: InstallTarget) {
	const request = ++generation
	project.value = target
	versions.value = []
	error.value = ''
	query.value = ''
	chosen.value = ''
	hideUnavailable.value = false
	tab.value = 'existing'
	name.value = target.title.slice(0, 80)
	loading.value = true
	if (!dialog.value?.open) dialog.value?.showModal()
	try {
		const [next] = await Promise.all([gameApi.versions(target.id), library.refresh(true)])
		if (target.kind !== 'modpack')
			await Promise.all(
				library.instances.value.map((instance) => props.installs.refresh(instance.id)),
			)
		if (request !== generation) return
		versions.value = next
		if (target.kind === 'modpack') chosen.value = available.value[0]?.id || ''
		else if (!library.instances.value.length) tab.value = 'new'
	} catch (reason) {
		if (request === generation) error.value = displayError(reason)
	} finally {
		if (request === generation) loading.value = false
	}
}
async function installInto(instance: Instance) {
	const target = project.value
	if (!target) return
	error.value = ''
	try {
		await props.installs.install(instance.id, target.id, target.kind, async () =>
			bestVersion(candidates.value, instance, target.kind, props.channel),
		)
	} catch (reason) {
		error.value = displayError(reason)
	}
}
async function installModpack() {
	const target = project.value
	if (!target || !chosen.value) return
	busy.value = true
	error.value = ''
	try {
		const job = await gameApi.installModpack(
			target.id,
			chosen.value,
			name.value.trim() || target.title,
		)
		dialog.value?.close()
		notify({ type: 'info', text: `Устанавливаем модпак «${target.title}»` })
		await props.operations.track(job)
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		busy.value = false
	}
}
async function createAndInstall() {
	const target = project.value
	if (!target || !name.value.trim() || !gameVersion.value) return
	busy.value = true
	error.value = ''
	try {
		let loaderVersion: string | null = null
		if (loader.value !== 'vanilla') {
			const list = await gameApi.loaderVersions(loader.value, gameVersion.value)
			loaderVersion = (list.find((item) => item.stable) || list[0])?.id || null
			if (!loaderVersion) {
				error.value = 'Для этой версии Minecraft загрузчик недоступен. Выберите другую версию.'
				return
			}
		}
		const instance = await gameApi.create({
			name: name.value.trim(),
			game_version: gameVersion.value,
			loader: loader.value,
			loader_version: loaderVersion,
			memory_mb: props.settings.memory_mb,
			window_width: null,
			window_height: null,
			fullscreen: null,
			java_path: Object.values(props.settings.java_paths).some(Boolean)
				? null
				: props.settings.java_path || null,
		})
		await library.refresh(true)
		notify({ type: 'success', text: `Сборка «${instance.name}» создана` })
		tab.value = 'existing'
		await installInto(instance)
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		busy.value = false
	}
}
defineExpose({ open })
</script>

<template>
	<dialog ref="dialog" class="modal content-install-modal" aria-labelledby="install-content-title">
		<button
			class="modal-close icon-button"
			aria-label="Закрыть установку"
			:disabled="busy"
			@click="dialog?.close()"
		>
			<AppIcon name="close" />
		</button>
		<h2 id="install-content-title">
			{{ isModpack ? 'Установка модпака' : 'Установка проекта' }}
		</h2>
		<div v-if="project" class="install-project">
			<img
				v-if="project.icon?.startsWith('https://')"
				:src="project.icon"
				width="44"
				height="44"
				alt=""
			/>
			<span v-else aria-hidden="true">{{ project.title.slice(0, 1).toUpperCase() }}</span>
			<div>
				<strong>{{ project.title }}</strong>
				<small v-if="project.author">{{ project.author }}</small>
			</div>
		</div>
		<div v-if="loading" class="section-loading" role="status">
			<span class="spinner" />Проверяем доступные версии…
		</div>
		<template v-else-if="project && available.length">
			<label class="install-version"
				>Версия проекта
				<select v-model="chosen" :disabled="busy">
					<option v-if="!isModpack" value="">Новейшая подходящая</option>
					<option v-for="version in available" :key="version.id" :value="version.id">
						{{ version.version_number }} · {{ version.game_versions.join(', ')
						}}{{ version.version_type === 'release' ? '' : ` · ${version.version_type}` }}
					</option>
				</select>
			</label>
			<form v-if="isModpack" @submit.prevent="installModpack">
				<label for="modpack-name">Название новой сборки</label
				><input
					id="modpack-name"
					v-model="name"
					name="modpack-name"
					autocomplete="off"
					maxlength="80"
					required
				/>
				<button class="button primary full-width" :disabled="busy || !chosen">
					{{ busy ? 'Запускаем установку…' : 'Установить модпак' }}
				</button>
			</form>
			<template v-else>
				<div class="install-tabs" role="tablist" aria-label="Куда установить">
					<button role="tab" :aria-selected="tab === 'existing'" @click="tab = 'existing'">
						Существующая сборка
					</button>
					<button
						role="tab"
						:aria-selected="tab === 'new'"
						:disabled="!loaders.length"
						@click="tab = 'new'"
					>
						Новая сборка
					</button>
				</div>
				<template v-if="tab === 'existing'">
					<div class="install-search">
						<label
							><Search :size="14" aria-hidden="true" /><input
								v-model="query"
								type="text"
								placeholder="Поиск сборки"
								aria-label="Поиск сборки"
								autocomplete="off"
						/></label>
						<button
							v-tooltip="hideUnavailable ? 'Показать недоступные' : 'Скрыть недоступные'"
							type="button"
							:aria-pressed="hideUnavailable"
							aria-label="Скрыть недоступные сборки"
							@click="hideUnavailable = !hideUnavailable"
						>
							<component :is="hideUnavailable ? EyeOff : Eye" :size="16" aria-hidden="true" />
						</button>
					</div>
					<ul class="install-list">
						<li
							v-for="{ instance, state, status } in visible"
							:key="instance.id"
							:class="{ dim: status !== 'ready' }"
						>
							<InstanceIcon :src="instance.icon" />
							<span
								><strong>{{ instance.name }}</strong
								><small>{{ loaderNames[instance.loader] }} {{ instance.game_version }}</small></span
							>
							<small v-if="status === 'incompatible'">Не подходит</small>
							<small v-else-if="status === 'busy'">{{
								instance.status === 'running' ? 'Игра запущена' : 'Устанавливается игра'
							}}</small>
							<InstallButton
								v-else
								look="small"
								:state="state"
								:title="instance.name"
								@install="installInto(instance)"
							/>
						</li>
						<li v-if="!visible.length" class="install-empty">Совместимые сборки не найдены</li>
					</ul>
					<p class="install-count">{{ compatibleText }}</p>
				</template>
				<form v-else @submit.prevent="createAndInstall">
					<label for="install-name">Название</label
					><input
						id="install-name"
						v-model="name"
						name="install-name"
						autocomplete="off"
						maxlength="80"
						required
					/>
					<label for="install-loader">Загрузчик</label>
					<select id="install-loader" v-model="loader" :disabled="busy">
						<option v-for="item in loaders" :key="item" :value="item">
							{{ loaderNames[item] }}
						</option>
					</select>
					<label for="install-game">Версия игры</label>
					<select id="install-game" v-model="gameVersion" :disabled="busy" required>
						<option v-for="item in newVersions" :key="item.id" :value="item.id">
							{{ item.id }}
						</option>
					</select>
					<button
						class="button primary full-width"
						:disabled="busy || !name.trim() || !gameVersion"
					>
						{{ busy ? 'Создаём сборку…' : 'Создать и установить' }}
					</button>
				</form>
			</template>
		</template>
		<p v-else-if="!error" class="compatibility-warning">
			{{
				channel === 'stable'
					? 'У проекта нет стабильных версий. Предварительные включаются в настройках: канал Beta.'
					: 'У проекта нет версий для установки.'
			}}
		</p>
		<div v-if="error" class="banner error" role="alert">{{ error }}</div>
	</dialog>
</template>

<style scoped>
.install-project {
	display: flex;
	align-items: center;
	gap: 12px;
	margin: 12px 0 16px;
	padding: 12px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--tone-sunken);
}
.install-project > :is(img, span) {
	display: grid;
	flex: none;
	place-items: center;
	width: 44px;
	height: 44px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	object-fit: cover;
}
strong,
small {
	display: block;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
strong {
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
}
small {
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.install-project div {
	min-width: 0;
}
.install-version {
	display: grid;
	gap: 8px;
	margin-bottom: 16px;
	font-size: calc(13px * var(--ui-text, 1));
}
.install-tabs {
	display: flex;
	gap: 4px;
	margin-bottom: 12px;
	padding: 4px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--tone-sunken);
}
.install-tabs button {
	flex: 1;
	height: 32px;
	border: 0;
	border-radius: calc(8px * var(--ui-round, 1));
	background: none;
	color: var(--figma-muted);
	font: inherit;
	font-size: calc(13px * var(--ui-text, 1));
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base);
}
.install-tabs button[aria-selected='true'] {
	background: color-mix(in srgb, var(--figma-accent) 24%, transparent);
	color: var(--tone-danger);
}
.install-tabs button:disabled {
	cursor: not-allowed;
	opacity: 0.5;
}
.install-search {
	display: flex;
	gap: 8px;
}
.install-search label {
	position: relative;
	flex: 1;
}
.install-search label svg {
	position: absolute;
	top: 11px;
	left: 12px;
	color: var(--figma-muted);
}
.modal .install-search input[type='text'] {
	padding-left: 34px;
}
.install-search button {
	display: grid;
	flex: none;
	place-items: center;
	width: 36px;
	height: 36px;
	border: 0;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text);
	cursor: pointer;
}
.install-list {
	min-height: 120px;
	max-height: min(300px, 36vh);
	margin: 10px -10px 0;
	padding: 0;
	overflow-y: auto;
	list-style: none;
}
.install-list li {
	display: flex;
	align-items: center;
	gap: 12px;
	min-height: 48px;
	padding: 6px 10px;
	border-radius: calc(12px * var(--ui-round, 1));
}
.install-list li:hover {
	background: var(--tone-raised);
}
.install-list li > span:not(.instance-icon-default) {
	flex: 1;
	min-width: 0;
}
.install-list :deep(:is(.instance-icon-image, .instance-icon-default)) {
	flex: none;
	width: 34px;
	height: 34px;
	border-radius: calc(9px * var(--ui-round, 1));
	object-fit: cover;
	overflow: hidden;
}
.install-list .dim > :is(span, img) {
	opacity: 0.6;
}
.install-list .install-empty {
	justify-content: center;
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
}
.install-count {
	margin: 12px 0 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
</style>
