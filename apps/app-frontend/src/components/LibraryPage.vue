<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { operationTitle, operationMessage } from '../operation-labels'
import AppIcon from './AppIcon.vue'
import MenuIcon from './ui/MenuIcon.vue'
import InstanceIcon from './InstanceIcon.vue'
import LibraryGrid from './library/LibraryGrid.vue'
import LibrarySkeleton from './library/LibrarySkeleton.vue'
import LibraryToolbar from './library/LibraryToolbar.vue'
import ServersList from './library/ServersList.vue'
import WorldsList from './library/WorldsList.vue'
import ContextMenu from './ui/ContextMenu.vue'
import OperationPanel from './OperationPanel.vue'
import {
	gameApi,
	displayError,
	loaderNames,
	statusLabel,
	type InstalledContent,
	type ContentUpdate,
	type UpdatePlan,
} from '../game-api'
import { isTerminalPhase, operationPercent, type GameOperations } from '../game-operations'
import { useInstanceActions } from '../instance-actions'
import { useInstanceMenu } from '../instance-menu-host'
import { library } from '../library-store'
import { isReady, modCountLabel } from '../library-view'
import { libraryFilter } from '../library-filter'
import { contentListText } from '../content-list'
import { usePageLoading } from '../loading-bar'
import type { MenuItem } from '../instance-menu'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import type { OfficialUpdateStatus, Settings } from '../models'
import { notify } from '../notifications'

const props = defineProps<{
	detail: string | null
	settings: Settings
	accountName: string | null
	operations: GameOperations
}>()
const emit = defineEmits<{ 'open-log': [] }>()
/** Grid, list or compact tiles of the library. */
const view = defineModel<string>('view', { required: true })
const actions = useInstanceActions()
const menu = useInstanceMenu()
const { busy, error, run: operation, isBusy: instanceBusy, installOrPlay } = actions
const { manage: showManage } = actions
const { instances, loading, loaded } = library
usePageLoading(loading)
const contentLoading = ref(false)
const checkingUpdates = ref(false)
const packTab = ref<'content' | 'worlds' | 'servers'>('content')
/** Project icons by Modrinth id; content added by hand keeps the neutral icon. */
const icons = ref<Record<string, string>>({})
const mods = ref<InstalledContent[]>([])
const updates = ref<ContentUpdate[]>([])
const updateDialog = ref<HTMLDialogElement | null>(null)
const removeModDialog = ref<HTMLDialogElement | null>(null)
const editionUpdateDialog = ref<HTMLDialogElement | null>(null)
const editionPlan = ref<UpdatePlan | null>(null)
const officialUpdateStatus = ref<Record<string, OfficialUpdateStatus>>({})
const editionHasChanges = computed(
	() =>
		!!editionPlan.value &&
		!!(
			editionPlan.value.added.length +
			editionPlan.value.changed.length +
			editionPlan.value.removed.length
		),
)
const rollbackDialog = ref<HTMLDialogElement | null>(null)
const rollbackAvailable = ref(false)
const removingMod = ref<InstalledContent | null>(null)
const selectedUpdateIds = ref<string[]>([])
const modFilter = ref('')
const modCategory = ref<'all' | 'mod' | 'shader' | 'resourcepack' | 'disabled' | 'updates'>('all')
const listMenu = ref<InstanceType<typeof ContextMenu> | null>(null)
let contentGeneration = 0
let mounted = true
let rollbackGeneration = 0
let officialUpdateGeneration = 0
const current = computed(() => instances.value.find((instance) => instance.id === props.detail))
const visibleMods = computed(() =>
	mods.value
		.filter((mod) => mod.name.toLowerCase().includes(modFilter.value.toLowerCase()))
		.filter(
			(mod) =>
				modCategory.value === 'all' ||
				(modCategory.value === 'disabled'
					? !mod.enabled
					: modCategory.value === 'updates'
						? updates.value.some((update) => update.content_id === mod.id)
						: mod.kind === modCategory.value),
		)
		.sort((a, b) => a.name.localeCompare(b.name, 'ru')),
)
const localJobs = computed(() =>
	props.operations.active.value.filter(
		(job) => !current.value || job.instance_id === current.value.id,
	),
)
const dates = new Intl.DateTimeFormat('ru', { day: 'numeric', month: 'short', year: 'numeric' })
const packDetails = computed(() => {
	const instance = current.value
	if (!instance) return ''
	return [
		statusLabel(instance.status),
		modCountLabel(instance.mod_count ?? mods.value.length),
		`${(instance.memory_mb / 1024).toFixed(1)} ГБ RAM`,
		instance.last_played
			? `последний запуск ${dates.format(new Date(instance.last_played * 1000))}`
			: 'ещё не запускалась',
		instance.directory,
	].join(' · ')
})
const officialUpdate = computed(() => {
	const status = current.value && officialUpdateStatus.value[current.value.id]
	if (current.value?.kind !== 'official' || !status || status.phase === 'current') return null
	return {
		available: status.phase === 'available',
		text:
			status.phase === 'checking'
				? 'Проверяем обновления сборки…'
				: status.phase === 'available'
					? `Доступно обновление сборки ${status.version || ''}`
					: 'Не удалось проверить обновления сборки',
	}
})
function openPackMenu(event: MouseEvent) {
	const instance = current.value
	if (!instance) return
	const locked = busy.value || instanceBusy(instance.id)
	const items: MenuItem[] = [
		{ id: 'updates', label: 'Проверить обновления', icon: 'refresh', disabled: locked },
	]
	if (instance.kind === 'official')
		items.push({
			id: 'official',
			label: 'Обновления сборки сообщества',
			icon: 'download',
			disabled: locked,
		})
	if (rollbackAvailable.value)
		items.push({
			id: 'rollback',
			label: 'Восстановить предыдущую версию',
			icon: 'restore',
			disabled: locked || instance.status === 'running',
		})
	menu.open(event, instance, event.currentTarget as HTMLElement, {
		items,
		perform: (id) => {
			if (id === 'updates') void checkUpdates()
			else if (id === 'official') void checkOfficialUpdate()
			else if (id === 'rollback') rollbackDialog.value?.showModal()
		},
	})
}
async function loadRollbackAvailability() {
	const instance = current.value
	const generation = ++rollbackGeneration
	rollbackAvailable.value = false
	if (!instance) return
	try {
		const available = await gameApi.rollbackAvailable(instance.id)
		if (mounted && generation === rollbackGeneration) rollbackAvailable.value = available
	} catch {
		if (mounted && generation === rollbackGeneration) rollbackAvailable.value = false
	}
}
async function loadOfficialUpdateStatus() {
	const generation = ++officialUpdateGeneration
	const official = instances.value.filter(
		(instance) =>
			instance.kind === 'official' && instance.status === 'ready' && !!instance.manifest_version,
	)
	officialUpdateStatus.value = Object.fromEntries(
		official.map((instance) => [instance.id, { phase: 'checking' }]),
	)
	await Promise.all(
		official.map(async (instance) => {
			let status: OfficialUpdateStatus
			try {
				const plan = await gameApi.checkEditionUpdate(instance.id, props.settings.release_channel)
				status =
					plan.from_version !== plan.to_version ||
					plan.added.length + plan.changed.length + plan.removed.length > 0
						? { phase: 'available', version: plan.to_version }
						: { phase: 'current' }
			} catch {
				status = { phase: 'error' }
			}
			if (mounted && generation === officialUpdateGeneration)
				officialUpdateStatus.value = { ...officialUpdateStatus.value, [instance.id]: status }
		}),
	)
}
function dismissError() {
	error.value = ''
	props.operations.clearError()
}
function showRemoveMod(mod: InstalledContent) {
	removingMod.value = mod
	removeModDialog.value?.showModal()
}
async function loadContent(id = props.detail, quiet = false) {
	const generation = ++contentGeneration
	if (!quiet) {
		mods.value = []
		updates.value = []
	}
	if (!id) return
	contentLoading.value = !quiet
	try {
		const result = await gameApi.content(id)
		if (generation !== contentGeneration) return
		mods.value = result
		void loadIcons(result)
	} catch (reason) {
		if (generation === contentGeneration) error.value = displayError(reason)
	} finally {
		if (generation === contentGeneration) contentLoading.value = false
	}
}
async function loadIcons(content: InstalledContent[]) {
	const missing = [
		...new Set(
			content.flatMap((item) =>
				item.project_id && !(item.project_id in icons.value) ? [item.project_id] : [],
			),
		),
	]
	if (!missing.length) return
	try {
		const projects = await gameApi.projectSummaries(missing)
		icons.value = {
			...icons.value,
			...Object.fromEntries(projects.map((project) => [project.id, project.icon_url || ''])),
		}
	} catch {
		// Icons are decoration: offline the list keeps its neutral icons.
	}
}
async function checkUpdates() {
	const instance = current.value
	if (!instance) return
	checkingUpdates.value = true
	const success = await operation(
		async () => {
			updates.value = await gameApi.checkUpdates(instance.id)
			await loadContent(instance.id, true)
		},
		'',
		false,
	)
	checkingUpdates.value = false
	if (success && !updates.value.length)
		notify({ type: 'info', text: 'Совместимых обновлений не найдено' })
}
function showUpdates(ids: string[]) {
	selectedUpdateIds.value = ids
	error.value = ''
	updateDialog.value?.showModal()
}
async function applyUpdates() {
	if (!current.value) return
	const id = current.value.id
	if (
		await operation(async () =>
			props.operations.track(await gameApi.updateContent(id, selectedUpdateIds.value)),
		)
	)
		updateDialog.value?.close()
}
async function toggleMod(mod: InstalledContent) {
	if (await operation(() => gameApi.toggleContent(mod.id, !mod.enabled)))
		await loadContent(props.detail, true)
}
/** Switches every listed file, so a search or a category limits what changes. */
async function toggleVisible(enabled: boolean) {
	const targets = visibleMods.value.filter((mod) => !mod.managed && mod.enabled !== enabled)
	if (
		await operation(async () => {
			for (const mod of targets) await gameApi.toggleContent(mod.id, enabled)
		})
	)
		notify({ text: `${enabled ? 'Включено' : 'Выключено'} файлов: ${targets.length}` })
	await loadContent(props.detail, true)
}
async function findManualFiles() {
	const instance = current.value
	if (!instance) return
	let found = 0
	if (await operation(async () => (found = await gameApi.findUntrackedContent(instance.id)))) {
		notify({
			type: found ? 'success' : 'info',
			text: found
				? `Добавлено в список файлов: ${found}`
				: 'Все файлы из папок сборки уже есть в списке',
		})
		await loadContent(instance.id, true)
	}
}
async function copyList(format: 'text' | 'markdown') {
	try {
		await writeText(contentListText(mods.value, format))
		notify({ text: 'Список скопирован' })
	} catch {
		notify({ type: 'error', text: 'Не удалось скопировать список' })
	}
}
function openListMenu(event: MouseEvent) {
	const instance = current.value
	if (!instance) return
	const locked = busy.value || instanceBusy(instance.id) || instance.status === 'running'
	const free = visibleMods.value.filter((mod) => !mod.managed)
	void listMenu.value?.show(
		event,
		[
			{
				id: 'enable',
				label: 'Включить показанное',
				icon: 'enable',
				disabled: locked || free.every((mod) => mod.enabled),
			},
			{
				id: 'disable',
				label: 'Выключить показанное',
				icon: 'disable',
				disabled: locked || !free.some((mod) => mod.enabled),
			},
			{ type: 'divider' },
			{ id: 'scan', label: 'Найти добавленное вручную', icon: 'scan', disabled: locked },
			{ id: 'text', label: 'Скопировать список', icon: 'clipboard', disabled: !mods.value.length },
			{
				id: 'markdown',
				label: 'Скопировать со ссылками',
				icon: 'clipboard',
				disabled: !mods.value.length,
			},
		],
		'Список контента',
		event.currentTarget as HTMLElement,
	)
}
function performListAction(id: string) {
	const handlers: Record<string, () => unknown> = {
		enable: () => toggleVisible(true),
		disable: () => toggleVisible(false),
		scan: findManualFiles,
		text: () => copyList('text'),
		markdown: () => copyList('markdown'),
	}
	void handlers[id]?.()
}
async function removeMod() {
	if (
		removingMod.value &&
		(await operation(() => gameApi.removeContent(removingMod.value!.id), 'Мод удалён'))
	) {
		removeModDialog.value?.close()
		await loadContent(props.detail, true)
	}
}
async function checkOfficialUpdate() {
	const instance = current.value
	if (!instance) return
	editionPlan.value = null
	if (
		await operation(
			async () => {
				editionPlan.value = await gameApi.checkEditionUpdate(
					instance.id,
					props.settings.release_channel,
				)
			},
			'',
			false,
		)
	)
		editionUpdateDialog.value?.showModal()
}
async function applyOfficialUpdate() {
	const instance = current.value
	if (!instance || !editionPlan.value) return
	if (
		await operation(async () =>
			props.operations.track(
				await gameApi.applyEditionUpdate(instance.id, props.settings.release_channel),
			),
		)
	)
		editionUpdateDialog.value?.close()
}
async function rollback() {
	if (
		current.value &&
		(await operation(
			() => gameApi.rollback(current.value!.id),
			'Предыдущее состояние восстановлено',
		))
	) {
		rollbackDialog.value?.close()
		refreshDetail()
	}
}
watch(
	() => props.settings.release_channel,
	() => void loadOfficialUpdateStatus(),
)
watch(
	() => props.detail,
	() => {
		error.value = ''
		packTab.value = 'content'
		modFilter.value = ''
		modCategory.value = 'all'
		void loadContent()
		void loadRollbackAvailability()
	},
)
watch(
	() =>
		props.operations.jobs.value
			.filter((job) => isTerminalPhase(job.phase))
			.map((job) => job.id)
			.join(','),
	() => {
		refreshDetail()
		void loadOfficialUpdateStatus()
	},
)
function refreshDetail() {
	void loadContent(props.detail, true)
	void loadRollbackAvailability()
}
onMounted(async () => {
	// The shell keeps the list fresh; a page opened before the first answer waits for it.
	if (!loaded.value) await library.refresh(true)
	if (!mounted) return
	void loadContent()
	void loadRollbackAvailability()
	void loadOfficialUpdateStatus()
})
onUnmounted(() => {
	mounted = false
	rollbackGeneration++
	officialUpdateGeneration++
	contentGeneration++
})
</script>

<template>
	<section class="page library-page" :class="{ 'figma-pack-page': !!current }">
		<LibraryToolbar v-if="!detail" v-model="libraryFilter" v-model:view="view" />
		<div v-if="error || operations.error.value" class="banner error inline-banner" role="alert">
			{{ error || operations.error.value
			}}<button class="icon-button" aria-label="Закрыть ошибку" @click="dismissError">
				<AppIcon name="close" :size="16" />
			</button>
		</div>
		<OperationPanel
			v-for="job in localJobs"
			:key="job.id"
			:title="operationTitle(job.operation)"
			:message="operationMessage(job)"
			:progress="operationPercent(job)"
			:bytes-per-second="job.phase === 'downloading' ? job.bytes_per_second : undefined"
			:cancellable="job.cancellable"
			:cancelling="operations.cancelling.value === job.id"
			@cancel="operations.cancel(job.id)"
		/>
		<div v-if="loading && detail" class="section-loading" role="status">
			<span class="spinner" />Загружаем сборку…
		</div>
		<LibrarySkeleton v-else-if="loading" />
		<template v-else-if="current">
			<div class="figma-pack-content">
				<nav class="figma-pack-tabs" aria-label="Разделы сборки">
					<button
						:class="{ selected: packTab === 'content' }"
						:aria-pressed="packTab === 'content'"
						@click="packTab = 'content'"
					>
						<i style="--icon: url('/figma/6d925.svg')" />Контент
					</button>
					<button title="Открыть папку сборки" @click="actions.openFolder(current)">
						<i style="--icon: url('/figma/8c998.svg')" />Файлы
					</button>
					<button
						:class="{ selected: packTab === 'worlds' }"
						:aria-pressed="packTab === 'worlds'"
						@click="packTab = 'worlds'"
					>
						<i style="--icon: url('/figma/46b9c.svg')" />Миры
					</button>
					<button
						:class="{ selected: packTab === 'servers' }"
						:aria-pressed="packTab === 'servers'"
						@click="packTab = 'servers'"
					>
						<MenuIcon name="server" :size="14" />Серверы
					</button>
					<button class="figma-pack-mobile-log" @click="emit('open-log')">Журнал</button>
					<button
						class="figma-pack-more"
						aria-label="Все действия со сборкой"
						aria-haspopup="menu"
						@click="openPackMenu"
					>
						⋯
					</button>
				</nav>
				<div v-if="updates.length" class="pack-notice" role="status">
					<AppIcon name="refresh" :size="16" /><span
						>Доступно совместимых обновлений: {{ updates.length }}</span
					><button
						:disabled="busy || instanceBusy(current.id)"
						@click="showUpdates(updates.map((update) => update.content_id))"
					>
						Обновить все
					</button>
				</div>
				<div v-else-if="officialUpdate" class="pack-notice" role="status">
					<AppIcon name="info" :size="16" /><span>{{ officialUpdate.text }}</span
					><button
						v-if="officialUpdate.available"
						:disabled="busy || instanceBusy(current.id)"
						@click="checkOfficialUpdate"
					>
						Посмотреть
					</button>
				</div>
				<p v-if="current.notes" class="pack-notes">{{ current.notes }}</p>
				<WorldsList
					v-if="packTab === 'worlds'"
					:key="current.id"
					:instance="current"
					:has-account="!!accountName"
				/>
				<ServersList
					v-else-if="packTab === 'servers'"
					:key="`servers-${current.id}`"
					:instance="current"
					:has-account="!!accountName"
				/>
				<template v-else>
					<div class="figma-pack-search-row">
						<input
							v-model="modFilter"
							type="search"
							aria-label="Поиск контента сборки"
							placeholder="Поиск"
						/>
						<a :href="`#/content?instance=${current.id}`">Каталог</a>
						<button
							class="pack-add-files"
							title="Добавить моды, наборы ресурсов и шейдеры с диска. Файлы можно и перетащить в окно."
							:disabled="busy || instanceBusy(current.id) || current.status === 'running'"
							@click="actions.addFiles(current)"
						>
							Добавить файлы
						</button>
						<button
							class="pack-check-updates"
							:class="{ spinning: checkingUpdates }"
							aria-label="Проверить обновления контента"
							title="Проверить обновления контента"
							:disabled="busy || instanceBusy(current.id)"
							@click="checkUpdates"
						>
							<AppIcon name="refresh" :size="16" />
						</button>
						<button
							class="pack-check-updates pack-list-more"
							aria-label="Действия со списком"
							aria-haspopup="menu"
							title="Действия со списком"
							@click="openListMenu"
						>
							⋯
						</button>
					</div>
					<div class="figma-pack-categories" aria-label="Категории контента">
						<span>Названия (А-Я)</span>
						<button
							v-for="entry in [
								['all', 'Всё'],
								['mod', 'Моды'],
								['shader', 'Шейдеры'],
								['resourcepack', 'Наборы ресурсов'],
								['disabled', 'Выключенные'],
								['updates', 'С обновлением'],
							] as const"
							:key="entry[0]"
							:class="{ selected: modCategory === entry[0] }"
							@click="modCategory = entry[0]"
						>
							{{ entry[1] }}
						</button>
					</div>
					<div class="figma-pack-list" aria-label="Установленный контент">
						<div
							v-for="mod in visibleMods"
							:key="mod.id"
							class="figma-pack-item"
							:class="{ disabled: !mod.enabled }"
						>
							<span class="figma-pack-item-icon"
								><img
									v-if="icons[mod.project_id || '']"
									:src="icons[mod.project_id || '']"
									alt=""
									loading="lazy" /><AppIcon
									v-else
									:name="
										mod.kind === 'shader' ? 'moon' : mod.kind === 'resourcepack' ? 'folder' : 'game'
									"
									:size="17"
							/></span>
							<div class="figma-pack-item-name">
								<a v-if="mod.project_id" :href="`#/content/${mod.project_id}`">{{ mod.name }}</a
								><strong v-else>{{ mod.name }}</strong
								><small>{{ mod.managed ? 'Файл сборки сообщества' : 'Установленный файл' }}</small>
							</div>
							<div class="figma-pack-item-version">
								<span>{{ mod.version_number || 'Локальная версия' }}</span
								><small>{{ mod.path.split(/[\\/]/).pop() }}</small>
							</div>
							<button
								class="figma-pack-item-update"
								:disabled="
									!updates.some((update) => update.content_id === mod.id) ||
									mod.managed ||
									busy ||
									instanceBusy(current.id) ||
									current.status === 'running'
								"
								:title="
									updates.some((update) => update.content_id === mod.id)
										? 'Установить обновление'
										: 'Обновление не найдено'
								"
								:aria-label="`Обновить ${mod.name}`"
								@click="showUpdates([mod.id])"
							>
								<img src="/figma/3d4ee.svg" alt="" />
							</button>
							<button
								class="switch"
								:class="{ on: mod.enabled }"
								role="switch"
								:aria-checked="mod.enabled"
								:aria-label="`${mod.enabled ? 'Выключить' : 'Включить'} ${mod.name}`"
								:disabled="
									mod.managed || busy || instanceBusy(current.id) || current.status === 'running'
								"
								@click="toggleMod(mod)"
							>
								<img v-if="mod.enabled" src="/figma/f8869.svg" alt="" /><span v-else />
							</button>
							<button
								class="figma-pack-item-delete"
								:aria-label="`Удалить ${mod.name}`"
								:disabled="
									mod.managed || busy || instanceBusy(current.id) || current.status === 'running'
								"
								@click="showRemoveMod(mod)"
							>
								<img src="/figma/dc443.svg" alt="" />
							</button>
						</div>
						<template v-if="contentLoading">
							<div
								v-for="index in 5"
								:key="index"
								class="figma-pack-item skeleton"
								aria-hidden="true"
							>
								<span class="figma-pack-item-icon" /><i /><i />
							</div>
						</template>
						<p v-else-if="!visibleMods.length" class="figma-pack-empty">
							{{
								mods.length
									? 'По запросу контент не найден'
									: 'В сборке пока нет установленного контента'
							}}
						</p>
					</div>
				</template>
				<p v-if="!accountName && isReady(current)" class="pack-account-note">
					Для запуска выберите <a href="#/accounts">аккаунт Minecraft</a>.
				</p>
				<div class="figma-pack-bottom">
					<InstanceIcon :src="current.icon" />
					<span :title="packDetails"
						><strong>{{ current.name }}</strong
						><small>{{ loaderNames[current.loader] }} {{ current.game_version }}</small></span
					><button
						class="figma-pack-settings-trigger"
						aria-label="Настройки сборки"
						:disabled="busy || instanceBusy(current.id) || current.status === 'running'"
						@click="showManage(current, 'configure')"
					>
						<img src="/figma/bd7df.svg" alt="" /></button
					><button
						class="figma-pack-play"
						:class="{ long: !isReady(current) && current.status !== 'running' }"
						:disabled="busy || instanceBusy(current.id) || (isReady(current) && !accountName)"
						@click="installOrPlay(current)"
					>
						{{ current.status === 'running' ? 'СТОП' : isReady(current) ? 'ИГРАТЬ' : 'УСТАНОВИТЬ' }}
					</button>
				</div>
			</div>
		</template>
		<div v-else-if="detail" class="empty-state">
			<AppIcon name="info" :size="36" />
			<h2>Сборка не найдена</h2>
			<p>Она могла быть удалена или перемещена.</p>
			<a href="#/library" class="button secondary">Открыть библиотеку</a>
		</div>
		<LibraryGrid
			v-else
			v-model="libraryFilter"
			:has-account="!!accountName"
			:official-updates="officialUpdateStatus"
		/>
		<ContextMenu ref="listMenu" @select="performListAction" />
		<dialog
			ref="editionUpdateDialog"
			class="modal update-dialog"
			aria-labelledby="edition-update-title"
		>
			<button
				class="modal-close icon-button"
				aria-label="Закрыть обновление сборки сообщества"
				:disabled="busy"
				@click="editionUpdateDialog?.close()"
			>
				<AppIcon name="close" />
			</button>
			<h2 id="edition-update-title">Обновление сборки</h2>
			<template v-if="editionPlan"
				><p class="modal-intro">
					{{ editionPlan.from_version || 'Первая установка' }} → {{ editionPlan.to_version }} ·
					{{ (editionPlan.download_bytes / 1048576).toFixed(1) }} МБ
				</p>
				<p v-if="!editionHasChanges" class="field-help" role="status">
					Сборка актуальна. Изменений для установки нет.
				</p>
				<p v-else class="field-help">Доступно обновление. Проверьте изменения перед установкой.</p>
				<div class="update-plan-counts">
					<span>+ {{ editionPlan.added.length }} новых</span
					><span>↻ {{ editionPlan.changed.length }} изменённых</span
					><span>− {{ editionPlan.removed.length }} удалённых</span>
				</div>
				<p class="field-help">
					Лаунчер обновляет только файлы, которыми управляет сборка. Миры, скриншоты и личные
					настройки сохраняются.
				</p>
				<div v-if="editionPlan.conflicts.length" class="compatibility-warning">
					Локальные изменения требуют внимания:
					<ul>
						<li v-for="path in editionPlan.conflicts" :key="path">{{ path }}</li>
					</ul>
				</div>
				<details v-if="editionHasChanges" class="update-plan-files">
					<summary>Изменения файлов</summary>
					<ul>
						<li v-for="path in editionPlan.added" :key="'add' + path">+ {{ path }}</li>
						<li v-for="path in editionPlan.changed" :key="'change' + path">↻ {{ path }}</li>
						<li v-for="path in editionPlan.removed" :key="'remove' + path">− {{ path }}</li>
					</ul>
				</details>
				<p v-if="editionPlan.changelog" class="update-changelog">{{ editionPlan.changelog }}</p>
				<div v-if="error" class="banner error" role="alert">{{ error }}</div>
				<div class="dialog-actions">
					<button class="button subtle" :disabled="busy" @click="editionUpdateDialog?.close()">
						Отмена</button
					><button
						class="button primary"
						:disabled="busy || editionPlan.conflicts.length > 0 || !editionHasChanges"
						@click="applyOfficialUpdate"
					>
						Обновить сборку
					</button>
				</div></template
			>
		</dialog>
		<dialog ref="updateDialog" class="modal update-dialog" aria-labelledby="update-title">
			<button
				class="modal-close icon-button"
				aria-label="Закрыть обновление модов"
				:disabled="busy"
				@click="updateDialog?.close()"
			>
				<AppIcon name="close" />
			</button>
			<h2 id="update-title">Обновить моды</h2>
			<p class="modal-intro">
				Подбираем версии для Minecraft {{ current?.game_version }} и
				{{ current ? loaderNames[current.loader] : '' }}. Предыдущее состояние можно восстановить.
			</p>
			<ul class="update-list">
				<li
					v-for="update in updates.filter((item) => selectedUpdateIds.includes(item.content_id))"
					:key="update.content_id"
				>
					<strong>{{ update.name }}</strong
					><span>{{ update.current_version }} → {{ update.next_version }}</span>
				</li>
			</ul>
			<div v-if="error" class="banner error" role="alert">{{ error }}</div>
			<div class="dialog-actions">
				<button class="button subtle" :disabled="busy" @click="updateDialog?.close()">Отмена</button
				><button
					class="button primary"
					:disabled="busy || !selectedUpdateIds.length"
					@click="applyUpdates"
				>
					Обновить {{ selectedUpdateIds.length }}
				</button>
			</div>
		</dialog>
		<dialog ref="removeModDialog" class="modal" aria-labelledby="remove-mod-title">
			<h2 id="remove-mod-title">Удалить мод?</h2>
			<p class="modal-intro">
				{{ removingMod?.name }} будет удалён из этой сборки. Чтобы временно отключить мод, используй
				переключатель в списке.
			</p>
			<div v-if="error" class="banner error" role="alert">{{ error }}</div>
			<div class="dialog-actions">
				<button class="button subtle" :disabled="busy" @click="removeModDialog?.close()">
					Отмена</button
				><button class="button danger" :disabled="busy" @click="removeMod">Удалить мод</button>
			</div>
		</dialog>
		<dialog ref="rollbackDialog" class="modal" aria-labelledby="rollback-title">
			<h2 id="rollback-title">Восстановить состояние?</h2>
			<p class="modal-intro">
				Вернём управляемые файлы к сохранённому состоянию до последнего обновления. Миры и личные
				файлы не заменяются.
			</p>
			<div v-if="error" class="banner error" role="alert">{{ error }}</div>
			<div class="dialog-actions">
				<button class="button subtle" :disabled="busy" @click="rollbackDialog?.close()">
					Отмена</button
				><button class="button primary" :disabled="busy" @click="rollback">Восстановить</button>
			</div>
		</dialog>
	</section>
</template>
