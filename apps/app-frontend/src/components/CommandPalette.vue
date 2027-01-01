<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import InstanceIcon from './InstanceIcon.vue'
import MenuIcon from './ui/MenuIcon.vue'
import { searchCommands, type Command } from '../commands'

const props = defineProps<{ commands: Command[] }>()
const dialog = ref<HTMLDialogElement | null>(null)
const list = ref<HTMLElement | null>(null)
const query = ref('')
const cursor = ref(0)
const results = computed(() => searchCommands(props.commands, query.value))

function open() {
	if (dialog.value?.open) return dialog.value.close()
	query.value = ''
	cursor.value = 0
	dialog.value?.showModal()
}
function choose(command: Command | undefined) {
	if (!command) return
	dialog.value?.close()
	command.run()
}
async function move(step: number) {
	if (!results.value.length) return
	cursor.value = (cursor.value + step + results.value.length) % results.value.length
	await nextTick()
	list.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' })
}
defineExpose({ open })
</script>

<template>
	<dialog
		ref="dialog"
		class="command-palette"
		aria-label="Быстрый поиск"
		@click.self="dialog?.close()"
	>
		<input
			v-model="query"
			type="text"
			role="combobox"
			aria-expanded="true"
			aria-controls="command-list"
			:aria-activedescendant="results.length ? `command-${cursor}` : undefined"
			aria-label="Найти сборку, раздел или действие"
			placeholder="Сборка, раздел или действие"
			autocomplete="off"
			spellcheck="false"
			@input="cursor = 0"
			@keydown.down.prevent="move(1)"
			@keydown.up.prevent="move(-1)"
			@keydown.enter.prevent="choose(results[cursor])"
		/>
		<div id="command-list" ref="list" role="listbox" aria-label="Результаты">
			<button
				v-for="(command, index) in results"
				:id="`command-${index}`"
				:key="command.id"
				role="option"
				tabindex="-1"
				:aria-selected="index === cursor"
				@pointermove="cursor = index"
				@click="choose(command)"
			>
				<InstanceIcon v-if="command.image !== undefined" :src="command.image" />
				<MenuIcon v-else :name="command.icon || 'open'" :size="17" />
				<span>{{ command.label }}</span
				><small>{{ command.hint }}</small>
			</button>
			<p v-if="!results.length" role="status">Ничего не найдено</p>
		</div>
	</dialog>
</template>

<style scoped>
.command-palette {
	width: min(560px, calc(100vw - 40px));
	max-height: min(460px, calc(100vh - 80px));
	margin: 72px auto auto;
	padding: 10px;
	border: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(18px * var(--ui-round, 1));
	background: var(--tone-sunken);
	color: var(--figma-text);
	font-family: var(--ui-font), sans-serif;
	box-shadow: 0 14px 40px rgb(0 0 0 / calc(var(--ui-shadow, 0.5) * 1.3));
	overflow: hidden;
}
.command-palette[open] {
	display: flex;
	flex-direction: column;
	gap: 8px;
}
.command-palette::backdrop {
	background: rgb(0 0 0 / 55%);
}
input {
	flex: none;
	width: 100%;
	height: 42px;
	padding: 0 14px;
	border: 0;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	font: inherit;
	font-size: calc(15px * var(--ui-text, 1));
	outline: none;
}
[role='listbox'] {
	min-height: 0;
	overflow-y: auto;
}
[role='option'] {
	display: flex;
	align-items: center;
	gap: 12px;
	width: 100%;
	min-height: 40px;
	padding: 5px 12px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-text-soft);
	font: inherit;
	font-size: calc(13px * var(--ui-text, 1));
	text-align: left;
	cursor: pointer;
}
[role='option'][aria-selected='true'] {
	background: var(--tone-raised);
	color: var(--figma-text);
}
[role='option'] > span {
	flex: 1;
	min-width: 0;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
[role='option'] small {
	flex: none;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
[role='option'] > :first-child {
	flex: none;
	width: 22px;
	height: 22px;
	border-radius: calc(6px * var(--ui-round, 1));
}
[role='option'] > svg:first-child {
	padding: 2px;
}
p {
	margin: 0;
	padding: 14px;
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
}
</style>
