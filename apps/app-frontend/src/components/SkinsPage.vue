<!--
	Page flow (equipped skin, pending selection, apply action, drop target) is adapted from
	Modrinth App: apps/app-frontend/src/pages/Skins.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: Figma frame 3:1012, UrodLauncher library and history.
-->
<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, shallowRef, useTemplateRef, watch } from 'vue'
import { displayError } from '../game-api'
import { usePageLoading } from '../loading-bar'
import { notify } from '../notifications'
import type { Account } from '../models'
import {
	skinApi,
	type SavedSkin,
	type SkinDraft,
	type SkinHistoryEntry,
	type SkinProfile,
} from '../skins/api'
import { SkinThumbnails } from '../skins/thumbnails'
import AppIcon from './AppIcon.vue'
import SkinCard from './skins/SkinCard.vue'
import SkinEditDialog from './skins/SkinEditDialog.vue'
import SkinPreview from './skins/SkinPreview.vue'
import MenuIcon from './ui/MenuIcon.vue'

/** The skin worn in the Minecraft profile that is not in the library yet. */
const PROFILE_SKIN = 'profile'
const props = defineProps<{ account: Account; reducedMotion: boolean }>()
const emit = defineEmits<{ applied: [account: Account] }>()
const editor = useTemplateRef<InstanceType<typeof SkinEditDialog>>('editor')
const removeDialog = useTemplateRef<HTMLDialogElement>('removeDialog')
const skins = shallowRef<SavedSkin[]>([])
const history = shallowRef<SkinHistoryEntry[]>([])
const profile = shallowRef<SkinProfile | null>(null)
const images = shallowRef<Record<string, string>>({})
const selectedId = ref('')
const loading = ref(true)
const profileLoading = ref(true)
const error = ref('')
const profileError = ref('')
const busy = ref('')
const dialogOpen = ref(false)
const dragging = ref(false)
const expanded = ref(true)
const removing = shallowRef<SavedSkin | null>(null)
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'medium', timeStyle: 'short' })
let thumbnails: SkinThumbnails | null = null
let unmounted = false
usePageLoading(loading)

const account = computed(() => props.account.uuid)
const isActive = (skin: SavedSkin) => skin.active_for.includes(account.value)
const profileSkin = computed(() => {
	const current = profile.value?.current
	return current && !current.saved_id ? current : null
})
const selected = computed(() => skins.value.find((skin) => skin.id === selectedId.value) || null)
const shown = computed(() => {
	const skin = selected.value
	if (skin)
		return {
			name: skin.name,
			texture: skin.preview?.texture || null,
			slim: skin.slim,
			active: isActive(skin),
			capeId: skin.cape_id,
		}
	const current = profile.value?.current
	if (!current) return null
	return {
		name: props.account.nickname,
		texture: current.texture,
		slim: current.slim,
		active: true,
		capeId: null,
	}
})
const shownCape = computed(() => {
	const id = shown.value?.capeId
	if (id === 'none') return undefined
	return profile.value?.capes.find((cape) => (id ? cape.id === id : cape.equipped))?.texture
})

function selectInitial() {
	if (selectedId.value === PROFILE_SKIN || selected.value) return
	selectedId.value =
		skins.value.find(isActive)?.id || (profileSkin.value ? PROFILE_SKIN : skins.value[0]?.id) || ''
}
async function loadHistory() {
	history.value = await skinApi.history(account.value)
}
async function loadProfile(force = false) {
	profileLoading.value = true
	profileError.value = ''
	try {
		profile.value = await skinApi.profile(account.value, force)
		// Reading the profile also corrects which saved skin is marked as active.
		skins.value = await skinApi.list(account.value)
	} catch (reason) {
		profileError.value = displayError(reason)
	} finally {
		profileLoading.value = false
		selectInitial()
	}
}
async function load() {
	loading.value = true
	error.value = ''
	try {
		const [list] = await Promise.all([skinApi.list(account.value), loadHistory()])
		skins.value = list
	} catch (reason) {
		error.value = displayError(reason)
	} finally {
		loading.value = false
	}
	if (skins.value.some(isActive)) selectInitial()
	await loadProfile()
}
async function run(key: string, action: () => Promise<SavedSkin[]>, title: string, text = '') {
	if (busy.value) return false
	busy.value = key
	try {
		skins.value = await action()
		notify({ type: 'success', title, text })
		return true
	} catch (reason) {
		notify({ type: 'error', title: 'Не удалось выполнить действие', text: displayError(reason) })
		return false
	} finally {
		busy.value = ''
	}
}
async function profileChanged() {
	emit('applied', props.account)
	await Promise.allSettled([loadHistory(), loadProfile(true)])
}
async function apply() {
	const skin = selected.value
	if (!skin) return
	const done = await run(
		'apply',
		() => skinApi.apply(account.value, skin.id),
		'Скин применён',
		`«${skin.name}» проверен в профиле Minecraft`,
	)
	// The skin may be applied even when a later step, such as the cape, failed.
	if (done) await profileChanged()
	else await loadProfile(true)
}
async function reset() {
	const done = await run(
		'reset',
		() => skinApi.reset(account.value),
		'Стандартный скин восстановлен',
	)
	if (!done) return
	selectedId.value = PROFILE_SKIN
	await profileChanged()
}
async function importCurrent() {
	const done = await run(
		'import',
		() => skinApi.importCurrent(account.value),
		'Скин профиля сохранён в библиотеку',
	)
	if (!done) return
	selectedId.value = skins.value.find(isActive)?.id || ''
	await loadProfile()
}
async function saveSkin(draft: SkinDraft, texture: string | null, skin: SavedSkin | null) {
	if (!skin) {
		const known = new Set(skins.value.map((item) => item.id))
		skins.value = await skinApi.save(account.value, draft, texture || '')
		selectedId.value = skins.value.find((item) => !known.has(item.id))?.id || selectedId.value
		notify({ type: 'success', title: 'Скин сохранён в библиотеку' })
		return
	}
	const wasActive = isActive(skin)
	skins.value = await skinApi.update(account.value, skin.id, draft, texture)
	const updated = skins.value.find((item) => item.id === skin.id)
	const outdated = wasActive && updated && !isActive(updated)
	notify({
		type: 'success',
		title: 'Скин изменён',
		text: outdated ? 'Примените его к профилю снова' : '',
	})
}
function askRemove(skin: SavedSkin) {
	removing.value = skin
	removeDialog.value?.showModal()
}
async function remove() {
	const skin = removing.value
	removeDialog.value?.close()
	if (!skin) return
	const done = await run(
		'remove',
		() => skinApi.remove(account.value, skin.id),
		`«${skin.name}» удалён из библиотеки`,
	)
	if (!done) return
	if (selectedId.value === skin.id) selectedId.value = ''
	await loadProfile()
}
async function add(file: File | undefined) {
	if (!file) return
	try {
		await editor.value?.add(file)
	} catch (reason) {
		notify({ type: 'error', title: 'Файл не подходит', text: displayError(reason) })
	}
}
function chooseFile(event: Event) {
	const input = event.target as HTMLInputElement
	void add(input.files?.[0])
	input.value = ''
}
function dropFile(event: DragEvent) {
	dragging.value = false
	void add(event.dataTransfer?.files[0])
}
function leaveDropZone(event: DragEvent) {
	if (!(event.currentTarget as HTMLElement).contains(event.relatedTarget as Node | null))
		dragging.value = false
}

const wanted = computed(() => {
	const list = skins.value.flatMap((skin) =>
		skin.preview?.texture ? [{ id: skin.id, texture: skin.preview.texture, slim: skin.slim }] : [],
	)
	const current = profileSkin.value
	return current
		? [{ id: PROFILE_SKIN, texture: current.texture, slim: current.slim }, ...list]
		: list
})
let generation = 0
watch(wanted, async (list) => {
	const turn = ++generation
	const next: Record<string, string> = {}
	for (const item of list) {
		const cached = SkinThumbnails.cached(item.texture, item.slim)
		if (cached) next[item.id] = cached
	}
	images.value = next
	for (const item of list) {
		if (next[item.id]) continue
		try {
			thumbnails ??= new SkinThumbnails()
			const image = await thumbnails.render(item.texture, item.slim)
			if (unmounted || turn !== generation) return
			if (image) images.value = { ...images.value, [item.id]: image }
		} catch {
			// The card keeps the head image when WebGL is unavailable.
		}
		await new Promise((resolve) => setTimeout(resolve))
		if (unmounted || turn !== generation) return
	}
})
onMounted(load)
onUnmounted(() => {
	unmounted = true
	thumbnails?.dispose()
})
</script>

<template>
	<section
		class="skins-page"
		:class="{ dragging }"
		@dragover.prevent="dragging = true"
		@dragleave="leaveDropZone"
		@drop.prevent="dropFile"
	>
		<aside class="skin-current">
			<h1>Выбор скина</h1>
			<template v-if="shown">
				<strong :title="shown.name">{{ shown.name }}</strong>
				<div class="skin-current-model">
					<SkinPreview
						v-if="shown.texture"
						:texture="shown.texture"
						:slim="shown.slim"
						:cape="shownCape"
						:fit-padding="{ top: 0.04, right: 0.04, bottom: 0.14, left: 0.04 }"
						:paused="reducedMotion || dialogOpen"
					/>
					<p v-else class="skin-current-empty">Текстура скина не найдена</p>
				</div>
				<div class="skin-current-actions">
					<button v-if="selected" :disabled="!!busy" @click="editor?.edit(selected)">
						<MenuIcon name="edit" :size="13" />Изменить
					</button>
					<button v-else :disabled="!!busy" @click="importCurrent">
						<MenuIcon name="download" :size="13" />В библиотеку
					</button>
					<Transition name="skin-apply">
						<button v-if="!shown.active" class="primary" :disabled="!!busy" @click="apply">
							<AppIcon v-if="busy === 'apply'" class="spinning" name="refresh" :size="13" />{{
								busy === 'apply' ? 'Проверяем…' : 'Применить'
							}}
						</button>
					</Transition>
				</div>
			</template>
			<div v-else-if="loading || profileLoading" class="skin-current-skeleton" aria-hidden="true">
				<i /><i />
			</div>
			<p v-else class="skin-current-empty">
				Выберите скин справа или добавьте новый, чтобы увидеть его на модели.
			</p>
		</aside>

		<div class="skin-library">
			<button
				class="skin-library-title"
				:aria-expanded="expanded"
				aria-controls="saved-skins"
				@click="expanded = !expanded"
			>
				<svg width="14" height="9" viewBox="0 0 14 9" fill="none" aria-hidden="true">
					<path
						d="m1.5 7.5 5.5-6 5.5 6"
						stroke="currentColor"
						stroke-width="2"
						stroke-linecap="round"
						stroke-linejoin="round"
					/></svg
				>Сохраненные скины
			</button>
			<p v-if="error" class="skin-library-error" role="alert">
				{{ error }}<button @click="load">Повторить</button>
			</p>
			<div id="saved-skins" class="skin-library-collapse" :class="{ expanded }">
				<div :inert="!expanded">
					<div class="skin-grid">
						<label class="skin-add">
							<img src="/figma/55119.svg" width="25" height="25" alt="" />
							<strong>Добавить скин</strong>
							<small>{{ dragging ? 'Отпустите файл' : 'Перетащите сюда' }}</small>
							<input
								type="file"
								accept="image/png"
								aria-label="Добавить скин PNG"
								:disabled="!!busy"
								@change="chooseFile"
							/>
						</label>
						<template v-if="loading">
							<i v-for="index in 3" :key="index" class="skin-card-loading" aria-hidden="true" />
						</template>
						<SkinCard
							v-if="profileSkin"
							name="Скин профиля"
							:image="images[PROFILE_SKIN]"
							:fallback="profileSkin.head"
							:selected="!selected"
							active
							@select="selectedId = PROFILE_SKIN"
						>
							<button
								title="Сохранить в библиотеку"
								aria-label="Сохранить скин профиля в библиотеку"
								:disabled="!!busy"
								@click="importCurrent"
							>
								<MenuIcon name="download" :size="14" />
							</button>
						</SkinCard>
						<SkinCard
							v-for="skin in skins"
							:key="skin.id"
							:name="skin.name"
							:image="images[skin.id]"
							:fallback="skin.preview?.head"
							:selected="selectedId === skin.id"
							:active="isActive(skin)"
							@select="selectedId = skin.id"
						>
							<button
								title="Изменить"
								:aria-label="`Изменить скин ${skin.name}`"
								:disabled="!!busy"
								@click="editor?.edit(skin)"
							>
								<MenuIcon name="edit" :size="14" /></button
							><button
								title="Удалить"
								:aria-label="`Удалить скин ${skin.name}`"
								:disabled="!!busy"
								@click="askRemove(skin)"
							>
								<MenuIcon name="trash" :size="14" />
							</button>
						</SkinCard>
					</div>
				</div>
			</div>

			<section class="skin-profile" aria-label="Профиль Minecraft">
				<div>
					<h2>Профиль Minecraft</h2>
					<p v-if="profileError" role="alert">{{ profileError }}</p>
					<p v-else>
						{{
							profileLoading
								? 'Проверяем скин и плащи профиля…'
								: 'Скин отправляется в официальный профиль, результат проверяется после отправки.'
						}}
					</p>
				</div>
				<button :disabled="profileLoading || !!busy" @click="loadProfile(true)">
					<AppIcon name="refresh" :class="{ spinning: profileLoading }" :size="14" />Обновить
				</button>
				<button :disabled="!!busy" @click="reset">
					<MenuIcon name="restore" :size="14" />{{
						busy === 'reset' ? 'Восстанавливаем…' : 'Стандартный скин'
					}}
				</button>
			</section>
			<details v-if="history.length" class="skin-history">
				<summary>
					История скинов<small>{{ history.length }}</small>
				</summary>
				<ul>
					<li v-for="entry in history" :key="entry.id">
						<button
							:disabled="!skins.some((skin) => skin.id === entry.skin_id)"
							:title="entry.skin_id ? 'Выбрать этот скин снова' : 'Стандартный скин'"
							@click="selectedId = entry.skin_id || ''"
						>
							{{ entry.skin_name }}
						</button>
						<time :datetime="entry.applied_at">{{ dates.format(new Date(entry.applied_at)) }}</time>
					</li>
				</ul>
			</details>
		</div>

		<SkinEditDialog
			ref="editor"
			:capes="profile?.capes || []"
			:reduced-motion="reducedMotion"
			:save="saveSkin"
			@toggle="(open) => (dialogOpen = open)"
		/>
		<dialog ref="removeDialog" class="skin-remove" aria-labelledby="skin-remove-title">
			<h2 id="skin-remove-title">Удалить скин?</h2>
			<p>
				«{{ removing?.name }}» исчезнет из библиотеки лаунчера. Скин в профиле Minecraft не
				изменится.
			</p>
			<footer>
				<button class="button secondary" @click="removeDialog?.close()">Отменить</button>
				<button class="button primary" @click="remove">Удалить</button>
			</footer>
		</dialog>
	</section>
</template>

<style scoped>
.skins-page {
	position: relative;
	display: grid;
	grid-template-columns: 169px minmax(0, 1fr);
	align-content: start;
	gap: 0 28px;
	min-height: 100%;
	padding: 31px 25px 32px 24px;
}
.skins-page h1 {
	margin: 0 0 47px 14px;
	font:
		500 20px/26px var(--ui-font),
		sans-serif;
}
.skin-current {
	position: sticky;
	top: 31px;
	display: flex;
	flex-direction: column;
	align-items: center;
	align-self: start;
}
.skin-current h1 {
	align-self: flex-start;
}
.skin-current > strong {
	max-width: 165px;
	padding: 7px 18px;
	border-radius: calc(15px * var(--ui-round, 1));
	background: var(--figma-control);
	overflow: hidden;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 400;
	line-height: 22px;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.skin-current-model {
	width: 169px;
	height: 290px;
	margin-top: 8px;
}
.skin-current-empty {
	margin: 60px 8px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	line-height: 1.5;
	text-align: center;
}
.skin-current-actions {
	display: flex;
	flex-direction: column;
	align-items: center;
	gap: 8px;
}
.skin-current-actions button {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 5px;
	min-height: 25px;
	padding: 3px 12px;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	font:
		400 calc(12px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		transform var(--motion-base);
}
.skin-current-actions button:hover:not(:disabled) {
	background: var(--tone-raised);
}
.skin-current-actions button.primary {
	min-width: 132px;
	min-height: 32px;
	border-radius: calc(11px * var(--ui-round, 1));
	background: var(--figma-accent);
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 600;
}
.skin-current-actions button.primary:hover:not(:disabled) {
	background: var(--tone-accent-hover);
}
.skin-current-actions button:active:not(:disabled) {
	transform: scale(0.97);
}
.skins-page button:disabled {
	cursor: not-allowed;
	opacity: 0.6;
}
.skin-apply-enter-active,
.skin-apply-leave-active {
	transition:
		opacity var(--motion-base),
		transform var(--motion-slow) var(--ease-out-expo);
}
.skin-apply-enter-from,
.skin-apply-leave-to {
	opacity: 0;
	transform: translateY(-8px) scale(0.96);
}
.skin-current-skeleton {
	display: flex;
	flex-direction: column;
	align-items: center;
	gap: 26px;
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.skin-current-skeleton i {
	width: 130px;
	height: 36px;
	border-radius: calc(15px * var(--ui-round, 1));
	background: var(--figma-control);
}
.skin-current-skeleton i + i {
	width: 104px;
	height: 220px;
	border-radius: calc(22px * var(--ui-round, 1));
}
.skin-library-title {
	display: flex;
	align-items: center;
	gap: 13px;
	margin: 0 0 20px 4px;
	padding: 0;
	border: 0;
	background: none;
	color: var(--figma-accent);
	font:
		500 20px/26px var(--ui-font),
		sans-serif;
	cursor: pointer;
}
.skin-library-title svg {
	transition: transform var(--motion-slow) var(--ease-out-expo);
}
.skin-library-title[aria-expanded='false'] svg {
	transform: rotate(180deg);
}
/* Collapsible from Modrinth packages/ui: grid rows animate without measuring the content. */
.skin-library-collapse {
	display: grid;
	grid-template-rows: 0fr;
	transition: grid-template-rows calc(300ms * var(--ui-motion, 1)) var(--ease-out-expo);
}
.skin-library-collapse.expanded {
	grid-template-rows: 1fr;
}
.skin-library-collapse > div {
	min-height: 0;
	overflow: hidden;
}
.skin-grid {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
	gap: 14px;
	padding: 2px;
}
.skin-add {
	position: relative;
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	gap: 3px;
	aspect-ratio: 136 / 176;
	border: 1.5px dashed var(--figma-border);
	border-radius: calc(22px * var(--ui-round, 1));
	background: var(--figma-control);
	font-size: calc(10px * var(--ui-text, 1));
	cursor: pointer;
	transition:
		border-color var(--motion-base),
		background-color var(--motion-base);
}
.skin-add:hover,
.dragging .skin-add {
	border-color: var(--figma-accent);
	background: var(--tone-raised);
}
.skin-add:focus-within {
	outline: 2px solid var(--figma-accent);
	outline-offset: 2px;
}
.skin-add img {
	margin-bottom: 12px;
	transition: transform var(--motion-slow) var(--ease-spring);
}
.skin-add:hover img,
.dragging .skin-add img {
	transform: scale(1.18);
}
.skin-add strong {
	font-weight: 500;
}
.skin-add small {
	color: var(--figma-muted);
	font-size: calc(8px * var(--ui-text, 1));
}
.skin-add input {
	position: absolute;
	inset: 0;
	width: 100%;
	opacity: 0;
	cursor: pointer;
}
.skin-card-loading {
	aspect-ratio: 136 / 176;
	border-radius: calc(22px * var(--ui-round, 1));
	background: var(--figma-control);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.skin-library-error {
	color: var(--tone-danger);
	font-size: calc(12px * var(--ui-text, 1));
}
.skin-library-error button {
	margin-left: 10px;
	border: 0;
	background: none;
	color: var(--figma-text);
	text-decoration: underline;
	cursor: pointer;
}
.skin-profile {
	display: flex;
	align-items: center;
	gap: 8px;
	margin: 24px 2px 0;
	padding: 13px 15px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
}
.skin-profile > div {
	flex: 1;
	min-width: 0;
}
.skin-profile h2 {
	margin: 0 0 3px;
	font-size: calc(13px * var(--ui-text, 1));
	font-weight: 500;
}
.skin-profile p {
	margin: 0;
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
	line-height: 1.4;
}
.skin-profile p[role='alert'] {
	color: var(--tone-danger);
}
.skin-profile button {
	display: flex;
	flex: none;
	align-items: center;
	gap: 7px;
	height: 29px;
	padding: 0 12px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text);
	font:
		400 calc(11px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.skin-profile button:hover:not(:disabled) {
	background: var(--tone-hover);
}
.skin-history {
	margin: 14px 2px 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.skin-history summary {
	cursor: pointer;
}
.skin-history summary small {
	margin-left: 7px;
	opacity: 0.7;
}
.skin-history ul {
	max-height: 144px;
	margin: 8px 0 0;
	padding: 0;
	list-style: none;
	overflow: auto;
}
.skin-history li {
	display: flex;
	justify-content: space-between;
	gap: 8px;
	padding: 4px 8px 4px 0;
}
.skin-history li button {
	min-width: 0;
	padding: 0;
	border: 0;
	background: none;
	overflow: hidden;
	color: var(--figma-text);
	font: inherit;
	text-align: left;
	text-overflow: ellipsis;
	white-space: nowrap;
	cursor: pointer;
}
.skin-history li button:disabled {
	color: var(--figma-muted);
	cursor: default;
}
.skin-history time {
	flex: none;
}
.skin-remove {
	width: min(380px, calc(100vw - 32px));
	padding: 24px;
	border: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(24px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
}
.skin-remove h2 {
	margin: 0 0 10px;
	font-size: calc(18px * var(--ui-text, 1));
	font-weight: 600;
}
.skin-remove p {
	margin: 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	line-height: 1.5;
}
.skin-remove footer {
	display: flex;
	justify-content: flex-end;
	gap: 10px;
	margin-top: 20px;
}
.spinning {
	animation: spin 0.9s linear infinite;
}
@media (max-width: 760px) {
	.skins-page {
		grid-template-columns: 1fr;
		gap: 24px;
	}
	.skin-current {
		position: static;
		align-self: stretch;
	}
	.skins-page h1 {
		margin-bottom: 16px;
	}
}
</style>
