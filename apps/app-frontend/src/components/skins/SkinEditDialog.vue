<!--
	Adapted from Modrinth App: apps/app-frontend/src/components/ui/skin/EditSkinModal.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: Figma frames 3:1259 and 3:1297, native <dialog>,
	UrodLauncher IPC, editable skin name, the profile cape can be kept.
-->
<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, useTemplateRef } from 'vue'
import { displayError } from '../../game-api'
import { readSkinFile } from '../../skins/files'
import type { Cape, SavedSkin, SkinDraft } from '../../skins/api'
import AppIcon from '../AppIcon.vue'
import CapeButton from './CapeButton.vue'
import SkinPreview from './SkinPreview.vue'

const props = defineProps<{
	capes: Cape[]
	reducedMotion: boolean
	save: (draft: SkinDraft, texture: string | null, skin: SavedSkin | null) => Promise<void>
}>()
const emit = defineEmits<{ toggle: [open: boolean] }>()
const dialog = useTemplateRef<HTMLDialogElement>('dialog')
const nameInput = useTemplateRef<HTMLInputElement>('nameInput')
const opened = ref(false)
const saving = ref(false)
const error = ref('')
const skin = shallowRef<SavedSkin | null>(null)
const name = ref('')
const slim = ref(false)
const capeId = ref<string | null>(null)
const uploaded = ref<string | null>(null)

const texture = computed(() => uploaded.value || skin.value?.preview?.texture || null)
const sortedCapes = computed(() =>
	[...props.capes].sort((a, b) => a.name.localeCompare(b.name, 'ru', { sensitivity: 'base' })),
)
const capeTexture = computed(() => {
	if (capeId.value === 'none') return undefined
	return props.capes.find((cape) =>
		capeId.value === null ? cape.equipped : cape.id === capeId.value,
	)?.texture
})
const hasEdits = computed(
	() =>
		!skin.value ||
		!!uploaded.value ||
		name.value.trim() !== skin.value.name ||
		slim.value !== skin.value.slim ||
		capeId.value !== skin.value.cape_id,
)
const blocked = computed(() => {
	if (!texture.value) return 'Выберите текстуру скина'
	if (!name.value.trim()) return 'Введите название'
	return hasEdits.value ? '' : 'Изменений пока нет'
})

async function open(target: SavedSkin | null) {
	skin.value = target
	error.value = ''
	opened.value = true
	dialog.value?.showModal()
	emit('toggle', true)
	await nextTick()
	if (target) dialog.value?.focus()
	else nameInput.value?.select()
	dialog.value
		?.querySelector('.skin-dialog-capes [aria-pressed="true"]')
		?.scrollIntoView({ block: 'nearest' })
}
function edit(target: SavedSkin) {
	name.value = target.name
	slim.value = target.slim
	capeId.value = target.cape_id
	uploaded.value = null
	void open(target)
}
async function add(file: File) {
	const result = await readSkinFile(file)
	name.value = result.name.slice(0, 48)
	slim.value = result.slim
	capeId.value = null
	uploaded.value = result.texture
	await open(null)
}
async function replaceTexture(event: Event) {
	const input = event.target as HTMLInputElement
	const file = input.files?.[0]
	input.value = ''
	if (!file) return
	error.value = ''
	try {
		const result = await readSkinFile(file)
		uploaded.value = result.texture
		slim.value = result.slim
	} catch (reason) {
		error.value = displayError(reason)
	}
}
async function submit() {
	if (blocked.value || saving.value) return
	saving.value = true
	error.value = ''
	try {
		await props.save(
			{ name: name.value.trim(), slim: slim.value, capeId: capeId.value },
			uploaded.value,
			skin.value,
		)
		dialog.value?.close()
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		saving.value = false
	}
}
function closed() {
	emit('toggle', false)
	// Keep the preview until the closing animation ends, then free its WebGL context.
	setTimeout(() => {
		if (dialog.value?.open) return
		opened.value = false
		uploaded.value = null
		skin.value = null
	}, 250)
}
defineExpose({ add, edit })
</script>

<template>
	<dialog
		ref="dialog"
		class="skin-dialog"
		aria-labelledby="skin-dialog-title"
		tabindex="-1"
		@close="closed"
		@cancel="saving && $event.preventDefault()"
	>
		<form v-if="opened" @submit.prevent="submit">
			<header>
				<h2 id="skin-dialog-title">{{ skin ? 'Редактирование скина' : 'Добавить скин' }}</h2>
				<button type="button" aria-label="Закрыть" :disabled="saving" @click="dialog?.close()">
					<img src="/figma/70ec6.svg" width="14" height="14" alt="" />
				</button>
			</header>
			<div class="skin-dialog-body">
				<div class="skin-dialog-model">
					<SkinPreview
						v-if="texture"
						:texture="texture"
						:slim="slim"
						:cape="capeTexture"
						framing="modal"
						:paused="reducedMotion"
					/>
				</div>
				<div class="skin-dialog-fields">
					<label class="skin-dialog-name"
						><span>Название</span
						><input ref="nameInput" v-model="name" maxlength="48" required autocomplete="off"
					/></label>
					<section v-if="skin">
						<h3>Текстура</h3>
						<label class="skin-replace" :class="{ chosen: uploaded }">
							<img src="/figma/2e380.svg" width="10" height="13" alt="" />{{
								uploaded ? 'Текстура выбрана' : 'Заменить текстуру'
							}}
							<input
								type="file"
								accept="image/png"
								aria-label="Заменить текстуру скина PNG"
								:disabled="saving"
								@change="replaceTexture"
							/>
						</label>
					</section>
					<fieldset>
						<legend>Стиль рук</legend>
						<label><input v-model="slim" type="radio" :value="false" />Стив</label>
						<label><input v-model="slim" type="radio" :value="true" />Алекс</label>
					</fieldset>
					<section class="skin-dialog-capes">
						<h3>Плащ</h3>
						<div>
							<CapeButton name="Без плаща" :selected="capeId === 'none'" @select="capeId = 'none'">
								<img src="/figma/92af7.svg" width="13" height="13" alt="" />НЕТ
							</CapeButton>
							<CapeButton
								name="Оставить плащ профиля"
								:selected="capeId === null"
								@select="capeId = null"
								>Как в профиле</CapeButton
							>
							<CapeButton
								v-for="cape in sortedCapes"
								:key="cape.id"
								:name="cape.name"
								:texture="cape.texture"
								:selected="capeId === cape.id"
								@select="capeId = cape.id"
							/>
						</div>
						<small v-if="!capes.length">В профиле Minecraft нет доступных плащей</small>
					</section>
				</div>
			</div>
			<footer>
				<p v-if="error" role="alert" :title="error">{{ error }}</p>
				<button
					type="button"
					class="skin-dialog-cancel"
					:disabled="saving"
					@click="dialog?.close()"
				>
					<img src="/figma/92af7.svg" width="13" height="13" alt="" />Отменить
				</button>
				<button class="skin-dialog-save" :disabled="!!blocked || saving" :title="blocked">
					<AppIcon v-if="saving" class="spinning" name="refresh" :size="15" /><img
						v-else
						src="/figma/7989a.svg"
						width="15"
						height="15"
						alt=""
					/>{{ saving ? 'Сохраняем…' : 'Сохранить скин' }}
				</button>
			</footer>
		</form>
	</dialog>
</template>

<style scoped>
.skin-dialog {
	width: min(500px, calc(100vw - 32px));
	max-width: none;
	max-height: calc(100vh - 32px);
	padding: 0;
	border: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(27px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	font-family: var(--ui-font), sans-serif;
	outline: none;
	overflow: hidden;
}
form {
	display: flex;
	flex-direction: column;
	height: min(489px, calc(100vh - 35px));
}
header {
	display: flex;
	flex: 0 0 92px;
	align-items: center;
	justify-content: space-between;
	padding: 0 23px 0 31px;
	border-bottom: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
}
header h2 {
	margin: 0;
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 600;
}
header button {
	display: grid;
	place-items: center;
	width: 30px;
	height: 30px;
	padding: 0;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: transparent;
	cursor: pointer;
	transition: background-color var(--motion-base);
}
header button:hover {
	background: var(--figma-border);
}
.skin-dialog-body {
	display: grid;
	flex: 1;
	grid-template-columns: 188px minmax(0, 1fr);
	gap: 31px;
	min-height: 0;
	padding: 18px 30px 0;
}
.skin-dialog-model {
	min-height: 0;
}
.skin-dialog-fields {
	display: flex;
	flex-direction: column;
	gap: 15px;
	min-height: 0;
	font-size: calc(11px * var(--ui-text, 1));
}
.skin-dialog-fields :is(h3, legend, .skin-dialog-name > span) {
	display: block;
	margin: 0 0 9px;
	padding: 0;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 500;
	line-height: 20px;
}
.skin-dialog-name input {
	width: 100%;
	height: 30px;
	padding: 0 14px;
	border: 1px solid transparent;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text);
	font: inherit;
	transition: border-color var(--motion-base);
}
.skin-dialog-name input:focus {
	border-color: var(--figma-accent);
	outline: none;
}
.skin-replace {
	position: relative;
	display: inline-flex;
	align-items: center;
	justify-content: center;
	gap: 10px;
	height: 32px;
	padding: 0 16px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	font-size: calc(10px * var(--ui-text, 1));
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.skin-replace:hover {
	background: var(--tone-hover);
}
.skin-replace.chosen {
	background: color-mix(in srgb, var(--figma-accent) 35%, var(--figma-border));
}
.skin-replace:focus-within {
	outline: 2px solid var(--figma-accent);
	outline-offset: 2px;
}
.skin-replace input {
	position: absolute;
	inset: 0;
	width: 100%;
	opacity: 0;
	cursor: pointer;
}
fieldset {
	display: flex;
	gap: 18px;
	margin: 0;
	padding: 0;
	border: 0;
}
fieldset label {
	display: inline-flex;
	align-items: center;
	gap: 6px;
	font-size: calc(10px * var(--ui-text, 1));
	cursor: pointer;
}
fieldset input {
	display: grid;
	place-items: center;
	flex: none;
	width: 15px;
	min-width: 0;
	height: 15px;
	min-height: 0;
	margin: 0;
	padding: 0;
	border: 1.5px solid var(--tone-hover);
	border-radius: 50%;
	appearance: none;
	cursor: pointer;
	transition: border-color var(--motion-base);
}
fieldset input::before {
	width: 9px;
	height: 9px;
	border-radius: 50%;
	background: var(--figma-accent);
	content: '';
	transform: scale(0);
	transition: transform var(--motion-base) var(--ease-spring);
}
fieldset input:checked {
	border-color: var(--figma-accent);
}
fieldset input:checked::before {
	transform: none;
}
.skin-dialog-capes {
	display: flex;
	flex-direction: column;
	min-height: 0;
}
.skin-dialog-capes > div {
	display: grid;
	grid-template-columns: repeat(auto-fill, 52px);
	gap: 6px;
	min-height: 0;
	padding: 1px;
	overflow: auto;
}
.skin-dialog-capes small {
	margin-top: 7px;
	color: var(--figma-muted);
	font-size: calc(9px * var(--ui-text, 1));
}
footer {
	position: relative;
	display: flex;
	flex: 0 0 auto;
	align-items: center;
	justify-content: flex-end;
	gap: 21px;
	padding: 18px 31px 24px;
}
footer p {
	position: absolute;
	right: 31px;
	bottom: 6px;
	left: 31px;
	margin: 0;
	overflow: hidden;
	color: var(--tone-danger);
	font-size: calc(10px * var(--ui-text, 1));
	text-align: right;
	text-overflow: ellipsis;
	white-space: nowrap;
}
footer button {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 10px;
	height: 31px;
	padding: 0 12px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text);
	font:
		500 calc(16px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		transform var(--motion-base);
}
footer button:hover:not(:disabled) {
	background: var(--tone-hover);
}
footer .skin-dialog-save {
	background: var(--figma-accent);
}
footer .skin-dialog-save:hover:not(:disabled) {
	background: var(--tone-accent-hover);
}
footer button:active:not(:disabled) {
	transform: scale(0.97);
}
footer button:disabled {
	cursor: not-allowed;
	opacity: 0.55;
}
.spinning {
	animation: spin 0.9s linear infinite;
}
@media (max-height: 520px) {
	.skin-dialog-body {
		overflow: auto;
	}
}
</style>
