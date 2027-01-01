<!--
	Catalog of Modrinth projects. The layout (tabs, search with sorting and pages, cards, filter column)
	and the installation into a selected instance follow the project browser of Modrinth App,
	packages/ui/src/layouts/shared/browse-tab/* and apps/app-frontend/src/features/browse/*
	(Copyright Rinth, Inc. and contributors, GPL-3.0-only). Rewritten for UrodLauncher in December 2026.
-->
<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import {
	ArrowLeft,
	ArrowUpDown,
	FolderPlus,
	ListFilter,
	ListOrdered,
	Package,
	Search,
	X,
} from 'lucide-vue-next'
import { operationTitle, operationMessage } from '../operation-labels'
import AppIcon from './AppIcon.vue'
import OperationPanel from './OperationPanel.vue'
import InstanceIcon from './InstanceIcon.vue'
import CatalogPages from './catalog/CatalogPages.vue'
import FilterPanel from './catalog/FilterPanel.vue'
import InstallDialog, { type InstallTarget } from './catalog/InstallDialog.vue'
import ProjectDetail from './catalog/ProjectDetail.vue'
import ProjectRow from './catalog/ProjectRow.vue'
import SelectMenu from './ui/SelectMenu.vue'
import {
	emptyFilters,
	filtersQuery,
	hasFilters,
	lockedValue,
	pageCount,
	pageSizes,
	parseFilters,
	searchRequest,
	sorts,
	type CatalogFilters,
} from '../catalog/filters'
import { bestVersion, useCatalogInstalls } from '../catalog/installs'
import { library } from '../library-store'
import { usePageLoading } from '../loading-bar'
import type { Settings } from '../models'
import {
	gameApi,
	displayError,
	loaderNames,
	type CategoryTag,
	type ContentKind,
	type GameVersion,
	type Project,
	type ProjectVersion,
	type SearchHit,
	type SearchResult,
} from '../game-api'
import { operationPercent, type GameOperations } from '../game-operations'
import { formatCount, parseLauncherRoute } from '../routes'

const props = defineProps<{
	detail: string | null
	operations: GameOperations
	settings: Settings
	/** The filter column is hidden in a narrow window until the user opens it. */
	filtersOpen: boolean
}>()
const emit = defineEmits<{ 'update:filtersOpen': [open: boolean] }>()
const channel = computed(() => props.settings.release_channel || 'stable')
const filters = ref<CatalogFilters>(emptyFilters())
const result = ref<SearchResult>({ hits: [], offset: 0, total_hits: 0 })
const loading = ref(false)
const detailLoading = ref(false)
usePageLoading(computed(() => loading.value || detailLoading.value))
const error = ref('')
const categories = ref<CategoryTag[]>([])
const gameVersions = ref<GameVersion[]>([])
const project = ref<Project | null>(null)
const versions = ref<ProjectVersion[]>([])
const installDialog = ref<InstanceType<typeof InstallDialog> | null>(null)
const installs = useCatalogInstalls(props.operations)
/** Projects of the instance that the last search left out. */
const hidden = ref(new Set<string>())
let searchGeneration = 0
let detailGeneration = 0
let alive = true
let listScroll = 0

const target = computed(() =>
	library.instances.value.find((instance) => instance.id === filters.value.instance),
)
// The filters of an instance are known only after the library has loaded.
const ready = computed(
	() => !filters.value.instance || library.loaded.value || !!library.error.value,
)
const pages = computed(() => pageCount(result.value.total_hits, filters.value.limit))
const hits = computed(() =>
	result.value.hits.filter(
		(hit) => !filters.value.hideInstalled || !hidden.value.has(hit.project_id),
	),
)
const hideLoaders = computed(
	() => filters.value.loaders.length > 0 || !!lockedValue(filters.value, target.value, 'loader'),
)
const kinds = computed(() =>
	(
		[
			{ value: 'mod', label: 'Моды' },
			{ value: 'modpack', label: 'Модпаки' },
			{ value: 'resourcepack', label: 'Наборы ресурсов' },
			{ value: 'shader', label: 'Шейдеры' },
		] as const
	).filter((item) => item.value !== 'modpack' || !filters.value.instance),
)
const searchHint = computed(
	() =>
		({
			mod: 'Поиск модов',
			modpack: 'Поиск модпаков',
			resourcepack: 'Поиск наборов ресурсов',
			shader: 'Поиск шейдеров',
		})[filters.value.kind],
)
const instanceOptions = computed(() => [
	{ value: '', label: 'Все сборки' },
	...library.instances.value.map((item) => ({ value: item.id, label: item.name })),
])
const sizeOptions = pageSizes.map((size) => ({ value: String(size), label: String(size) }))
const address = (detail = '') =>
	`#/content${detail ? `/${detail}` : ''}${filtersQuery(filters.value)}`

function dismissError() {
	error.value = ''
	props.operations.clearError()
}
/** Every control goes through here: a changed filter returns to the first page and searches. */
function change(patch: Partial<CatalogFilters>) {
	const next = { ...filters.value, page: 1, ...patch }
	if (next.instance && next.kind === 'modpack') next.kind = 'mod'
	const kindChanged = next.kind !== filters.value.kind
	if (kindChanged) Object.assign(next, { loaders: [], categories: [], excluded: [] })
	filters.value = next
	if (kindChanged) void loadCategories()
	void search()
}
function selectInstance(instance: string) {
	change({ instance, versions: [], loaders: [], unlocked: [], hideInstalled: false })
}
function reset() {
	const { kind, instance, unlocked, sort, limit, hideInstalled } = filters.value
	change({ ...emptyFilters(), kind, instance, unlocked, sort, limit, hideInstalled })
}
// Typing searches by itself; every other filter searches at once.
let typing: ReturnType<typeof setTimeout> | undefined
function type(event: Event) {
	filters.value = {
		...filters.value,
		query: (event.target as HTMLInputElement).value,
		page: 1,
	}
	clearTimeout(typing)
	typing = setTimeout(() => void search(), 350)
}
async function goTo(page: number) {
	change({ page })
	document.getElementById('main-content')?.scrollTo({ top: 0 })
}
async function search() {
	clearTimeout(typing)
	if (!props.detail) history.replaceState(null, '', address())
	const generation = ++searchGeneration
	loading.value = true
	error.value = ''
	if (!ready.value) return
	// A link can name an instance that was deleted since.
	if (filters.value.instance && !target.value && !library.error.value) return selectInstance('')
	try {
		const instance = target.value
		if (instance && filters.value.hideInstalled) {
			await installs.refresh(instance.id)
			if (!alive || generation !== searchGeneration) return
			hidden.value = new Set(installs.contents.get(instance.id))
		}
		const next = await gameApi.search(
			searchRequest(filters.value, instance, hidden.value, channel.value),
		)
		if (alive && generation === searchGeneration) result.value = next
	} catch (reason) {
		if (alive && generation === searchGeneration) error.value = displayError(reason)
	} finally {
		if (alive && generation === searchGeneration) loading.value = false
	}
}
async function loadCategories() {
	const kind = filters.value.kind
	const values = await gameApi.categories(kind).catch(() => [])
	if (alive && kind === filters.value.kind) categories.value = values
}
function readAddress() {
	const kind = filters.value.kind
	filters.value = parseFilters(location.hash)
	if (filters.value.instance && filters.value.kind === 'modpack') filters.value.kind = 'mod'
	if (kind !== filters.value.kind || !categories.value.length) void loadCategories()
	void search()
}
async function loadProject(id: string) {
	const generation = ++detailGeneration
	detailLoading.value = true
	error.value = ''
	project.value = null
	versions.value = []
	try {
		const [nextProject, nextVersions] = await Promise.all([
			gameApi.project(id),
			gameApi.versions(id),
		])
		if (!alive || generation !== detailGeneration) return
		project.value = nextProject
		versions.value = nextVersions
	} catch (reason) {
		if (alive && generation === detailGeneration) error.value = displayError(reason)
	} finally {
		if (alive && generation === detailGeneration) detailLoading.value = false
	}
}
function isContentKind(value: string): value is ContentKind {
	return ['mod', 'modpack', 'resourcepack', 'shader'].includes(value)
}
function choose(item: InstallTarget) {
	void installDialog.value?.open(item)
}
/** Installs into the selected instance at once; without one the user picks where to install. */
async function install(item: InstallTarget, known?: ProjectVersion[]) {
	const instance = target.value
	if (!instance || item.kind === 'modpack') return choose(item)
	error.value = ''
	try {
		const started = await installs.install(instance.id, item.id, item.kind, async () =>
			bestVersion(
				known || (await gameApi.versions(item.id, instance.game_version)),
				instance,
				item.kind,
				channel.value,
			),
		)
		// The dialog explains what is missing and offers other instances.
		if (!started && installs.state(instance.id, item.id) === 'idle') choose(item)
	} catch (reason) {
		error.value = displayError(reason)
	}
}
const fromHit = (hit: SearchHit): InstallTarget => ({
	id: hit.project_id,
	title: hit.title,
	icon: hit.icon_url,
	author: hit.author,
	kind: filters.value.kind,
})
function withProject(action: (item: InstallTarget, known: ProjectVersion[]) => void) {
	const current = project.value
	if (!current) return
	const { id, title, icon_url: icon, project_type: kind } = current
	if (isContentKind(kind)) action({ id, title, icon, kind }, versions.value)
	else error.value = 'Установка этого типа контента пока недоступна.'
}
const stateOf = (id: string) => (target.value ? installs.state(target.value.id, id) : 'idle')
async function addFiles() {
	const instance = target.value
	if (!instance) return
	try {
		const paths = await gameApi.pickContentFiles()
		if (paths.length) await props.operations.track(await gameApi.addFiles(instance.id, paths))
	} catch (reason) {
		error.value = displayError(reason)
	}
}
function onHash() {
	const route = parseLauncherRoute(location.hash)
	// Leaving a project is handled by the watcher of `detail`.
	if (route.page === 'content' && !route.detail && !props.detail) readAddress()
}
watch(ready, (value) => {
	if (value && loading.value) void search()
})
watch(
	() => target.value?.id,
	(id) => {
		if (id) void installs.refresh(id)
	},
	{ immediate: true },
)
watch(
	() => props.detail,
	async (id, previous) => {
		const area = document.getElementById('main-content')
		if (id) {
			if (!previous) listScroll = area?.scrollTop || 0
			void loadProject(id)
			await nextTick()
			area?.scrollTo({ top: 0 })
		} else {
			project.value = null
			readAddress()
			await nextTick()
			area?.scrollTo({ top: listScroll })
		}
	},
)
onMounted(() => {
	window.addEventListener('hashchange', onHash)
	void gameApi
		.gameVersions()
		.then((values) => {
			if (alive) gameVersions.value = values
		})
		.catch(() => {})
	if (props.detail) {
		filters.value = parseFilters(location.hash)
		void loadProject(props.detail)
	} else readAddress()
})
onUnmounted(() => {
	alive = false
	clearTimeout(typing)
	searchGeneration++
	detailGeneration++
	emit('update:filtersOpen', false)
	window.removeEventListener('hashchange', onHash)
})
</script>

<template>
	<section class="catalog" :class="{ 'catalog-project': !!detail }">
		<header v-if="target && !detail" class="catalog-target">
			<a :href="`#/library/${target.id}`" aria-label="Вернуться к сборке">
				<ArrowLeft :size="18" aria-hidden="true" />
			</a>
			<InstanceIcon :src="target.icon" />
			<div>
				<h1>{{ target.name }}</h1>
				<p>
					{{ loaderNames[target.loader] }} {{ target.game_version
					}}<i aria-hidden="true" />Установка контента
				</p>
			</div>
			<button type="button" class="settings-button" @click="addFiles">
				<FolderPlus :size="14" aria-hidden="true" />Добавить файлы
			</button>
		</header>
		<div v-if="!detail" class="catalog-head">
			<div class="catalog-top">
				<nav role="tablist" aria-label="Тип контента">
					<button
						v-for="item in kinds"
						:key="item.value"
						role="tab"
						:aria-selected="filters.kind === item.value"
						@click="filters.kind !== item.value && change({ kind: item.value })"
					>
						{{ item.label }}
					</button>
				</nav>
				<div class="catalog-select" title="Куда устанавливать">
					<Package :size="14" aria-hidden="true" />
					<SelectMenu
						:model-value="filters.instance"
						label="Сборка для установки"
						:options="instanceOptions"
						neutral=""
						@update:model-value="selectInstance"
					/>
				</div>
			</div>
			<form role="search" @submit.prevent="search()">
				<label class="catalog-search">
					<Search :size="16" aria-hidden="true" />
					<input
						:value="filters.query"
						type="text"
						:aria-label="searchHint"
						:placeholder="searchHint"
						autocomplete="off"
						spellcheck="false"
						maxlength="200"
						@input="type"
						@keydown.esc="filters.query && change({ query: '' })"
					/>
					<button
						v-if="filters.query"
						type="button"
						aria-label="Очистить поиск"
						@click="change({ query: '' })"
					>
						<X :size="14" aria-hidden="true" />
					</button>
				</label>
				<div class="catalog-controls">
					<button
						type="button"
						class="catalog-filters-button"
						:aria-expanded="filtersOpen"
						@click="emit('update:filtersOpen', !filtersOpen)"
					>
						<ListFilter :size="14" aria-hidden="true" />Фильтры<i
							v-if="hasFilters(filters)"
							aria-label="выбраны"
						/>
					</button>
					<div class="catalog-select" title="Результатов на странице">
						<ListOrdered :size="14" aria-hidden="true" />
						<SelectMenu
							:model-value="String(filters.limit)"
							label="Результатов на странице"
							:options="sizeOptions"
							@update:model-value="change({ limit: Number($event) })"
						/>
					</div>
					<div class="catalog-select">
						<ArrowUpDown :size="14" aria-hidden="true" />
						<SelectMenu
							:model-value="filters.sort"
							label="Сортировка"
							:options="sorts"
							@update:model-value="change({ sort: $event })"
						/>
					</div>
					<CatalogPages :page="filters.page" :count="pages" @go="goTo" />
				</div>
			</form>
		</div>
		<div v-if="error || operations.error.value" class="banner error inline-banner" role="alert">
			{{ error || operations.error.value
			}}<button class="icon-button" aria-label="Закрыть сообщение" @click="dismissError">
				<AppIcon name="close" :size="16" />
			</button>
		</div>
		<OperationPanel
			v-for="job in operations.active.value"
			:key="job.id"
			:title="operationTitle(job.operation)"
			:message="operationMessage(job)"
			:progress="operationPercent(job)"
			:bytes-per-second="job.phase === 'downloading' ? job.bytes_per_second : undefined"
			:cancellable="job.cancellable"
			:cancelling="operations.cancelling.value === job.id"
			@cancel="operations.cancel(job.id)"
		/>
		<template v-if="!detail">
			<div v-if="loading && !hits.length" class="catalog-list" aria-hidden="true">
				<i v-for="index in 6" :key="index" class="catalog-skeleton" />
			</div>
			<div v-else-if="error && !hits.length" class="empty-state compact-empty">
				<AppIcon name="wifi" :size="35" />
				<h2>Каталог пока недоступен</h2>
				<p>Проверь подключение к сети и попробуй снова.</p>
				<button class="button secondary" @click="search()">
					Повторить<AppIcon name="refresh" :size="16" />
				</button>
			</div>
			<div v-else-if="!hits.length" class="empty-state compact-empty">
				<AppIcon name="game" :size="35" />
				<h2>Ничего не нашлось</h2>
				<p>Попробуй другой запрос или убери часть фильтров.</p>
				<button v-if="hasFilters(filters)" class="button secondary" @click="reset">
					Сбросить фильтры
				</button>
			</div>
			<div v-else class="catalog-list" :class="{ stale: loading }" :aria-busy="loading">
				<ProjectRow
					v-for="hit in hits"
					:key="hit.project_id"
					:hit="hit"
					:href="address(hit.project_id)"
					:state="stateOf(hit.project_id)"
					:direct="!!target"
					:hide-loaders="hideLoaders"
					:published="filters.sort === 'newest'"
					@install="install(fromHit(hit))"
					@choose="choose(fromHit(hit))"
				/>
			</div>
			<footer class="catalog-footer">
				<p role="status">
					{{ loading ? 'Ищем проекты…' : `Найдено: ${formatCount(result.total_hits)} · Modrinth` }}
				</p>
				<CatalogPages :page="filters.page" :count="pages" @go="goTo" />
			</footer>
			<Teleport defer to="#catalog-filters">
				<FilterPanel
					:filters="filters"
					:instance="target"
					:game-versions="gameVersions"
					:categories="categories"
					@change="change"
					@reset="reset"
					@close="emit('update:filtersOpen', false)"
				/>
			</Teleport>
		</template>
		<template v-else>
			<a class="catalog-back" :href="address()"
				><AppIcon name="arrow" :size="14" />Вернуться к каталогу</a
			>
			<div v-if="detailLoading" class="catalog-list" role="status" aria-label="Загружаем проект">
				<i class="catalog-skeleton" /><i class="catalog-skeleton tall" />
			</div>
			<ProjectDetail
				v-else-if="project"
				:project="project"
				:versions="versions"
				:state="stateOf(project.id)"
				:target="target?.name"
				@install="withProject(install)"
				@choose="withProject(choose)"
			/>
			<div v-else class="empty-state compact-empty">
				<AppIcon name="wifi" :size="35" />
				<h2>Проект не загрузился</h2>
				<button class="button secondary" @click="loadProject(detail)">
					Повторить<AppIcon name="refresh" :size="16" />
				</button>
			</div>
		</template>
		<InstallDialog
			ref="installDialog"
			:installs="installs"
			:operations="operations"
			:settings="settings"
			:channel="channel"
			:game-versions="gameVersions"
		/>
	</section>
</template>

<style scoped>
.catalog {
	display: flex;
	flex-direction: column;
	min-height: 100%;
	padding: 20px 24px 24px;
	container: catalog / inline-size;
}
.catalog-target {
	display: flex;
	align-items: center;
	gap: 16px;
	margin-bottom: 16px;
	padding-bottom: 16px;
	border-bottom: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
}
.catalog-target > a {
	display: grid;
	flex: none;
	place-items: center;
	width: 36px;
	height: 36px;
	border-radius: 50%;
	background: var(--figma-control);
	color: var(--figma-text);
	transition: background-color var(--motion-base);
}
.catalog-target > a:hover {
	background: var(--tone-raised);
}
.catalog-target > :deep(:is(.instance-icon-image, .instance-icon-default)) {
	flex: none;
	width: 52px;
	height: 52px;
	border-radius: calc(14px * var(--ui-round, 1));
	object-fit: cover;
	overflow: hidden;
}
.catalog-target > div {
	flex: 1;
	min-width: 0;
}
h1 {
	margin: 0;
	overflow: hidden;
	font-size: calc(19px * var(--ui-text, 1));
	font-weight: 500;
	line-height: 1.25;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.catalog-target p {
	display: flex;
	align-items: center;
	gap: 8px;
	margin: 4px 0 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.catalog-target p i {
	width: 4px;
	height: 4px;
	border-radius: 50%;
	background: currentColor;
}
.catalog-head {
	display: grid;
	gap: 12px;
	margin-bottom: 12px;
}
.catalog-top {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	justify-content: space-between;
	gap: 12px;
}
nav[role='tablist'] {
	display: flex;
	gap: 4px;
	padding: 4px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-control);
}
nav[role='tablist'] button {
	height: 28px;
	padding: 0 12px;
	border: 0;
	border-radius: calc(8px * var(--ui-round, 1));
	background: none;
	color: var(--figma-text-soft);
	font-family: var(--ui-font), sans-serif;
	font-size: calc(13px * var(--ui-text, 1));
	font-weight: 500;
	white-space: nowrap;
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base);
}
nav[role='tablist'] button:hover {
	background: var(--tone-raised);
}
nav[role='tablist'] button[aria-selected='true'] {
	background: color-mix(in srgb, var(--figma-accent) 24%, transparent);
	color: var(--tone-danger);
}
form {
	display: flex;
	flex-wrap: wrap;
	gap: 8px;
}
.catalog-search {
	display: flex;
	flex: 1 1 200px;
	align-items: center;
	gap: 8px;
	min-width: 0;
	height: 36px;
	padding: 0 12px;
	border: 1px solid transparent;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-muted);
	cursor: text;
	transition: border-color var(--motion-base);
}
.catalog-search:focus-within {
	border-color: var(--figma-accent);
}
.catalog-search svg {
	flex: none;
}
.catalog-search input {
	flex: 1;
	min-width: 0;
	padding: 0;
	border: 0;
	outline: none;
	background: none;
	color: var(--figma-text);
	font: inherit;
	font-size: calc(13px * var(--ui-text, 1));
}
.catalog-search input:focus-visible {
	outline: none;
	box-shadow: none;
}
.catalog-search button {
	display: grid;
	padding: 4px;
	border: 0;
	background: none;
	color: inherit;
	cursor: pointer;
}
.catalog-search button:hover {
	color: var(--figma-text);
}
.catalog-controls {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	gap: 8px;
}
.catalog-select {
	position: relative;
	color: var(--figma-muted);
}
.catalog-select > svg {
	position: absolute;
	z-index: 1;
	top: 11px;
	left: 12px;
	pointer-events: none;
}
.catalog-select :deep(.select-trigger) {
	max-width: 220px;
	height: 36px;
	padding: 0 14px 0 34px;
	border-radius: calc(12px * var(--ui-round, 1));
	color: var(--figma-text-soft);
	font-size: calc(12px * var(--ui-text, 1));
}
.catalog-select :deep(.select-trigger span) {
	overflow: hidden;
	text-overflow: ellipsis;
}
.catalog-filters-button {
	display: none;
	align-items: center;
	gap: 8px;
	height: 36px;
	padding: 0 14px;
	border: 0;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text-soft);
	font: inherit;
	font-size: calc(12px * var(--ui-text, 1));
	cursor: pointer;
}
.catalog-filters-button i {
	width: 6px;
	height: 6px;
	border-radius: 50%;
	background: var(--figma-accent);
}
@media (max-width: 1000px) {
	.catalog-filters-button {
		display: flex;
	}
}
.catalog-list {
	display: grid;
	gap: 8px;
	transition: opacity var(--motion-base);
}
.catalog-list.stale {
	opacity: 0.45;
}
.catalog-skeleton {
	height: 120px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.catalog-skeleton.tall {
	height: 260px;
}
.catalog-head ~ :deep(.operation-panel) {
	margin: 0 0 12px;
}
.catalog-footer {
	display: flex;
	align-items: center;
	justify-content: space-between;
	min-height: 32px;
	margin-top: 16px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.catalog-footer p {
	margin: 0;
}
.catalog-back {
	display: inline-flex;
	align-items: center;
	align-self: flex-start;
	gap: 8px;
	margin: 4px 0 16px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	transition: color var(--motion-base);
}
.catalog-back:hover {
	color: var(--figma-text);
}
.catalog-back svg {
	transform: rotate(180deg);
}
</style>
