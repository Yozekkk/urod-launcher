<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { X } from 'lucide-vue-next'
import type { CategoryTag, GameVersion, Instance } from '../../game-api'
import {
	hasFilters,
	lockedValue,
	toggleTag,
	type CatalogFilters,
	type Lock,
} from '../../catalog/filters'
import { catalogLoaders, groupCategories, tagName } from '../../catalog/tags'
import SettingsSwitch from '../settings/SettingsSwitch.vue'
import FilterSection from './FilterSection.vue'

const props = defineProps<{
	filters: CatalogFilters
	instance?: Instance
	gameVersions: GameVersion[]
	categories: CategoryTag[]
}>()
const emit = defineEmits<{ change: [patch: Partial<CatalogFilters>]; reset: []; close: [] }>()
const allVersions = ref(false)
// Modrinth opens categories and keeps long lists closed; a filter of the instance is always shown.
const opened = reactive<Record<string, boolean>>({})
const isOpen = (id: string) =>
	opened[id] ?? (!['version', 'loader'].includes(id) || !!locks.value[id as Lock])
const locks = computed(() => ({
	version: lockedValue(props.filters, props.instance, 'version'),
	loader: lockedValue(props.filters, props.instance, 'loader'),
}))
const groups = computed(() => groupCategories(props.categories))
const loaders = computed(() => catalogLoaders[props.filters.kind])
const options = (tags: string[]) => tags.map((value) => ({ value, label: tagName(value) }))
const versions = computed(() =>
	props.gameVersions
		.filter(
			({ id, type }) =>
				allVersions.value || type === 'release' || props.filters.versions.includes(id),
		)
		.map(({ id }) => ({ value: id, label: id })),
)
const flip = (list: string[], value: string) =>
	list.includes(value) ? list.filter((item) => item !== value) : [...list, value]
function toggle(field: 'categories' | 'loaders', tag: string, exclude: boolean) {
	const next = toggleTag(props.filters[field], props.filters.excluded, tag, exclude)
	emit('change', { [field]: next.included, excluded: next.excluded })
}
function setLock(lock: Lock, unlocked: boolean) {
	const rest = props.filters.unlocked.filter((item) => item !== lock)
	const field = lock === 'version' ? 'versions' : 'loaders'
	emit('change', { unlocked: unlocked ? [...rest, lock] : rest, [field]: [] })
}
</script>

<template>
	<div class="filter-panel">
		<header>
			<h2>Фильтры</h2>
			<button v-if="hasFilters(filters)" type="button" @click="emit('reset')">Сбросить</button>
			<button
				type="button"
				class="filter-panel-close"
				aria-label="Закрыть фильтры"
				@click="emit('close')"
			>
				<X :size="16" aria-hidden="true" />
			</button>
		</header>
		<div v-if="instance" class="filter-toggle">
			<span>Скрыть установленное</span>
			<SettingsSwitch
				:model-value="filters.hideInstalled"
				label="Скрыть установленное"
				@update:model-value="emit('change', { hideInstalled: $event })"
			/>
		</div>
		<FilterSection
			title="Версия игры"
			:open="isOpen('version')"
			:options="versions"
			:included="filters.versions"
			:locked="locks.version"
			:unlocked="!!instance"
			searchable
			@update:open="opened.version = $event"
			@toggle="(value) => emit('change', { versions: flip(filters.versions, value) })"
			@unlock="setLock('version', true)"
			@relock="setLock('version', false)"
		>
			<label class="filter-all">
				<input v-model="allVersions" type="checkbox" />Показывать все версии
			</label>
		</FilterSection>
		<FilterSection
			v-if="loaders.length"
			title="Загрузчик"
			:open="isOpen('loader')"
			:options="options(loaders)"
			:included="filters.loaders"
			:excluded="filters.excluded"
			:locked="locks.loader"
			:unlocked="filters.unlocked.includes('loader') && filters.kind === 'mod'"
			excludable
			colored
			@update:open="opened.loader = $event"
			@toggle="(value, exclude) => toggle('loaders', value, exclude)"
			@unlock="setLock('loader', true)"
			@relock="setLock('loader', false)"
		/>
		<FilterSection
			v-for="group in groups"
			:key="group.id"
			:title="group.title"
			:open="isOpen(group.id)"
			:options="options(group.tags)"
			:included="filters.categories.filter((tag) => group.tags.includes(tag))"
			:excluded="filters.excluded"
			excludable
			@update:open="opened[group.id] = $event"
			@toggle="(value, exclude) => toggle('categories', value, exclude)"
		/>
		<FilterSection
			v-if="filters.kind === 'mod' || filters.kind === 'modpack'"
			title="Среда"
			:open="isOpen('side')"
			:options="[
				{ value: 'client', label: 'Клиент' },
				{ value: 'server', label: 'Сервер' },
			]"
			:included="filters.environments"
			@update:open="opened.side = $event"
			@toggle="(value) => emit('change', { environments: flip(filters.environments, value) })"
		/>
		<FilterSection
			title="Сведения о проекте"
			:open="isOpen('license')"
			:options="[{ value: 'open', label: 'Открытый исходный код' }]"
			:included="filters.openSource ? ['open'] : []"
			@update:open="opened.license = $event"
			@toggle="emit('change', { openSource: !filters.openSource })"
		/>
	</div>
</template>

<style scoped>
.filter-panel {
	--platform-fabric: #dbb69b;
	--platform-quilt: #c796f9;
	--platform-forge: #959eef;
	--platform-neoforge: #f99e6b;
}
:global(:root[data-theme='light'] .filter-panel) {
	--platform-fabric: #8a7b71;
	--platform-quilt: #8b61b4;
	--platform-forge: #5b6197;
	--platform-neoforge: #b5623a;
}
header {
	display: flex;
	align-items: center;
	gap: 8px;
	min-height: 46px;
	padding: 8px 16px;
	border-bottom: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
}
h2 {
	flex: 1;
	margin: 0;
	font-size: calc(15px * var(--ui-text, 1));
	font-weight: 500;
}
header button {
	padding: 4px;
	border: 0;
	background: none;
	color: var(--figma-muted);
	font: inherit;
	font-size: calc(12px * var(--ui-text, 1));
	cursor: pointer;
	transition: color var(--motion-base);
}
header button:hover {
	color: var(--figma-text);
}
.filter-panel-close {
	display: none;
}
.filter-toggle {
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 12px;
	padding: 12px 16px;
	border-bottom: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	font-size: calc(13px * var(--ui-text, 1));
}
.filter-all {
	display: flex;
	align-items: center;
	gap: 8px;
	margin: 12px 8px 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	cursor: pointer;
}
.filter-all input {
	flex: none;
	width: 14px;
	height: 14px;
	margin: 0;
	accent-color: var(--figma-accent);
}
@media (max-width: 1000px) {
	.filter-panel-close {
		display: grid;
	}
}
</style>
