<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { operationTitle, operationMessage } from '../operation-labels'
import AppIcon from './AppIcon.vue'
import OperationPanel from './OperationPanel.vue'
import InstanceIcon from './InstanceIcon.vue'
import ProjectDetail from './catalog/ProjectDetail.vue'
import ProjectRow from './catalog/ProjectRow.vue'
import SelectMenu from './ui/SelectMenu.vue'
import { usePageLoading } from '../loading-bar'
import { notify } from '../notifications'
import {
	gameApi,
	compatibleVersions,
	displayError,
	loaderNames,
	type ContentKind,
	type SearchHit,
	type SearchResult,
	type Project,
	type ProjectVersion,
	type Instance,
	type GameVersion,
	type Loader,
} from '../game-api'
import { operationPercent, type GameOperations } from '../game-operations'
import { formatCount, parseLauncherRoute } from '../routes'

const props = defineProps<{
	detail: string | null
	operations: GameOperations
	releaseChannel: 'stable' | 'beta'
}>()
const kind = ref<ContentKind>('mod')
const query = ref('')
const category = ref('')
const gameVersion = ref('')
const loader = ref('')
const sort = ref('relevance')
const offset = ref(0)
const limit = 20
const result = ref<SearchResult>({ hits: [], offset: 0, total_hits: 0 })
const loading = ref(false)
const detailLoading = ref(false)
usePageLoading(computed(() => loading.value || detailLoading.value))
const busy = ref(false)
const error = ref('')
const categories = ref<string[]>([])
const gameVersions = ref<GameVersion[]>([])
const instances = ref<Instance[]>([])
const project = ref<Project | null>(null)
const versions = ref<ProjectVersion[]>([])
const target = ref('')
const selectedVersion = ref('')
const installName = ref('')
const installDialog = ref<HTMLDialogElement | null>(null)
const selectedHit = ref<SearchHit | null>(null)
let searchGeneration = 0
let detailGeneration = 0
let alive = true
function dismissError() {
	error.value = ''
	props.operations.clearError()
}
function resetFilters() {
	query.value = ''
	category.value = ''
	if (target.value) return applyInstanceFilter()
	loader.value = ''
	gameVersion.value = ''
	void search(true)
}
function applyInstanceFilter() {
	const instance = targetInstance.value
	if (instance && kind.value === 'modpack') {
		kind.value = 'mod'
		void loadTaxonomy()
	}
	gameVersion.value = instance?.game_version || ''
	loader.value =
		kind.value !== 'mod' || instance?.loader === 'vanilla' ? '' : instance?.loader || ''
	void search(true)
}
const targetInstance = computed(() =>
	instances.value.find((instance) => instance.id === target.value),
)
const compatible = computed(() =>
	compatibleVersions(versions.value, targetInstance.value, project.value?.project_type),
)
const availableVersions = computed(() =>
	(project.value?.project_type === 'modpack' ? versions.value : compatible.value).filter(
		(version) => props.releaseChannel === 'beta' || version.version_type === 'release',
	),
)
const compatibleTargets = computed(() =>
	instances.value.filter(
		(instance) =>
			!['running', 'installing'].includes(instance.status) &&
			compatibleVersions(versions.value, instance, project.value?.project_type).length > 0,
	),
)
const selectedVersionInfo = computed(() =>
	availableVersions.value.find((version) => version.id === selectedVersion.value),
)
const pageNumber = computed(() => Math.floor(offset.value / limit) + 1)
const pages = computed(() => Math.max(1, Math.ceil(result.value.total_hits / limit)))
const loaders: Loader[] = ['fabric', 'forge', 'neoforge', 'quilt']
const kinds = computed(() =>
	(
		[
			{ value: 'mod', label: 'Моды' },
			{ value: 'modpack', label: 'Модпаки' },
			{ value: 'resourcepack', label: 'Наборы ресурсов' },
			{ value: 'shader', label: 'Шейдеры' },
		] as const
	).filter((item) => item.value !== 'modpack' || !target.value),
)
const sorts = [
	{ value: 'newest', label: 'Сначала новые' },
	{ value: 'relevance', label: 'По актуальности' },
	{ value: 'downloads', label: 'По загрузкам' },
	{ value: 'updated', label: 'По обновлению' },
] as const
const instanceOptions = computed(() => [
	{ value: '', label: 'Все сборки' },
	...instances.value.map((item) => ({ value: item.id, label: item.name })),
])
const versionOptions = computed(() => [
	{ value: '', label: 'Все версии' },
	...gameVersions.value.map((item) => ({ value: item.id, label: item.id })),
])
const loaderOptions = [
	{ value: '', label: 'Все загрузчики' },
	...loaders.map((value) => ({ value, label: loaderNames[value] })),
]
const categoryOptions = computed(() => [
	{ value: '', label: 'Все категории' },
	...categories.value.map((value) => ({ value, label: value })),
])
const filtered = computed(
	() =>
		!!query.value || !!category.value || (!target.value && (!!gameVersion.value || !!loader.value)),
)
/** Projects that the selected instance already contains. */
const installed = ref(new Set<string>())
async function loadInstalled() {
	const id = target.value
	const content = id ? await gameApi.content(id).catch(() => []) : []
	if (alive && id === target.value)
		installed.value = new Set(content.flatMap((item) => item.project_id || []))
}
// Typing searches by itself; every other filter searches at once.
let typing: ReturnType<typeof setTimeout> | undefined
function typed() {
	clearTimeout(typing)
	typing = setTimeout(() => void search(true), 350)
}
function isContentKind(value: string): value is ContentKind {
	return value === 'mod' || value === 'modpack' || value === 'resourcepack' || value === 'shader'
}
function syncFilters() {
	const params = new URLSearchParams(location.hash.split('?')[1] || '')
	const contentType = params.get('type')
	kind.value =
		contentType === 'modpack' || contentType === 'resourcepack' || contentType === 'shader'
			? contentType
			: 'mod'
	query.value = params.get('q') || ''
	category.value = params.get('category') || ''
	gameVersion.value = params.get('version') || ''
	loader.value = params.get('loader') || ''
	sort.value = params.get('sort') || 'relevance'
	offset.value = Math.max(0, Number.parseInt(params.get('offset') || '0', 10) || 0)
	target.value = params.get('instance') || ''
}
function filterHash(detail: string | null = null) {
	const params = new URLSearchParams()
	if (kind.value !== 'mod') params.set('type', kind.value)
	if (query.value) params.set('q', query.value)
	if (category.value) params.set('category', category.value)
	if (gameVersion.value) params.set('version', gameVersion.value)
	if (loader.value) params.set('loader', loader.value)
	if (sort.value !== 'relevance') params.set('sort', sort.value)
	if (offset.value) params.set('offset', String(offset.value))
	if (target.value) params.set('instance', target.value)
	return `#/content${detail ? `/${detail}` : ''}${params.size ? `?${params}` : ''}`
}
async function search(reset = false) {
	clearTimeout(typing)
	if (reset) offset.value = 0
	const generation = ++searchGeneration
	loading.value = true
	error.value = ''
	if (!props.detail) history.replaceState(null, '', filterHash())
	try {
		const next = await gameApi.search({
			query: query.value.trim(),
			kind: kind.value,
			category: category.value || null,
			game_version: gameVersion.value || null,
			loader: loader.value || null,
			sort: sort.value,
			channel: props.releaseChannel,
			offset: offset.value,
			limit,
		})
		if (alive && generation === searchGeneration) result.value = next
	} catch (reason) {
		if (alive && generation === searchGeneration) error.value = displayError(reason)
	} finally {
		if (alive && generation === searchGeneration) loading.value = false
	}
}
async function loadTaxonomy() {
	try {
		const values = await gameApi.categories(kind.value)
		if (alive) categories.value = values
	} catch {
		categories.value = []
	}
}
async function setKind(value: ContentKind) {
	if (kind.value === value) return
	kind.value = value
	category.value = ''
	loader.value = ''
	await loadTaxonomy()
	if (target.value) applyInstanceFilter()
	else await search(true)
}
async function loadProject(id: string) {
	const generation = ++detailGeneration
	detailLoading.value = true
	error.value = ''
	project.value = null
	versions.value = []
	selectedVersion.value = ''
	try {
		const [nextProject, nextVersions, nextInstances] = await Promise.all([
			gameApi.project(id),
			gameApi.versions(id),
			gameApi.instances(),
		])
		if (!alive || generation !== detailGeneration) return
		if (isContentKind(nextProject.project_type)) kind.value = nextProject.project_type
		project.value = nextProject
		versions.value = nextVersions
		instances.value = nextInstances
		installName.value = nextProject.title
		// Keep the instance selected by the user; never silently install into another one.
		if (!target.value) target.value = compatibleTargets.value[0]?.id || ''
		selectedVersion.value = availableVersions.value[0]?.id || ''
	} catch (reason) {
		if (alive && generation === detailGeneration) error.value = displayError(reason)
	} finally {
		if (alive && generation === detailGeneration) detailLoading.value = false
	}
}
async function prepareInstall(hit: SearchHit) {
	selectedHit.value = hit
	installDialog.value?.showModal()
	await loadProject(hit.project_id)
}
async function install() {
	const currentProject = project.value
	if (
		currentProject &&
		(!isContentKind(currentProject.project_type) || currentProject.project_type !== kind.value)
	) {
		error.value = 'Установка этого типа контента пока недоступна.'
		return
	}
	if (!currentProject || !selectedVersion.value || !selectedVersionInfo.value) {
		error.value = 'Выберите совместимую версию проекта.'
		return
	}
	if (currentProject.project_type !== 'modpack' && !targetInstance.value) {
		error.value = 'Выберите сборку для установки.'
		return
	}
	busy.value = true
	error.value = ''
	try {
		const jobId =
			currentProject.project_type === 'modpack'
				? await gameApi.installModpack(
						currentProject.id,
						selectedVersion.value,
						installName.value.trim() || currentProject.title,
					)
				: await gameApi.installContent(
						target.value,
						currentProject.id,
						selectedVersion.value,
						kind.value,
					)
		await props.operations.track(jobId)
		installDialog.value?.close()
		notify({ type: 'info', text: 'Установка началась. Файлы проверяются по хешам.' })
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		busy.value = false
	}
}
async function changePage(delta: number) {
	offset.value = Math.max(0, offset.value + delta * limit)
	await search()
	document.getElementById('main-content')?.scrollTo({ top: 0 })
}
function openInstallDialog() {
	selectedHit.value = null
	installDialog.value?.showModal()
}
async function openTargetFolder() {
	if (!targetInstance.value) return
	try {
		await gameApi.openFolder(targetInstance.value.id)
		notify({
			type: 'info',
			text: 'Открыта папка сборки. После добавления файлов обновите список на её странице.',
		})
	} catch (reason) {
		error.value = displayError(reason)
	}
}
function onHash() {
	if (
		!parseLauncherRoute(location.hash).detail &&
		parseLauncherRoute(location.hash).page === 'content'
	) {
		syncFilters()
		if (target.value) applyInstanceFilter()
		else void search()
	}
}
// A finished job may have added projects to the selected instance.
watch(
	() => props.operations.active.value.length,
	(count, previous) => {
		if (count < previous) void loadInstalled()
	},
)
watch(target, () => {
	void loadInstalled()
	selectedVersion.value = availableVersions.value[0]?.id || ''
})
watch(
	() => props.detail,
	(id) => {
		if (id) void loadProject(id)
		else {
			project.value = null
			selectedHit.value = null
			syncFilters()
			void search()
		}
	},
)
onMounted(() => {
	syncFilters()
	window.addEventListener('hashchange', onHash)
	void loadTaxonomy()
	void gameApi
		.gameVersions()
		.then((values) => {
			if (alive) gameVersions.value = values.filter((value) => value.type === 'release')
		})
		.catch(() => {})
	if (props.detail) void loadProject(props.detail)
	else
		void gameApi
			.instances()
			.then((values) => {
				if (alive) instances.value = values
			})
			.catch(() => {})
			.finally(() => {
				if (!alive) return
				if (target.value) applyInstanceFilter()
				else void search()
			})
})
onUnmounted(() => {
	alive = false
	clearTimeout(typing)
	searchGeneration++
	detailGeneration++
	window.removeEventListener('hashchange', onHash)
})
</script>

<template>
	<section class="catalog" :class="{ 'catalog-project': !!detail }">
		<header v-if="!detail" class="catalog-head">
			<nav role="tablist" aria-label="Тип контента">
				<button
					v-for="item in kinds"
					:key="item.value"
					role="tab"
					:aria-selected="kind === item.value"
					@click="setKind(item.value)"
				>
					{{ item.label }}
				</button>
			</nav>
			<form @submit.prevent="search(true)">
				<input
					v-model="query"
					type="search"
					aria-label="Поиск проектов"
					placeholder="Поиск"
					autocomplete="off"
					@input="typed"
					@keydown.esc="resetFilters"
				/>
				<button v-if="target" type="button" @click="openTargetFolder">
					<img src="/figma/8c998.svg" width="15" height="15" alt="" />Добавить файлы
				</button>
				<button class="primary">
					<img src="/figma/02d89.svg" width="15" height="15" alt="" />Найти проекты
				</button>
			</form>
			<div class="catalog-filters">
				<SelectMenu
					v-model="sort"
					label="Сортировка"
					:options="sorts"
					@update:model-value="search(true)"
				/>
				<SelectMenu
					v-model="target"
					label="Сборка"
					:options="instanceOptions"
					neutral=""
					@update:model-value="applyInstanceFilter"
				/>
				<template v-if="!target">
					<SelectMenu
						v-model="gameVersion"
						label="Версия Minecraft"
						:options="versionOptions"
						neutral=""
						@update:model-value="search(true)"
					/>
					<SelectMenu
						v-if="kind === 'mod' || kind === 'modpack'"
						v-model="loader"
						label="Загрузчик"
						:options="loaderOptions"
						neutral=""
						@update:model-value="search(true)"
					/>
				</template>
				<SelectMenu
					v-model="category"
					label="Категория"
					:options="categoryOptions"
					neutral=""
					@update:model-value="search(true)"
				/>
				<Transition name="fade">
					<button v-if="filtered" class="library-reset" @click="resetFilters">
						<AppIcon name="close" :size="12" />Сбросить
					</button>
				</Transition>
			</div>
		</header>
		<div
			v-if="(error || operations.error.value) && !installDialog?.open"
			class="banner error inline-banner"
			role="alert"
		>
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
			<p class="catalog-count" role="status">
				{{ loading ? 'Ищем проекты…' : `Найдено: ${formatCount(result.total_hits)}` }}
				<span>Modrinth</span>
			</p>
			<div v-if="loading && !result.hits.length" class="catalog-list" aria-hidden="true">
				<i v-for="index in 6" :key="index" class="catalog-skeleton" />
			</div>
			<div v-else-if="error && !result.hits.length" class="empty-state compact-empty">
				<AppIcon name="wifi" :size="35" />
				<h2>Каталог пока недоступен</h2>
				<p>Проверь подключение к сети и попробуй снова.</p>
				<button class="button secondary" @click="search()">
					Повторить<AppIcon name="refresh" :size="16" />
				</button>
			</div>
			<div v-else-if="!result.hits.length" class="empty-state compact-empty">
				<AppIcon name="game" :size="35" />
				<h2>Ничего не нашлось</h2>
				<p>Попробуй другой запрос или убери часть фильтров.</p>
				<button class="button secondary" @click="resetFilters">Сбросить фильтры</button>
			</div>
			<div v-else class="catalog-list" :class="{ stale: loading }" :aria-busy="loading">
				<ProjectRow
					v-for="hit in result.hits"
					:key="hit.project_id"
					:hit="hit"
					:href="filterHash(hit.project_id)"
					:busy="busy || detailLoading"
					:installed="installed.has(hit.project_id)"
					:game-version="gameVersion"
					@install="prepareInstall(hit)"
				/>
			</div>
			<nav
				v-if="pages > 1 && result.hits.length"
				class="catalog-pages"
				aria-label="Страницы каталога"
			>
				<button class="settings-button" :disabled="loading || offset === 0" @click="changePage(-1)">
					Назад</button
				><span>{{ pageNumber }} / {{ pages }}</span
				><button
					class="settings-button"
					:disabled="loading || offset + limit >= result.total_hits"
					@click="changePage(1)"
				>
					Далее
				</button>
			</nav>
			<a v-if="targetInstance" class="catalog-target" :href="`#/library/${targetInstance.id}`">
				<InstanceIcon :src="targetInstance.icon" />
				<span
					><strong>{{ targetInstance.name }}</strong
					><small
						>{{ loaderNames[targetInstance.loader] }} {{ targetInstance.game_version }}</small
					></span
				>
			</a>
		</template>
		<template v-else>
			<a class="catalog-back" :href="filterHash()"
				><AppIcon name="arrow" :size="14" />Вернуться к каталогу</a
			>
			<div v-if="detailLoading" class="catalog-list" role="status" aria-label="Загружаем проект">
				<i class="catalog-skeleton" /><i class="catalog-skeleton tall" />
			</div>
			<ProjectDetail
				v-else-if="project"
				:project="project"
				:versions="versions"
				:busy="busy"
				@install="openInstallDialog"
			/>
			<div v-else class="empty-state compact-empty">
				<AppIcon name="wifi" :size="35" />
				<h2>Проект не загрузился</h2>
				<button class="button secondary" @click="loadProject(detail)">
					Повторить<AppIcon name="refresh" :size="16" />
				</button>
			</div>
		</template>
		<dialog
			ref="installDialog"
			class="modal content-install-modal"
			aria-labelledby="install-content-title"
		>
			<button
				class="modal-close icon-button"
				aria-label="Закрыть установку"
				:disabled="busy"
				@click="installDialog?.close()"
			>
				<AppIcon name="close" />
			</button>
			<h2 id="install-content-title">
				{{ project?.title || selectedHit?.title || 'Установить проект' }}
			</h2>
			<div v-if="detailLoading" class="section-loading" role="status">
				<span class="spinner" />Проверяем доступные версии…
			</div>
			<form v-else-if="project" @submit.prevent="install">
				<p class="modal-intro">
					{{
						project.project_type === 'modpack'
							? 'Создадим отдельную сборку. Существующие миры и профили останутся на месте.'
							: 'Выбери совместимую сборку. Обязательные зависимости установятся вместе с модом.'
					}}
				</p>
				<template v-if="project.project_type === 'modpack'"
					><label for="modpack-name">Название новой сборки</label
					><input
						id="modpack-name"
						v-model="installName"
						name="modpack-name"
						autocomplete="off"
						maxlength="80"
						required /></template
				><template v-else
					><label for="target-instance">Сборка для установки</label>
					<p v-if="targetInstance">
						{{ targetInstance.name }} · {{ targetInstance.game_version }} ·
						{{ loaderNames[targetInstance.loader] }}
					</p>
					<select v-else id="target-instance" v-model="target" :disabled="busy" required>
						<option v-if="!compatibleTargets.length" value="">Нет совместимых сборок</option>
						<option v-for="instance in compatibleTargets" :key="instance.id" :value="instance.id">
							{{ instance.name }} · {{ instance.game_version }} · {{ loaderNames[instance.loader] }}
						</option>
					</select>
					<p v-if="!compatibleTargets.length" class="compatibility-warning">
						В библиотеке нет совместимой сборки. Создай профиль с подходящим Minecraft и
						загрузчиком.
					</p>
					<a
						v-if="!compatibleTargets.length"
						class="button secondary full-width"
						href="#/library"
						@click="installDialog?.close()"
						>Открыть библиотеку</a
					></template
				><label class="field-label-spaced" for="project-version">Версия проекта</label
				><select
					id="project-version"
					v-model="selectedVersion"
					:disabled="busy || !availableVersions.length"
					required
				>
					<option v-if="!availableVersions.length" value="">
						Нет подходящей стабильной версии
					</option>
					<option v-for="version in availableVersions" :key="version.id" :value="version.id">
						{{ version.version_number }} · {{ version.game_versions.join(', ')
						}}{{ version.version_type === 'release' ? '' : ` · ${version.version_type}` }}
					</option>
				</select>
				<p class="field-help">
					{{
						releaseChannel === 'stable'
							? 'Стабильный канал: только release-версии. Beta можно включить вручную в настройках.'
							: 'Beta-канал включён: доступны предварительные версии.'
					}}
				</p>
				<div v-if="selectedVersionInfo" class="dependency-summary">
					<AppIcon name="shield" :size="19" />
					<p>
						Файлы проверяются по хешам.<br />Обязательных зависимостей:
						{{
							selectedVersionInfo.dependencies.filter(
								(dependency) => dependency.dependency_type === 'required',
							).length
						}}
					</p>
				</div>
				<div v-if="error" class="banner error" role="alert">{{ error }}</div>
				<button
					class="button primary full-width"
					:disabled="busy || !selectedVersion || (project.project_type !== 'modpack' && !target)"
				>
					{{
						busy
							? 'Запускаем установку…'
							: project.project_type === 'modpack'
								? 'Установить модпак'
								: 'Установить в сборку'
					}}<AppIcon name="plus" :size="18" />
				</button>
			</form>
			<div v-else-if="error" class="banner error" role="alert">{{ error }}</div>
		</dialog>
	</section>
</template>

<style scoped>
.catalog {
	display: flex;
	flex-direction: column;
	min-height: 100%;
	padding: 15px 34px 0 35px;
}
.catalog-head nav {
	display: flex;
	flex-wrap: wrap;
	gap: 4px 19px;
	margin-bottom: 10px;
}
.catalog-head nav button {
	position: relative;
	padding: 2px 0 4px;
	border: 0;
	background: none;
	color: var(--figma-muted);
	font:
		400 calc(14px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition: color var(--motion-base);
}
.catalog-head nav button::after {
	position: absolute;
	right: 0;
	bottom: 0;
	left: 0;
	height: 1.5px;
	border-radius: 2px;
	background: currentColor;
	content: '';
	transform: scaleX(0);
	transition: transform var(--motion-slow) var(--ease-out-expo);
}
.catalog-head nav button:hover {
	color: var(--figma-text);
}
.catalog-head nav button[aria-selected='true'] {
	color: var(--figma-accent);
}
.catalog-head nav button[aria-selected='true']::after {
	transform: none;
}
.catalog-head form {
	display: flex;
	gap: 10px;
}
.catalog-head form input {
	flex: 1;
	min-width: 0;
	height: 26px;
	padding: 0 12px;
	border: 1px solid transparent;
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	font-size: calc(12px * var(--ui-text, 1));
}
.catalog-head form input:focus {
	border-color: var(--figma-accent);
	outline: none;
}
.catalog-head form button {
	display: flex;
	flex: none;
	align-items: center;
	gap: 9px;
	height: 26px;
	padding: 0 16px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--tone-label);
	font:
		400 calc(11px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		transform var(--motion-base);
}
.catalog-head form button:hover {
	background: var(--tone-raised);
}
.catalog-head form button.primary {
	background: var(--figma-accent);
	color: #fff;
}
.catalog-head form button.primary:hover {
	background: var(--tone-accent-hover);
}
.catalog-head form button:active {
	transform: scale(0.97);
}
.catalog-filters {
	display: flex;
	flex-wrap: wrap;
	gap: 8px;
	margin-top: 9px;
}
.catalog-count {
	display: flex;
	justify-content: space-between;
	margin: 14px 2px 8px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.catalog-list {
	display: grid;
	gap: 10px;
	transition: opacity var(--motion-base);
}
.catalog-list.stale {
	opacity: 0.45;
}
.catalog-skeleton {
	height: 80px;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-control);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.catalog-skeleton.tall {
	height: 260px;
}
.catalog-pages {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 16px;
	margin-top: 18px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.catalog::after {
	flex: none;
	height: 24px;
	content: '';
}
.catalog-target {
	position: sticky;
	z-index: 2;
	bottom: 0;
	display: flex;
	align-items: center;
	gap: 10px;
	margin: auto -2px 0;
	padding: 22px 2px 18px;
	background: linear-gradient(transparent, var(--figma-panel) 28%);
}
.catalog-target :deep(img) {
	width: 43px;
	height: 43px;
	border-radius: calc(10px * var(--ui-round, 1));
	object-fit: cover;
}
.catalog-target strong,
.catalog-target small {
	display: block;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 400;
	line-height: 18px;
}
.catalog-target small {
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
}
.catalog-back {
	display: inline-flex;
	align-items: center;
	align-self: flex-start;
	gap: 8px;
	margin: 6px 0 14px;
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
