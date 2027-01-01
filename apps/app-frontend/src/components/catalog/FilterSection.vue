<!--
	Collapsible filter with include and exclude buttons. Structure and behaviour follow Modrinth's
	packages/ui/src/components/search/SearchSidebarFilter.vue and SearchFilterOption.vue
	(Copyright Rinth, Inc. and contributors, GPL-3.0-only). Rewritten for UrodLauncher in December 2026.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { Ban, Check, ChevronDown, LockOpen, RefreshCw, Search, X } from 'lucide-vue-next'
import { vTooltip } from '../../tooltip'
import TagIcon from './TagIcon.vue'

const props = defineProps<{
	title: string
	options: { value: string; label: string }[]
	included: string[]
	excluded?: string[]
	/** Offers «Исключить» next to every option. */
	excludable?: boolean
	searchable?: boolean
	/** Value taken from the selected instance; the options stay hidden until the user unlocks them. */
	locked?: string | null
	/** The user unlocked a filter of the instance and can return to it. */
	unlocked?: boolean
	colored?: boolean
}>()
const emit = defineEmits<{ toggle: [value: string, exclude: boolean]; unlock: []; relock: [] }>()
const open = defineModel<boolean>('open', { required: true })
const query = ref('')
const id = `filter-${Math.random().toString(36).slice(2, 9)}`
const visible = computed(() => {
	const text = query.value.trim().toLocaleLowerCase()
	return props.options.filter(
		(option) =>
			!text ||
			option.label.toLocaleLowerCase().includes(text) ||
			props.included.includes(option.value) ||
			!!props.excluded?.includes(option.value),
	)
})
const label = (value: string) =>
	props.options.find((option) => option.value === value)?.label || value
const known = computed(() => new Set(props.options.map((option) => option.value)))
const chosen = computed(() =>
	props.locked
		? [{ value: props.locked, not: false }]
		: [
				...props.included.map((value) => ({ value, not: false })),
				...(props.excluded || [])
					.filter((value) => known.value.has(value))
					.map((value) => ({ value, not: true })),
			],
)
</script>

<template>
	<section class="filter" :class="{ open }">
		<h3>
			<button
				type="button"
				:disabled="!!locked"
				:aria-expanded="open"
				:aria-controls="id"
				@click="open = !open"
			>
				{{ title }}<ChevronDown v-if="!locked" :size="16" aria-hidden="true" />
			</button>
		</h3>
		<div v-if="chosen.length && (!open || locked)" class="filter-chosen">
			<span v-for="item in chosen" :key="item.value"
				><Ban v-if="item.not" :size="10" aria-label="Исключено" />{{ label(item.value) }}</span
			>
			<button
				v-if="locked"
				v-tooltip="'Задано сборкой. Без фильтра появится то, что с ней не работает'"
				type="button"
				class="filter-unlock"
				@click="emit('unlock')"
			>
				<LockOpen :size="14" aria-hidden="true" />Снять
			</button>
		</div>
		<div v-if="!locked" :id="id" class="filter-body">
			<label v-if="searchable" class="filter-search">
				<Search :size="14" aria-hidden="true" />
				<input
					v-model="query"
					type="text"
					placeholder="Поиск"
					:aria-label="`${title}: поиск`"
					autocomplete="off"
					@keydown.esc.stop="query = ''"
				/>
				<button v-if="query" type="button" aria-label="Очистить поиск" @click="query = ''">
					<X :size="12" aria-hidden="true" />
				</button>
			</label>
			<ul :class="{ scroll: searchable }">
				<li
					v-for="option in visible"
					:key="option.value"
					:class="{
						included: included.includes(option.value),
						excluded: excluded?.includes(option.value),
					}"
				>
					<button
						type="button"
						class="filter-option"
						:aria-pressed="
							excluded?.includes(option.value) ? 'mixed' : included.includes(option.value)
						"
						@click="emit('toggle', option.value, false)"
					>
						<TagIcon
							:name="option.value"
							:style="colored ? { color: `var(--platform-${option.value}, currentColor)` } : {}"
						/>
						<span>{{ option.label }}</span>
						<Ban v-if="excluded?.includes(option.value)" :size="14" aria-hidden="true" />
						<Check v-else :size="14" aria-hidden="true" />
					</button>
					<button
						v-if="
							excludable && !excluded?.includes(option.value) && !included.includes(option.value)
						"
						v-tooltip="'Исключить'"
						type="button"
						class="filter-exclude"
						:aria-label="`Исключить: ${option.label}`"
						@click="emit('toggle', option.value, true)"
					>
						<Ban :size="14" aria-hidden="true" />
					</button>
				</li>
				<li v-if="!visible.length" class="filter-empty">Ничего не нашлось</li>
			</ul>
			<slot />
			<button v-if="unlocked" type="button" class="filter-relock" @click="emit('relock')">
				<RefreshCw :size="14" aria-hidden="true" />Вернуть фильтр сборки
			</button>
		</div>
	</section>
</template>

<style scoped>
.filter {
	border-bottom: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
}
.filter:last-child {
	border-bottom: 0;
}
h3 {
	margin: 0;
}
button {
	border: 0;
	background: none;
	color: inherit;
	font: inherit;
	cursor: pointer;
}
h3 button {
	display: flex;
	align-items: center;
	justify-content: space-between;
	width: 100%;
	padding: 12px 16px;
	color: var(--figma-text);
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
	text-align: left;
	transition: background-color var(--motion-base);
}
h3 button:disabled {
	cursor: default;
}
h3 button:hover:not(:disabled) {
	background: var(--tone-raised);
}
h3 svg {
	flex: none;
	color: var(--figma-muted);
	transition: transform var(--motion-slow) var(--ease-out-expo);
}
.open h3 svg {
	transform: rotate(180deg);
}
.filter-chosen {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	gap: 4px;
	margin: -4px 16px 12px;
}
.filter-chosen span {
	display: inline-flex;
	align-items: center;
	gap: 4px;
	padding: 2px 8px;
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-text-soft);
	font-size: calc(11px * var(--ui-text, 1));
}
.filter-chosen span svg {
	color: var(--tone-danger);
}
.filter-body {
	display: none;
	padding: 0 8px;
}
.open .filter-body {
	display: block;
	padding-bottom: 12px;
	animation: filter-open var(--motion-base) ease-out;
}
@keyframes filter-open {
	from {
		opacity: 0;
	}
}
ul {
	display: grid;
	gap: 2px;
	margin: 0;
	padding: 0;
	list-style: none;
}
ul.scroll {
	max-height: 232px;
	overflow-y: auto;
}
li {
	display: flex;
	gap: 2px;
	border-radius: calc(8px * var(--ui-round, 1));
}
.filter-option,
.filter-exclude {
	border-radius: calc(8px * var(--ui-round, 1));
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	transition:
		background-color var(--motion-base),
		color var(--motion-base),
		opacity var(--motion-base),
		transform var(--motion-base);
}
.filter-option {
	display: flex;
	flex: 1;
	align-items: center;
	gap: 8px;
	min-width: 0;
	min-height: 32px;
	padding: 4px 8px;
	text-align: left;
}
.filter-option span {
	flex: 1;
	min-width: 0;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.filter-option svg {
	flex: none;
}
.filter-option span + svg {
	opacity: 0;
	transition: opacity var(--motion-base);
}
.filter-option:hover,
.filter-exclude:hover {
	background: var(--tone-raised);
	color: var(--figma-text);
}
.filter-option:active {
	transform: scale(0.98);
}
.filter-option:hover span + svg,
.filter-option:focus-visible span + svg,
.included .filter-option span + svg,
.excluded .filter-option span + svg {
	opacity: 1;
}
.included {
	background: color-mix(in srgb, var(--figma-accent) 24%, transparent);
}
.included .filter-option {
	color: var(--figma-text);
}
.excluded {
	background: color-mix(in srgb, var(--tone-danger) 13%, transparent);
}
.excluded .filter-option {
	color: var(--figma-muted);
	text-decoration: line-through;
}
.excluded .filter-option span + svg {
	color: var(--tone-danger);
}
.filter-exclude {
	display: grid;
	flex: none;
	place-items: center;
	width: 32px;
	padding: 0;
	opacity: 0;
}
li:hover .filter-exclude,
.filter-exclude:focus-visible {
	opacity: 1;
}
.filter-exclude:hover {
	color: var(--tone-danger);
}
.filter-empty {
	padding: 8px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.filter-search {
	display: flex;
	align-items: center;
	gap: 8px;
	height: 32px;
	margin: 0 0 8px;
	padding: 0 8px;
	border: 1px solid transparent;
	border-radius: calc(8px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-muted);
}
.filter-search:focus-within {
	border-color: var(--figma-accent);
}
.filter-search input {
	flex: 1;
	min-width: 0;
	padding: 0;
	border: 0;
	outline: none;
	background: none;
	color: var(--figma-text);
	font: inherit;
	font-size: calc(12px * var(--ui-text, 1));
}
.filter-search button {
	display: grid;
	padding: 3px;
}
.filter-unlock,
.filter-relock {
	display: inline-flex;
	align-items: center;
	gap: 8px;
	min-height: 28px;
	padding: 0 12px;
	border-radius: calc(8px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-text);
	font-size: calc(12px * var(--ui-text, 1));
}
.filter-relock {
	margin: 8px 8px 0;
}
:is(.filter-unlock, .filter-relock):hover {
	background: var(--tone-hover);
}
</style>
