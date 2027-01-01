<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { ChevronLeft, ChevronRight, Ellipsis } from 'lucide-vue-next'
import { pageButtons } from '../../catalog/filters'

const props = defineProps<{ page: number; count: number }>()
const emit = defineEmits<{ go: [page: number] }>()
const buttons = computed(() => pageButtons(props.page, props.count))
/** Index of the gap that shows a field for a page number. */
const asking = ref(-1)
const wanted = ref<number | ''>('')
const field = ref<HTMLInputElement[]>([])
async function ask(index: number) {
	asking.value = index
	wanted.value = ''
	await nextTick()
	field.value[0]?.focus()
}
function submit() {
	const page = Number(wanted.value)
	asking.value = -1
	if (Number.isInteger(page) && page >= 1) emit('go', Math.min(page, props.count))
}
</script>

<template>
	<nav v-if="count > 1" class="catalog-pages" aria-label="Страницы каталога">
		<button v-if="page > 1" aria-label="Предыдущая страница" @click="emit('go', page - 1)">
			<ChevronLeft :size="15" aria-hidden="true" />
		</button>
		<template v-for="(item, index) in buttons" :key="`${item}-${index}`">
			<form v-if="item === null && asking === index" @submit.prevent="submit">
				<input
					ref="field"
					v-model="wanted"
					type="number"
					min="1"
					:max="count"
					aria-label="Номер страницы"
					@blur="asking = -1"
					@keydown.esc.stop="asking = -1"
				/>
			</form>
			<button v-else-if="item === null" aria-label="Перейти на страницу" @click="ask(index)">
				<Ellipsis :size="14" aria-hidden="true" />
			</button>
			<button
				v-else
				:aria-current="item === page ? 'page' : undefined"
				@click="item !== page && emit('go', item)"
			>
				{{ item }}
			</button>
		</template>
		<button v-if="page < count" aria-label="Следующая страница" @click="emit('go', page + 1)">
			<ChevronRight :size="15" aria-hidden="true" />
		</button>
	</nav>
</template>

<style scoped>
.catalog-pages {
	display: flex;
	align-items: center;
	gap: 2px;
	font-variant-numeric: tabular-nums;
}
button {
	display: grid;
	place-items: center;
	min-width: 32px;
	height: 32px;
	padding: 0 8px;
	border: 0;
	border-radius: calc(15px * var(--ui-round, 1));
	background: none;
	color: var(--figma-muted);
	font: inherit;
	font-size: calc(12px * var(--ui-text, 1));
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base);
}
button:hover {
	background: var(--tone-raised);
	color: var(--figma-text);
}
button[aria-current] {
	background: color-mix(in srgb, var(--figma-accent) 24%, transparent);
	color: var(--tone-danger);
	cursor: default;
}
input {
	width: 56px;
	height: 32px;
	padding: 0 8px;
	border: 1px solid var(--figma-accent);
	border-radius: calc(10px * var(--ui-round, 1));
	outline: none;
	background: var(--figma-control);
	color: var(--figma-text);
	font: inherit;
	font-size: calc(12px * var(--ui-text, 1));
}
</style>
