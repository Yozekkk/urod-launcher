<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
	Brush,
	Copy,
	FolderOutput,
	Maximize,
	Redo2,
	Replace,
	Save,
	Trash2,
	Undo2,
	ZoomIn,
	ZoomOut,
} from 'lucide-vue-next'
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef, watch } from 'vue'
import { displayError } from '../../game-api'
import {
	copyShot,
	exportShot,
	openShot,
	readShot,
	saveShot,
	shotId,
	shotVersion,
	type Edit,
	type Picture,
	type Shot,
} from '../../gallery/api'
import type { EngineState, Pen } from '../../gallery/engine'
import { limits, useToolSettings, type Tool } from '../../gallery/tools'
import { useSystemReducedMotion } from '../../skins/motion'
import { vTooltip } from '../../tooltip'
import AppIcon from '../AppIcon.vue'
import EditorTools from './EditorTools.vue'
import ScreenshotStage from './ScreenshotStage.vue'

const props = defineProps<{ shots: readonly Shot[]; date: (shot: Shot) => string }>()
/** A file was written; the gallery should look at the folders now. */
const emit = defineEmits<{ changed: [] }>()

const dialog = ref<HTMLDialogElement | null>(null)
const question = ref<HTMLDialogElement | null>(null)
const stage = ref<InstanceType<typeof ScreenshotStage> | null>(null)
const selected = shallowRef<Shot | null>(null)
const picture = shallowRef<(Picture & { id: number }) | null>(null)
const loadError = ref('')
const editing = ref(false)
let loads = 0

/* Viewing */

const position = computed(() => {
	const id = selected.value && shotId(selected.value)
	return props.shots.findIndex((shot) => shotId(shot) === id)
})
const missing = computed(() => !!selected.value && position.value < 0)
/** The previous picture stays until the next one is decoded, so switching does not flash. */
async function load(shot: Shot) {
	const id = ++loads
	selected.value = shot
	loadError.value = ''
	try {
		const result = await readShot(shot)
		if (id !== loads) return result.bitmap.close()
		picture.value = { ...result, id }
	} catch (reason) {
		if (id !== loads) return
		picture.value = null
		loadError.value = displayError(reason)
	}
}
function open(shot: Shot) {
	if (!dialog.value?.open) dialog.value?.showModal()
	void load(shot)
}
function step(delta: number) {
	const next = props.shots[position.value + delta]
	if (position.value >= 0 && next) void load(next)
}
// The file was overwritten, for example by another program.
watch(
	() => props.shots[position.value],
	(shot) => {
		if (!shot || !selected.value || shotVersion(shot) === shotVersion(selected.value)) return
		if (editing.value) selected.value = shot
		else void load(shot)
	},
)
async function reveal(folder: boolean, shot: Edit | null = selected.value) {
	if (!shot) return
	try {
		await openShot(shot, folder)
	} catch (reason) {
		say(displayError(reason), true)
	}
}
function closed() {
	loads++
	selected.value = null
	picture.value = null
	panel.value = null
	editing.value = false
	message.value = null
}

/* Editing */

/** Saved pictures are Full HD at most, so a larger original is edited in that size. */
const limitNote = computed(() => {
	const shown = picture.value
	if (!shown?.reduced) return ''
	const { width, height } = shown.bitmap
	return `Снимок ${shown.width}×${shown.height} сохранится в размере ${width}×${height}`
})
const { settings, rememberColor } = useToolSettings()
const reduced = useSystemReducedMotion()
/** The motion settings of the launcher also apply to movements made by the canvas. */
const still = computed(
	() =>
		reduced.value ||
		(editing.value &&
			(!!dialog.value?.closest('.no-motion') ||
				getComputedStyle(document.documentElement).getPropertyValue('--ui-motion').trim() === '0')),
)
const tool = ref<Tool>('brush')
const panel = ref<'tool' | 'color' | null>(null)
const panning = ref(false)
const state = reactive<EngineState>({
	canUndo: false,
	canRedo: false,
	edited: false,
	dirty: false,
	scale: 1,
	fitted: true,
})
const pen = computed<Pen | null>(() => {
	if (!editing.value) return null
	const { color, sizes, opacity, strength, shape, fill } = settings
	const size = sizes[tool.value]
	if (tool.value === 'eraser') return { type: 'eraser', size }
	if (tool.value === 'blur') return { type: 'blur', size, strength }
	if (tool.value === 'brush') return { type: 'brush', size, color, alpha: opacity.brush / 100 }
	return { type: 'shape', kind: shape, size, color, alpha: opacity.shape / 100, fill }
})
async function edit() {
	if (!picture.value) return
	message.value = null
	tool.value = 'brush'
	editing.value = true
	await nextTick()
	// The button that was pressed is gone, and the keyboard belongs to the editor now.
	stage.value?.focus()
	panel.value = 'tool'
}
function began() {
	panel.value = null
	if (tool.value === 'brush' || tool.value === 'shape') rememberColor()
}
/** A button pressed with the mouse gives the keyboard back, so Space moves the picture. */
function clicked(event: MouseEvent) {
	const button = (event.target as Element).closest('button')
	if (editing.value && event.detail && button) stage.value?.focus()
}
function leaveEditor() {
	stage.value?.reset()
	panel.value = null
	panning.value = false
	editing.value = false
}

/* Saving */

const busy = ref<'' | 'copy' | 'replace' | 'export' | 'clipboard'>('')
const message = shallowRef<{ text: string; error: boolean; file: Edit | null } | null>(null)
let messageTimer: ReturnType<typeof setTimeout> | undefined
function say(text: string, error = false, file: Edit | null = null) {
	message.value = { text, error, file }
	clearTimeout(messageTimer)
	messageTimer = setTimeout(() => (message.value = null), error ? 12000 : 5000)
}
/** Returns `false` after an error or a cancelled dialog. */
async function write(
	kind: Exclude<typeof busy.value, ''>,
	action: (shot: Shot, png: Blob, mark: number) => Promise<boolean>,
) {
	const shot = selected.value
	if (!shot || !stage.value || busy.value) return false
	busy.value = kind
	try {
		const { png, state: mark } = await stage.value.export()
		return await action(shot, png, mark)
	} catch (reason) {
		say(displayError(reason), true)
		return false
	} finally {
		busy.value = ''
	}
}
const saveCopy = () =>
	write('copy', async (shot, png, mark) => {
		const name = await saveShot(shot, png, 'copy')
		stage.value?.markSaved(mark)
		say(`Сохранено: ${name}`, false, { instance_id: shot.instance_id, name })
		emit('changed')
		return true
	})
const exportTo = () =>
	write('export', async (shot, png, mark) => {
		const path = await exportShot(shot, png)
		if (!path) return false
		stage.value?.markSaved(mark)
		say(`Экспортировано: ${path}`)
		emit('changed')
		return true
	})
const copyImage = () =>
	write('clipboard', async (shot, png) => {
		await copyShot(shot, png)
		say('Изображение скопировано')
		return true
	})
async function replaceOriginal() {
	const shot = selected.value
	if (!shot || busy.value) return
	const choice = await ask({
		title: 'Заменить оригинал?',
		text: `Правки станут частью файла «${shot.name}». Вернуть прежний снимок будет нельзя.${limitNote.value ? ` ${limitNote.value}.` : ''}`,
		actions: [
			{ id: 'cancel', label: 'Отмена', tone: 'subtle' },
			{ id: 'replace', label: 'Заменить', tone: 'danger' },
		],
	})
	if (choice !== 'replace') return
	await write('replace', async (current, png) => {
		await saveShot(current, png, 'replace')
		await load(current)
		await nextTick()
		leaveEditor()
		say('Оригинал заменён', false, current)
		emit('changed')
		return true
	})
}

/* Questions */

type Question = {
	title: string
	text: string
	actions: { id: string; label: string; tone: 'subtle' | 'danger' | 'primary' | 'secondary' }[]
}
const asked = shallowRef<Question | null>(null)
let answer: ((id: string) => void) | null = null
async function ask(next: Question): Promise<string> {
	answer?.('cancel')
	asked.value = next
	// The buttons must exist before the window opens: it focuses the first of them.
	await nextTick()
	if (!question.value?.open) question.value?.showModal()
	return new Promise((resolve) => (answer = resolve))
}
function reply(id: string) {
	const resolve = answer
	answer = null
	question.value?.close()
	resolve?.(id)
}
/** Resolves to `true` when nothing would be lost, or when the user agreed to lose it. */
async function settled() {
	if (!editing.value || !state.dirty) return true
	if (answer) return false
	const choice = await ask({
		title: 'Сохранить изменения?',
		text: 'Правки этого скриншота ещё не сохранены.',
		actions: [
			{ id: 'cancel', label: 'Продолжить', tone: 'subtle' },
			{ id: 'discard', label: 'Не сохранять', tone: 'secondary' },
			{ id: 'save', label: 'Сохранить копию', tone: 'primary' },
		],
	})
	return choice === 'discard' || (choice === 'save' && (await saveCopy()))
}
async function exitEditor() {
	if (!busy.value && (await settled())) leaveEditor()
}
function requestClose() {
	if (editing.value) void exitEditor()
	else dialog.value?.close()
}

/* Keyboard */

const toolKeys: Record<string, Tool> = {
	KeyB: 'brush',
	KeyE: 'eraser',
	KeyR: 'blur',
	KeyS: 'shape',
}
function keydown(event: KeyboardEvent) {
	if (!dialog.value?.open || question.value?.open) return
	const command = event.ctrlKey || event.metaKey
	if (!editing.value) {
		if (event.key === 'ArrowLeft') step(-1)
		else if (event.key === 'ArrowRight') step(1)
		else if (event.code === 'KeyE' && !command && !event.altKey) void edit()
		return
	}
	if (event.key === 'Escape') {
		event.preventDefault()
		if (stage.value?.cancel()) return
		if (panel.value) panel.value = null
		else void exitEditor()
		return
	}
	if (event.key === 'Shift') stage.value?.setShift(true)
	const target = event.target as HTMLElement
	if (target instanceof HTMLInputElement && target.type !== 'range') return
	// Codes instead of characters: shortcuts work in the Russian layout too.
	if (command) {
		const commands: Record<string, () => unknown> = {
			KeyZ: () => (event.shiftKey ? stage.value?.redo() : stage.value?.undo()),
			KeyY: () => stage.value?.redo(),
			KeyS: () => state.edited && !event.repeat && saveCopy(),
			KeyC: () => !event.repeat && copyImage(),
			Digit0: () => stage.value?.fit(),
			Digit1: () => stage.value?.zoomTo(1),
			Equal: () => stage.value?.zoomBy(1.25),
			Minus: () => stage.value?.zoomBy(0.8),
		}
		const action = commands[event.code]
		if (!action) return
		event.preventDefault()
		action()
		return
	}
	if (event.altKey) return
	if (event.code === 'Space') {
		// A button reached with Tab is still pressed with Space.
		if (target.matches('button:focus-visible')) return
		event.preventDefault()
		panning.value = true
		return
	}
	const picked = toolKeys[event.code]
	if (picked) {
		if (tool.value === picked || event.repeat) return
		tool.value = picked
		if (panel.value) panel.value = 'tool'
	} else if (event.code === 'BracketLeft' || event.code === 'BracketRight') {
		const { min, max } = limits[tool.value]
		const size = settings.sizes[tool.value]
		const change = Math.max(1, Math.round(size * 0.12)) * (event.code === 'BracketLeft' ? -1 : 1)
		settings.sizes[tool.value] = Math.min(max, Math.max(min, size + change))
		stage.value?.showSize()
	}
}
function keyup(event: KeyboardEvent) {
	if (event.code === 'Space') {
		// Otherwise the button that was clicked last would be pressed.
		if (panning.value) event.preventDefault()
		panning.value = false
	}
	if (event.key === 'Shift') stage.value?.setShift(false)
}
const released = () => (panning.value = false)
function cancelled(event: Event) {
	if (!editing.value) return
	event.preventDefault()
	void exitEditor()
}

/* Leaving the page or the launcher with unsaved edits */

const route = location.hash

/** `popstate` comes before `hashchange`, where the launcher would already remove the editor. */
async function routeChanged() {
	const next = location.hash
	if (!editing.value || !state.dirty || next === route) return
	history.replaceState(null, '', route)
	if (!(await settled())) return
	leaveEditor()
	dialog.value?.close()
	location.hash = next
}
/** While this listener exists, Tauri leaves closing the window to the page. */
let closeGuard: Promise<() => void> | null = null
async function releaseGuard() {
	const guard = closeGuard
	closeGuard = null
	const stop = await guard?.catch(() => null)
	stop?.()
}
watch(
	() => editing.value && state.dirty,
	(guarded) => {
		if (!guarded) void releaseGuard()
		else
			closeGuard ||= getCurrentWindow().listen('tauri://close-requested', async () => {
				if (!(await settled())) return
				await releaseGuard()
				await getCurrentWindow().close()
			})
	},
)
onMounted(() => {
	window.addEventListener('keydown', keydown)
	window.addEventListener('keyup', keyup)
	window.addEventListener('blur', released)
	window.addEventListener('popstate', routeChanged)
})
onUnmounted(() => {
	window.removeEventListener('keydown', keydown)
	window.removeEventListener('keyup', keyup)
	window.removeEventListener('blur', released)
	window.removeEventListener('popstate', routeChanged)
	clearTimeout(messageTimer)
	loads++
	void releaseGuard()
})
defineExpose({ open })
</script>

<template>
	<dialog
		ref="dialog"
		class="gallery-preview"
		:class="{ editing }"
		aria-labelledby="gallery-preview-title"
		@close.self="closed"
		@cancel.self="cancelled"
		@click.self="!editing && dialog?.close()"
	>
		<div v-if="selected" class="preview-layout" @click="clicked">
			<header>
				<div class="preview-title">
					<h2 id="gallery-preview-title">{{ selected.instance_name }}</h2>
					<p>
						{{ selected.name }} · {{ date(selected) }}
						<span v-if="editing && limitNote" v-tooltip="limitNote">
							· {{ picture?.bitmap.width }}×{{ picture?.bitmap.height }}</span
						>
					</p>
				</div>
				<Transition name="preview-swap" mode="out-in">
					<div v-if="editing" key="edit" class="preview-actions">
						<button
							v-tooltip="{ text: 'Отменить', detail: 'Ctrl+Z' }"
							class="icon-button"
							aria-label="Отменить"
							:disabled="!state.canUndo"
							@click="stage?.undo()"
						>
							<Undo2 :size="18" :stroke-width="1.8" />
						</button>
						<button
							v-tooltip="{ text: 'Повторить', detail: 'Ctrl+Y или Ctrl+Shift+Z' }"
							class="icon-button"
							aria-label="Повторить"
							:disabled="!state.canRedo"
							@click="stage?.redo()"
						>
							<Redo2 :size="18" :stroke-width="1.8" />
						</button>
						<button
							v-tooltip="{ text: 'Убрать все правки', detail: 'Можно вернуть через Ctrl+Z' }"
							class="icon-button"
							aria-label="Убрать все правки"
							:disabled="!state.edited"
							@click="stage?.clear()"
						>
							<Trash2 :size="18" :stroke-width="1.8" />
						</button>
					</div>
					<button
						v-else
						key="view"
						v-tooltip="{ text: 'Редактировать', detail: 'Клавиша E' }"
						class="icon-button"
						aria-label="Редактировать скриншот"
						:disabled="!picture"
						@click="edit"
					>
						<Brush :size="18" :stroke-width="1.8" />
					</button>
				</Transition>
				<button
					v-tooltip="{ text: editing ? 'Выйти из редактора' : 'Закрыть', detail: 'Esc' }"
					class="icon-button"
					:aria-label="editing ? 'Выйти из редактора' : 'Закрыть изображение'"
					@click="requestClose"
				>
					<AppIcon name="close" />
				</button>
			</header>
			<div class="preview-body">
				<div class="preview-tools">
					<Transition name="preview-rail">
						<EditorTools
							v-if="editing"
							v-model:tool="tool"
							v-model:panel="panel"
							:settings="settings"
							:sample="(target, strength) => stage?.sample(target, strength)"
							@size="stage?.showSize()"
						/>
					</Transition>
				</div>
				<figure>
					<ScreenshotStage
						v-if="picture"
						:key="picture.id"
						ref="stage"
						:bitmap="picture.bitmap"
						:label="selected.name"
						:pen="pen"
						:panning="panning"
						:still="still"
						@state="Object.assign(state, $event)"
						@begin="began"
					/>
					<p v-else-if="loadError" role="alert">{{ loadError }}</p>
					<i v-else class="preview-loading" role="status" aria-label="Загружаем изображение" />
					<Transition name="preview-message">
						<div
							v-if="message"
							:key="message.text"
							class="preview-message"
							:class="{ error: message.error }"
							:role="message.error ? 'alert' : 'status'"
						>
							<AppIcon :name="message.error ? 'info' : 'check'" :size="16" />
							<span>{{ message.text }}</span>
							<button v-if="message.file" @click="reveal(true, message.file)">
								Показать в папке
							</button>
						</div>
					</Transition>
				</figure>
			</div>
			<Transition name="preview-swap" mode="out-in">
				<footer v-if="editing" key="edit">
					<div class="preview-zoom" role="group" aria-label="Масштаб">
						<button
							v-tooltip="{ text: 'Отдалить', detail: 'Колесо мыши или Ctrl+−' }"
							class="icon-button"
							aria-label="Отдалить"
							@click="stage?.zoomBy(0.8)"
						>
							<ZoomOut :size="17" :stroke-width="1.8" />
						</button>
						<button
							v-tooltip="{ text: 'Настоящий размер', detail: 'Ctrl+1' }"
							class="preview-scale"
							@click="stage?.zoomTo(1)"
						>
							{{ Math.round(state.scale * 100) }}%
						</button>
						<button
							v-tooltip="{ text: 'Приблизить', detail: 'Колесо мыши или Ctrl+=' }"
							class="icon-button"
							aria-label="Приблизить"
							@click="stage?.zoomBy(1.25)"
						>
							<ZoomIn :size="17" :stroke-width="1.8" />
						</button>
						<button
							v-tooltip="{
								text: 'Показать целиком',
								detail: 'Ctrl+0. Сдвиг: пробел или средняя кнопка',
							}"
							class="icon-button"
							aria-label="Показать целиком"
							:disabled="state.fitted"
							@click="stage?.fit()"
						>
							<Maximize :size="16" :stroke-width="1.8" />
						</button>
					</div>
					<b />
					<button
						v-tooltip="{ text: 'Скопировать изображение', detail: 'Ctrl+C' }"
						class="settings-button"
						:disabled="!!busy"
						@click="copyImage"
					>
						<Copy :size="15" :stroke-width="1.8" /><span>Копировать</span>
					</button>
					<button
						v-tooltip="'Сохранить PNG в выбранную папку'"
						class="settings-button"
						:disabled="!!busy"
						@click="exportTo"
					>
						<FolderOutput :size="15" :stroke-width="1.8" /><span>Экспорт</span>
					</button>
					<button
						v-tooltip="'Записать правки в исходный файл'"
						class="settings-button"
						:disabled="!!busy || !state.edited || missing"
						@click="replaceOriginal"
					>
						<Replace :size="15" :stroke-width="1.8" /><span>Заменить</span>
					</button>
					<button
						v-tooltip="{ text: 'Новый файл рядом с оригиналом', detail: 'Ctrl+S' }"
						class="settings-button primary"
						:disabled="!!busy || !state.edited || missing"
						@click="saveCopy"
					>
						<Save :size="15" :stroke-width="1.8" />
						<span>{{ busy === 'copy' ? 'Сохраняем…' : 'Сохранить копию' }}</span>
					</button>
				</footer>
				<footer v-else key="view">
					<button class="settings-button" :disabled="position <= 0" @click="step(-1)">Назад</button>
					<span v-if="missing">Файл удалён</span>
					<span v-else>{{ position + 1 }} / {{ shots.length }}</span>
					<button
						class="settings-button"
						:disabled="missing || position >= shots.length - 1"
						@click="step(1)"
					>
						Далее
					</button>
					<b />
					<button class="settings-button" :disabled="missing" @click="reveal(true)">
						Показать в папке
					</button>
					<button class="settings-button primary" :disabled="missing" @click="reveal(false)">
						Открыть файл
					</button>
				</footer>
			</Transition>
		</div>
		<dialog
			ref="question"
			class="modal gallery-question"
			aria-labelledby="gallery-question-title"
			@close="reply('cancel')"
		>
			<template v-if="asked">
				<h2 id="gallery-question-title">{{ asked.title }}</h2>
				<p class="modal-intro">{{ asked.text }}</p>
				<div class="dialog-actions">
					<button
						v-for="action in asked.actions"
						:key="action.id"
						type="button"
						class="button"
						:class="action.tone"
						@click="reply(action.id)"
					>
						{{ action.label }}
					</button>
				</div>
			</template>
		</dialog>
	</dialog>
</template>

<style scoped>
.gallery-preview {
	--preview-width: min(1000px, calc(100vw - 48px));
	width: var(--preview-width);
	height: min(calc(var(--preview-width) * 0.5625 + 124px), calc(100vh - 48px));
	max-width: none;
	max-height: none;
	padding: 0;
	border: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(27px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	overflow: hidden;
	transition:
		width calc(320ms * var(--ui-motion, 1)) var(--ease-out-expo),
		height calc(320ms * var(--ui-motion, 1)) var(--ease-out-expo),
		opacity var(--motion-base) ease-in-out,
		transform var(--motion-base) ease-in-out,
		overlay var(--motion-base) allow-discrete,
		display var(--motion-base) allow-discrete;
}
.gallery-preview.editing {
	width: min(1680px, calc(100vw - 32px));
	height: calc(100vh - 32px);
}
.gallery-question.modal {
	width: min(500px, calc(100vw - 32px));
}
.preview-layout {
	display: flex;
	flex-direction: column;
	height: 100%;
}
header {
	display: flex;
	flex: none;
	align-items: center;
	gap: 6px;
	height: 64px;
	padding: 0 18px 0 26px;
}
.preview-title {
	flex: 1;
	min-width: 0;
}
.preview-title :is(h2, p) {
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.preview-title h2 {
	margin: 0;
	font-size: calc(18px * var(--ui-text, 1));
	font-weight: 600;
	line-height: 1.25;
}
.preview-title p {
	margin: 3px 0 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.preview-actions {
	display: flex;
	gap: 4px;
	margin-right: 4px;
	padding-right: 10px;
	border-right: 1px solid var(--figma-border);
}
.icon-button {
	flex: none;
	width: 36px;
	height: 36px;
	border-radius: calc(11px * var(--ui-round, 1));
	transition:
		background-color var(--motion-base),
		color var(--motion-base),
		opacity var(--motion-base),
		transform var(--motion-base) var(--ease-out-expo);
}
.icon-button:active:not(:disabled) {
	transform: scale(0.9);
}
.icon-button:disabled {
	background: none;
	cursor: default;
	opacity: 0.35;
}
.preview-body {
	display: flex;
	flex: 1;
	min-height: 0;
}
.preview-tools {
	position: relative;
	z-index: 1;
	flex: none;
	width: 0;
	transition: width calc(320ms * var(--ui-motion, 1)) var(--ease-out-expo);
}
.editing .preview-tools {
	width: 64px;
}
figure {
	position: relative;
	display: grid;
	flex: 1;
	place-items: center;
	min-width: 0;
	min-height: 0;
	margin: 0;
	background: #0c0c0c;
	overflow: hidden;
}
figure > p {
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
}
.preview-loading {
	display: block;
	width: 100%;
	height: 100%;
	background: var(--tone-sunken);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.preview-message {
	position: absolute;
	z-index: 6;
	bottom: 16px;
	left: 50%;
	display: flex;
	align-items: center;
	gap: 9px;
	width: max-content;
	max-width: calc(100% - 32px);
	padding: 10px 14px;
	border: 1px solid var(--figma-border);
	border-radius: calc(14px * var(--ui-round, 1));
	background: var(--tone-sunken);
	box-shadow: 0 10px 30px rgb(0 0 0 / calc(var(--ui-shadow, 0.5) * 1.2));
	color: var(--figma-text-soft);
	font-size: calc(12.5px * var(--ui-text, 1));
	transform: translateX(-50%);
}
.preview-message svg {
	flex: none;
}
.preview-message span {
	overflow-wrap: anywhere;
}
.preview-message.error {
	color: var(--tone-danger);
}
.preview-message button {
	flex: none;
	padding: 0;
	border: 0;
	background: none;
	color: var(--figma-text);
	font: inherit;
	text-decoration: underline;
	text-underline-offset: 3px;
	cursor: pointer;
}
footer {
	display: flex;
	flex: none;
	align-items: center;
	gap: 10px;
	height: 60px;
	padding: 0 22px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
footer > b {
	flex: 1;
}
.editing footer {
	padding-left: 14px;
}
.preview-zoom {
	display: flex;
	align-items: center;
	gap: 2px;
}
.preview-scale {
	min-width: 54px;
	height: 32px;
	padding: 0 6px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: none;
	color: var(--figma-text-soft);
	font: inherit;
	font-variant-numeric: tabular-nums;
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.preview-scale:hover {
	background: var(--tone-raised);
}
.preview-rail-enter-active,
.preview-rail-leave-active {
	transition:
		opacity var(--motion-slow) ease-out,
		transform calc(320ms * var(--ui-motion, 1)) var(--ease-out-expo);
}
.preview-rail-enter-from,
.preview-rail-leave-to {
	opacity: 0;
	transform: translateX(-64px);
}
.preview-swap-enter-active,
.preview-swap-leave-active {
	transition:
		opacity var(--motion-fast) ease,
		transform var(--motion-base) var(--ease-out-expo);
}
.preview-swap-enter-from {
	opacity: 0;
	transform: translateY(6px);
}
.preview-swap-leave-to {
	opacity: 0;
}
.preview-message-enter-active,
.preview-message-leave-active {
	transition:
		opacity var(--motion-base) ease,
		transform var(--motion-slow) var(--ease-out-expo);
}
.preview-message-enter-from,
.preview-message-leave-to {
	opacity: 0;
	transform: translate(-50%, 12px);
}
</style>
