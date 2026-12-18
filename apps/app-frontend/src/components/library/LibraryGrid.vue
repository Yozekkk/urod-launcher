<script setup lang="ts">
import { computed } from 'vue'
import AppIcon from '../AppIcon.vue'
import InstanceCard from './InstanceCard.vue'
import { useInstanceActions } from '../../instance-actions'
import { library } from '../../library-store'
import {
	defaultLibraryFilter,
	hasActiveFilter,
	selectInstances,
	type LibraryFilter,
} from '../../library-view'
import type { OfficialUpdateStatus } from '../../models'

defineProps<{
	hasAccount: boolean
	officialUpdates: Record<string, OfficialUpdateStatus>
}>()
const filter = defineModel<LibraryFilter>({ required: true })
const { busy, create, importPack } = useInstanceActions()
const visible = computed(() => selectInstances(library.instances.value, filter.value))
</script>

<template>
	<TransitionGroup v-if="visible.length" name="cards" tag="div" class="instance-grid">
		<InstanceCard
			v-for="instance in visible"
			:key="instance.id"
			:instance="instance"
			:has-account="hasAccount"
			:update="officialUpdates[instance.id]"
		/>
	</TransitionGroup>
	<div v-else-if="hasActiveFilter(filter)" class="library-empty-state" role="status">
		<h2>Ничего не найдено</h2>
		<p>Измените запрос или сбросьте фильтры.</p>
		<button
			class="button secondary"
			@click="filter = { ...defaultLibraryFilter, sort: filter.sort }"
		>
			Сбросить фильтры
		</button>
	</div>
	<div v-else-if="!library.loaded.value" class="library-empty-state" role="alert">
		<h2>Не удалось загрузить сборки</h2>
		<p>Сами сборки на диске не изменены. Попробуйте ещё раз.</p>
		<button class="button secondary" @click="library.refresh()">Повторить</button>
	</div>
	<div v-else class="library-empty-state">
		<h2>Сборок пока нет</h2>
		<p>Создайте первую сборку, импортируйте готовую или найдите её в каталоге.</p>
		<div>
			<button class="button primary" :disabled="busy" @click="create">
				<AppIcon name="plus" :size="16" />Новая сборка
			</button>
			<button class="button secondary" :disabled="busy" @click="importPack">Импорт .mrpack</button>
			<a class="button secondary" href="#/content">Каталог</a>
		</div>
	</div>
</template>
