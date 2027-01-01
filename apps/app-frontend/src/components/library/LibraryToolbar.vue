<script setup lang="ts">
import { computed } from 'vue'
import AppIcon from '../AppIcon.vue'
import MenuIcon from '../ui/MenuIcon.vue'
import SelectMenu from '../ui/SelectMenu.vue'
import { vTooltip } from '../../tooltip'
import { loaderNames } from '../../game-api'
import { useInstanceActions } from '../../instance-actions'
import { library } from '../../library-store'
import {
	defaultLibraryFilter,
	gameVersions,
	hasActiveFilter,
	instanceLoaders,
	librarySorts,
	libraryStates,
	type LibraryFilter,
} from '../../library-view'

const filter = defineModel<LibraryFilter>({ required: true })
/** Grid, list or compact tiles; the choice is a saved personal setting. */
const view = defineModel<string>('view', { required: true })
const views = [
	{ value: 'grid', label: 'Сетка', icon: 'grid' },
	{ value: 'list', label: 'Список', icon: 'list' },
	{ value: 'compact', label: 'Мелкая сетка', icon: 'tiles' },
]
const { busy, create, importPack } = useInstanceActions()
// Only values that exist in the library are offered, so a filter can never be empty by design.
const loaders = computed(() => [
	{ value: 'all' as const, label: 'Все загрузчики' },
	...instanceLoaders(library.instances.value).map((value) => ({
		value,
		label: loaderNames[value],
	})),
])
const versions = computed(() => [
	{ value: 'all', label: 'Все версии' },
	...gameVersions(library.instances.value).map((value) => ({ value, label: value })),
])
function reset() {
	filter.value = { ...defaultLibraryFilter, sort: filter.value.sort }
}
</script>

<template>
	<div class="library-head">
		<h1>Библиотека</h1>
		<div class="library-search-row">
			<input
				v-model="filter.query"
				type="search"
				aria-label="Поиск сборок"
				placeholder="Поиск"
				@keydown.esc="filter.query = ''"
			/>
			<button
				id="create-instance-button"
				class="button primary library-create"
				:disabled="busy"
				@click="create"
			>
				+ Новая Сборка
			</button>
			<button class="library-import" :disabled="busy" @click="importPack()">Импорт</button>
		</div>
		<div class="library-filters" aria-label="Сортировка и фильтры">
			<SelectMenu v-model="filter.sort" label="Сортировка" :options="librarySorts" />
			<SelectMenu v-model="filter.loader" label="Загрузчик" :options="loaders" neutral="all" />
			<SelectMenu
				v-model="filter.version"
				label="Версия Minecraft"
				:options="versions"
				neutral="all"
			/>
			<SelectMenu v-model="filter.state" label="Состояние" :options="libraryStates" neutral="all" />
			<Transition name="fade">
				<button v-if="hasActiveFilter(filter)" class="library-reset" @click="reset">
					<AppIcon name="close" :size="12" />Сбросить
				</button>
			</Transition>
			<div class="library-views" role="group" aria-label="Вид библиотеки">
				<button
					v-for="entry in views"
					:key="entry.value"
					v-tooltip="entry.label"
					:class="{ selected: view === entry.value }"
					:aria-label="entry.label"
					:aria-pressed="view === entry.value"
					@click="view = entry.value"
				>
					<MenuIcon :name="entry.icon" :size="15" />
				</button>
			</div>
		</div>
	</div>
</template>
