<!--
	The instance list is adapted from Modrinth App:
	apps/app-frontend/src/components/ui/QuickInstanceSwitcher.vue and NavButton.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: shared library store instead of vue-query, the list
	scrolls instead of being cut to the window height, UrodLauncher icons and menu.
-->
<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import AppIcon from '../AppIcon.vue'
import MenuIcon from '../ui/MenuIcon.vue'
import InstanceIcon from '../InstanceIcon.vue'
import { loaderNames, statusLabel, type Instance } from '../../game-api'
import { useInstanceActions } from '../../instance-actions'
import { useInstanceMenu } from '../../instance-menu-host'
import { library } from '../../library-store'
import { vTooltip } from '../../tooltip'
import type { Page } from '../../routes'

const props = defineProps<{
	page: Page
	detail: string | null
	navigation: { id: Page; label: string }[]
	createLabel: string
	/** Where tooltips open, away from the window edge. */
	side: 'left' | 'right'
}>()
const emit = defineEmits<{ navigate: [page: Page]; console: []; search: [] }>()
const { quick, loading } = library
const actions = useInstanceActions()
const menu = useInstanceMenu()
const list = ref<HTMLElement | null>(null)
const icons: Record<Page, string> = {
	library: '/figma/f1283.svg',
	content: '/figma/332c7.svg',
	accounts: '/figma/03486.svg',
	skins: '/figma/03486.svg',
	gallery: '/figma/df15d.svg',
	settings: '/figma/fd48a.svg',
}
const isActive = (instance: Instance) => props.page === 'library' && props.detail === instance.id
function describe(instance: Instance) {
	const state = actions.isBusy(instance.id) ? 'Выполняется операция' : statusLabel(instance.status)
	return `${loaderNames[instance.loader]} ${instance.game_version} · ${state}`
}
/** Arrow keys move between the buttons of the rail, as in a toolbar. */
function arrows(event: KeyboardEvent) {
	if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
	const items = [
		...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[data-rail]'),
	]
	const index = items.indexOf(document.activeElement as HTMLElement)
	if (index < 0) return
	event.preventDefault()
	const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: items.length - 1 }[
		event.key
	]!
	items[(next + items.length) % items.length].focus()
}
watch(
	() => [props.detail, quick.value.length],
	async () => {
		await nextTick()
		list.value
			?.querySelector('.rail-instance.active')
			?.scrollIntoView({ block: 'nearest', behavior: 'smooth' })
	},
)
</script>

<template>
	<nav class="app-sidebar" aria-label="Основная навигация" @keydown="arrows">
		<a
			v-for="item in navigation.filter((entry) => entry.id !== 'settings')"
			:key="item.id"
			v-tooltip="{ text: item.label, side }"
			data-rail
			class="rail-button"
			:href="`#/${item.id}`"
			:class="{ active: page === item.id && !(item.id === 'library' && detail) }"
			:aria-current="page === item.id ? 'page' : undefined"
			:aria-label="item.label"
			@click.prevent="emit('navigate', item.id)"
		>
			<i class="rail-icon" :style="{ '--icon': `url(${icons[item.id]})` }" />
		</a>
		<hr class="rail-divider" />
		<div ref="list" class="rail-scroll">
			<TransitionGroup name="quick-instance" tag="div" class="rail-instances">
				<div v-for="instance in quick" :key="instance.id" class="rail-slot">
					<a
						v-tooltip="{ text: instance.name, detail: describe(instance), side }"
						data-rail
						class="rail-button rail-instance"
						:href="`#/library/${instance.id}`"
						:class="{ active: isActive(instance), running: instance.status === 'running' }"
						:aria-current="isActive(instance) ? 'page' : undefined"
						:aria-label="`${instance.name}, ${describe(instance)}`"
						@contextmenu="menu.open($event, instance)"
					>
						<InstanceIcon :src="instance.icon" />
						<span v-if="actions.isBusy(instance.id)" class="rail-progress" aria-hidden="true" />
						<span
							v-else-if="instance.status === 'running'"
							class="rail-running"
							aria-hidden="true"
						/>
					</a>
				</div>
			</TransitionGroup>
			<template v-if="loading">
				<span v-for="index in 3" :key="index" class="rail-skeleton" aria-hidden="true" />
			</template>
		</div>
		<button
			v-tooltip="{ text: createLabel, side }"
			data-rail
			class="rail-button"
			:aria-label="createLabel"
			@click="actions.create()"
		>
			<i class="rail-icon" style="--icon: url('/figma/319d1.svg')" />
		</button>
		<div class="rail-bottom">
			<button
				v-tooltip="{ text: 'Быстрый поиск', detail: 'Ctrl+K', side }"
				data-rail
				class="rail-button"
				aria-label="Быстрый поиск"
				@click="emit('search')"
			>
				<MenuIcon name="search" :size="19" />
			</button>
			<button
				v-tooltip="{ text: 'Debug Console', side }"
				data-rail
				class="rail-button"
				aria-label="Открыть Debug Console"
				@click="emit('console')"
			>
				<AppIcon name="wrench" :size="19" />
			</button>
			<a
				v-for="item in navigation.filter((entry) => entry.id === 'settings')"
				:key="item.id"
				v-tooltip="{ text: item.label, side }"
				data-rail
				class="rail-button"
				href="#/settings"
				:class="{ active: page === 'settings' }"
				:aria-current="page === 'settings' ? 'page' : undefined"
				:aria-label="item.label"
				@click.prevent="emit('navigate', 'settings')"
			>
				<i class="rail-icon" :style="{ '--icon': `url(${icons.settings})` }" />
			</a>
		</div>
	</nav>
</template>
