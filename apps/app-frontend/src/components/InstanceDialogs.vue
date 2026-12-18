<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import AppIcon from './AppIcon.vue'
import InstanceIcon from './InstanceIcon.vue'
import {
	gameApi,
	displayError,
	loaderNames,
	type GameVersion,
	type Instance,
	type Loader,
	type LoaderVersion,
} from '../game-api'
import { requestFor, useInstanceActions, type ManageAction } from '../instance-actions'
import { library } from '../library-store'
import type { Settings } from '../models'

const props = defineProps<{
	settings: Settings
	memoryBudget: { physical_mb: number | null; maximum_mb: number }
}>()
const actions = useInstanceActions()
const { busy, error } = actions
const createDialog = ref<HTMLDialogElement | null>(null)
const manageDialog = ref<HTMLDialogElement | null>(null)
const nameInput = ref<HTMLInputElement | null>(null)
const createName = ref('')
const gameVersion = ref('')
const loader = ref<Loader>('vanilla')
const loaderVersion = ref('')
const versions = ref<GameVersion[]>([])
const loaderVersions = ref<LoaderVersion[]>([])
const metadataLoading = ref(false)
const metadataError = ref('')
const includeSnapshots = ref(false)
const managed = ref<Instance | null>(null)
const manageName = ref('')
const manageMemory = ref(4096)
const manageJava = ref('')
const manageJavaEnabled = ref(false)
const manageJavaMessage = ref('')
const manageWindowEnabled = ref(false)
const manageWindowWidth = ref(854)
const manageWindowHeight = ref(480)
const manageFullscreen = ref(false)
const manageAction = ref<ManageAction>('rename')
const packSettingsTab = ref<'main' | 'installation' | 'overrides'>('main')
let metadataGeneration = 0
const visibleVersions = computed(() =>
	versions.value.filter((version) => includeSnapshots.value || version.type === 'release'),
)
async function loadMetadata() {
	metadataLoading.value = true
	metadataError.value = ''
	try {
		versions.value = await gameApi.gameVersions()
		gameVersion.value = versions.value.find((version) => version.type === 'release')?.id || ''
	} catch (reason) {
		metadataError.value = displayError(reason)
	} finally {
		metadataLoading.value = false
	}
}
async function loadLoaderVersions() {
	const generation = ++metadataGeneration
	loaderVersions.value = []
	loaderVersion.value = ''
	if (loader.value === 'vanilla' || !gameVersion.value) {
		metadataLoading.value = false
		metadataError.value = ''
		return
	}
	metadataLoading.value = true
	metadataError.value = ''
	try {
		const result = await gameApi.loaderVersions(loader.value, gameVersion.value)
		if (generation === metadataGeneration) {
			loaderVersions.value = result
			loaderVersion.value = result.find((version) => version.stable)?.id || result[0]?.id || ''
			if (!result.length)
				metadataError.value =
					'Для этой версии Minecraft загрузчик недоступен. Выберите другую версию.'
		}
	} catch (reason) {
		if (generation === metadataGeneration) metadataError.value = displayError(reason)
	} finally {
		if (generation === metadataGeneration) metadataLoading.value = false
	}
}
async function showCreate() {
	createName.value = ''
	loader.value = 'vanilla'
	metadataError.value = ''
	error.value = ''
	createDialog.value?.showModal()
	await nextTick()
	nameInput.value?.focus()
	await loadMetadata()
}
async function createInstance() {
	if (
		!createName.value.trim() ||
		!gameVersion.value ||
		(loader.value !== 'vanilla' && !loaderVersion.value)
	) {
		metadataError.value = 'Укажите название, версию Minecraft и доступную версию загрузчика.'
		return
	}
	busy.value = true
	metadataError.value = ''
	try {
		const result = await gameApi.create({
			name: createName.value.trim(),
			game_version: gameVersion.value,
			loader: loader.value,
			loader_version: loader.value === 'vanilla' ? null : loaderVersion.value,
			memory_mb: props.settings.memory_mb,
			window_width: null,
			window_height: null,
			fullscreen: null,
			java_path: Object.values(props.settings.java_paths).some(Boolean)
				? null
				: props.settings.java_path || null,
		})
		createDialog.value?.close()
		await library.refresh(true)
		location.hash = `/library/${result.id}`
	} catch (reason) {
		metadataError.value = displayError(reason)
	} finally {
		busy.value = false
	}
}
function showManage(instance: Instance, action: ManageAction) {
	managed.value = instance
	manageName.value = action === 'duplicate' ? `${instance.name} — копия` : instance.name
	manageMemory.value = instance.memory_mb
	manageJava.value = instance.java_path || ''
	manageJavaEnabled.value = !!instance.java_path
	manageJavaMessage.value = ''
	manageWindowEnabled.value =
		(instance.window_width != null && instance.window_height != null) || instance.fullscreen != null
	manageWindowWidth.value = instance.window_width ?? props.settings.window_width ?? 854
	manageWindowHeight.value = instance.window_height ?? props.settings.window_height ?? 480
	manageFullscreen.value = instance.fullscreen ?? props.settings.fullscreen ?? false
	manageAction.value = action
	packSettingsTab.value = 'main'
	error.value = ''
	if (!manageDialog.value?.open) manageDialog.value?.showModal()
	if (action === 'configure')
		void nextTick(() =>
			manageDialog.value
				?.querySelector<HTMLElement>('#manage-title')
				?.focus({ preventScroll: true }),
		)
}
async function saveManagedName() {
	if (!managed.value || manageName.value.trim() === managed.value.name) return
	manageAction.value = 'rename'
	await manageInstance()
}
async function pickManagedJava() {
	if (!managed.value) return
	try {
		const runtime = await gameApi.pickJava(managed.value.id)
		if (runtime) {
			manageJava.value = runtime.path
			manageJavaEnabled.value = true
		}
	} catch (reason) {
		error.value = displayError(reason)
	}
}
async function detectManagedJava() {
	if (!managed.value) return
	try {
		const runtime = await gameApi.detectInstanceJava(managed.value.id)
		if (runtime) {
			manageJava.value = runtime.path
			manageJavaEnabled.value = true
			manageJavaMessage.value = `Найдена Java ${runtime.major}. Сохраните настройку.`
		} else manageJavaMessage.value = 'Подходящая Java не найдена на устройстве.'
	} catch (reason) {
		error.value = displayError(reason)
	}
}
async function manageInstance() {
	const instance = managed.value
	if (!instance) return
	if (manageAction.value === 'configure' && manageJavaEnabled.value && !manageJava.value.trim()) {
		error.value = 'Укажите исполняемый файл Java или отключите переопределение.'
		return
	}
	if (
		manageAction.value === 'configure' &&
		manageWindowEnabled.value &&
		(!Number.isInteger(manageWindowWidth.value) ||
			!Number.isInteger(manageWindowHeight.value) ||
			manageWindowWidth.value < 320 ||
			manageWindowWidth.value > 7680 ||
			manageWindowHeight.value < 240 ||
			manageWindowHeight.value > 4320)
	) {
		error.value = 'Укажите ширину 320–7680 и высоту 240–4320.'
		return
	}
	const success = await actions.run(
		async () => {
			if (manageAction.value === 'delete') {
				await actions.remove(instance)
			} else if (manageAction.value === 'duplicate')
				await gameApi.duplicate(instance.id, manageName.value.trim())
			else if (manageAction.value === 'configure')
				await gameApi.edit(instance.id, {
					...requestFor(instance, instance.name),
					memory_mb: manageMemory.value,
					window_width: manageWindowEnabled.value ? manageWindowWidth.value : null,
					window_height: manageWindowEnabled.value ? manageWindowHeight.value : null,
					fullscreen: manageWindowEnabled.value ? manageFullscreen.value : null,
					java_path: manageJavaEnabled.value ? manageJava.value.trim() : null,
				})
			else await gameApi.edit(instance.id, requestFor(instance, manageName.value.trim()))
		},
		manageAction.value === 'delete' ? 'Сборка удалена из библиотеки' : 'Библиотека обновлена',
	)
	if (success) manageDialog.value?.close()
}
async function repair(instance: Instance) {
	manageDialog.value?.close()
	await actions.repair(instance)
}
watch([loader, gameVersion], () => void loadLoaderVersions())
// An open settings window follows the real state: installation progress, launch, rename.
watch(library.instances, (instances) => {
	if (managed.value)
		managed.value = instances.find((item) => item.id === managed.value?.id) || managed.value
})
onMounted(() => {
	actions.dialogs.value = { openCreate: () => void showCreate(), openManage: showManage }
})
onUnmounted(() => {
	actions.dialogs.value = null
})
</script>

<template>
	<div class="instance-dialogs">
		<dialog
			ref="createDialog"
			class="modal create-instance-modal"
			aria-labelledby="create-instance-title"
		>
			<button
				class="modal-close icon-button"
				aria-label="Закрыть создание сборки"
				:disabled="busy"
				@click="createDialog?.close()"
			>
				<AppIcon name="close" />
			</button>
			<h2 id="create-instance-title">Создать сборку</h2>
			<p class="modal-intro">Файлы Minecraft и загрузчика скачиваются из официальных источников.</p>
			<form @submit.prevent="createInstance">
				<label for="instance-name">Название</label
				><input
					id="instance-name"
					ref="nameInput"
					v-model="createName"
					name="instance-name"
					autocomplete="off"
					maxlength="80"
					placeholder="Например, Мой новый мир"
					required
					:disabled="busy"
				/>
				<fieldset class="loader-chips" :disabled="busy || metadataLoading">
					<legend>Загрузчик</legend>
					<label v-for="(name, id) in loaderNames" :key="id"
						><input v-model="loader" type="radio" name="instance-loader" :value="id" /><span>{{
							name
						}}</span></label
					>
				</fieldset>
				<label for="instance-version">Версия Minecraft</label
				><select
					id="instance-version"
					v-model="gameVersion"
					:disabled="busy || metadataLoading"
					required
				>
					<option v-if="!visibleVersions.length" value="">
						{{ metadataLoading ? 'Загружаем…' : 'Нет доступных версий' }}
					</option>
					<option v-for="version in visibleVersions" :key="version.id" :value="version.id">
						{{ version.id }}
					</option>
				</select>
				<label v-if="loader !== 'vanilla'" for="loader-version"
					>Версия {{ loaderNames[loader] }}</label
				><select
					v-if="loader !== 'vanilla'"
					id="loader-version"
					v-model="loaderVersion"
					:disabled="busy || metadataLoading"
					required
				>
					<option v-if="!loaderVersions.length" value="">
						{{ metadataLoading ? 'Загружаем…' : 'Нет совместимой версии' }}
					</option>
					<option v-for="version in loaderVersions" :key="version.id" :value="version.id">
						{{ version.id }}{{ version.stable ? '' : ' · preview' }}
					</option></select
				><label class="checkbox-row"
					><input v-model="includeSnapshots" type="checkbox" />Показывать snapshots Minecraft</label
				>
				<div v-if="metadataError" class="banner error" role="alert">
					{{ metadataError
					}}<button
						type="button"
						class="icon-button"
						aria-label="Повторить загрузку версий"
						@click="loadMetadata"
					>
						<AppIcon name="refresh" :size="16" />
					</button>
				</div>
				<p class="field-help">
					Память: {{ (settings.memory_mb / 1024).toFixed(1) }} ГБ. Её и Java можно изменить в
					настройках сборки.
				</p>
				<button class="button primary full-width" :disabled="busy || metadataLoading">
					{{ busy ? 'Создаём…' : 'Создать сборку' }}<AppIcon name="plus" :size="18" />
				</button>
			</form>
		</dialog>
		<dialog
			ref="manageDialog"
			class="modal"
			:class="{ 'figma-pack-settings-dialog': manageAction === 'configure' }"
			aria-labelledby="manage-title"
		>
			<div
				v-if="manageAction === 'configure' && managed"
				class="figma-pack-settings"
				data-figma-node="3:11"
			>
				<header class="figma-pack-header">
					<img class="figma-pack-mark" :src="managed.icon || '/figma/8aecb.png'" alt="" />
					<span>{{ managed.name }}</span
					><b id="manage-title" tabindex="-1">Настройки</b>
					<button aria-label="Закрыть окно" :disabled="busy" @click="manageDialog?.close()">
						<img src="/figma/20469.svg" alt="" />
					</button>
				</header>
				<nav class="figma-pack-nav" aria-label="Разделы настроек сборки">
					<button
						:class="{ selected: packSettingsTab === 'main' }"
						@click="packSettingsTab = 'main'"
					>
						<i style="--icon: url(/figma/4b87e.svg)" aria-hidden="true" />Основные
					</button>
					<button
						:class="{ selected: packSettingsTab === 'installation' }"
						@click="packSettingsTab = 'installation'"
					>
						<i style="--icon: url(/figma/2de22.svg)" aria-hidden="true" />Установка
					</button>
					<button
						:class="{ selected: packSettingsTab === 'overrides' }"
						@click="packSettingsTab = 'overrides'"
					>
						<i style="--icon: url(/figma/f2524.svg)" aria-hidden="true" />Переопределения
					</button>
				</nav>
				<div
					class="figma-pack-body"
					:class="{ 'figma-pack-body-overrides': packSettingsTab === 'overrides' }"
				>
					<div v-if="packSettingsTab === 'main'" class="figma-pack-main" data-figma-node="3:11">
						<label class="figma-pack-field"
							><strong>Название</strong><input v-model="manageName" maxlength="80" :disabled="busy"
						/></label>
						<button
							v-if="manageName.trim() !== managed.name"
							class="figma-pack-button red"
							:disabled="busy || !manageName.trim()"
							@click="saveManagedName"
						>
							Сохранить название
						</button>
						<div class="figma-pack-section">
							<strong>Создание копии сборки</strong
							><button
								class="figma-pack-button"
								:disabled="busy"
								@click="showManage(managed, 'duplicate')"
							>
								<img src="/figma/165b7.svg" alt="" />Создать копию
							</button>
							<p>Создаёт копию сборки, включая миры, настройки, моды и другой контент.</p>
						</div>
						<div class="figma-pack-section">
							<strong>Удаление сборки</strong
							><button
								class="figma-pack-button red"
								:disabled="busy"
								@click="showManage(managed, 'delete')"
							>
								<img src="/figma/94db2.svg" alt="" />Удалить сборку
							</button>
							<p>Файлы сборки будут перемещены в локальную корзину лаунчера.</p>
						</div>
						<div class="figma-pack-icon">
							<strong>Иконка</strong>
							<button
								class="figma-pack-icon-button"
								aria-label="Изменить иконку сборки"
								:disabled="busy"
								@click="actions.chooseIcon(managed)"
							>
								<InstanceIcon :src="managed.icon" cover /><span>Изменить</span>
							</button>
						</div>
					</div>
					<div
						v-else-if="packSettingsTab === 'installation'"
						class="figma-pack-install"
						data-figma-node="3:422"
					>
						<div class="figma-pack-install-group">
							<strong>Сведения об установке</strong>
							<div class="figma-pack-install-box">
								<span
									>Платформа<strong>{{ loaderNames[managed.loader] }}</strong></span
								><span
									>Версия игры<strong>{{ managed.game_version }}</strong></span
								><span
									>Версия {{ loaderNames[managed.loader]
									}}<strong>{{ managed.loader_version || '—' }}</strong></span
								>
								<span class="wide"
									>Папка<strong :title="managed.directory">{{ managed.directory }}</strong></span
								>
							</div>
						</div>
						<div class="figma-pack-install-group">
							<strong>Исправление сборки</strong>
							<button
								class="figma-pack-button"
								:disabled="
									busy ||
									actions.isBusy(managed.id) ||
									managed.status !== 'ready' ||
									managed.kind === 'official'
								"
								:title="
									managed.kind === 'official'
										? 'Исправление официальных сборок пока недоступно'
										: managed.status !== 'ready'
											? 'Сначала установите сборку'
											: 'Проверить и восстановить файлы Minecraft и загрузчика'
								"
								@click="repair(managed)"
							>
								<img src="/figma/8c5ab.svg" alt="" />Исправить
							</button>
							<p>
								Проверяет и восстанавливает файлы Minecraft и загрузчика. Пользовательский контент
								остаётся в сборке.
							</p>
						</div>
					</div>
					<div v-else class="figma-pack-overrides">
						<section class="figma-pack-window-section" data-figma-node="3:463">
							<div class="figma-pack-window-intro">
								<div>
									<strong>Переопределение настроек окна</strong>
									<p>Настройка полноэкранного режима и разрешения при запуске для этой сборки.</p>
								</div>
								<button
									class="figma-settings-switch"
									:class="{ on: manageWindowEnabled }"
									:aria-pressed="manageWindowEnabled"
									aria-label="Переопределить настройки окна для сборки"
									:disabled="busy"
									@click="manageWindowEnabled = !manageWindowEnabled"
								/>
							</div>
							<div class="figma-settings-window-row">
								<span
									><strong>Полноэкранный режим</strong
									><small>Запускать игру в полноэкранном режиме (через options.txt).</small></span
								><button
									class="figma-settings-switch"
									:class="{ on: manageFullscreen }"
									:aria-pressed="manageFullscreen"
									:disabled="busy || !manageWindowEnabled"
									aria-label="Полноэкранный режим этой сборки"
									@click="manageFullscreen = !manageFullscreen"
								/>
							</div>
							<label class="figma-settings-window-row"
								><span><strong>Ширина</strong><small>Ширина окна игры при запуске.</small></span
								><input
									v-model.number="manageWindowWidth"
									type="number"
									min="320"
									max="7680"
									:disabled="busy || !manageWindowEnabled"
									aria-label="Ширина окна этой сборки"
							/></label>
							<label class="figma-settings-window-row"
								><span><strong>Высота</strong><small>Высота окна игры при запуске.</small></span
								><input
									v-model.number="manageWindowHeight"
									type="number"
									min="240"
									max="4320"
									:disabled="busy || !manageWindowEnabled"
									aria-label="Высота окна этой сборки"
							/></label>
							<div class="figma-pack-window-intro">
								<div>
									<strong>Переопределение выделенной памяти</strong>
									<p>Настройка выделения памяти отдельно для этой сборки.</p>
								</div>
								<span
									class="figma-settings-switch on"
									aria-label="Для этой сборки задана отдельная память"
								/>
							</div>
							<label class="figma-pack-memory"
								><small>512 MB</small
								><input
									v-model.number="manageMemory"
									type="range"
									min="512"
									:max="memoryBudget.maximum_mb"
									step="256"
									:disabled="busy"
								/><small>{{ (memoryBudget.maximum_mb / 1024).toFixed(1) }} ГБ</small
								><output>{{ manageMemory }}</output></label
							>
						</section>
						<section class="figma-pack-java-override" data-figma-node="3:530">
							<div class="figma-pack-override-intro">
								<div>
									<strong>Переопределение расположения Java</strong>
									<p>Выбрать другую установку Java в сборке.</p>
								</div>
								<button
									class="figma-settings-switch"
									:class="{ on: manageJavaEnabled }"
									:aria-pressed="manageJavaEnabled"
									aria-label="Переопределить Java для сборки"
									:disabled="busy"
									@click="manageJavaEnabled = !manageJavaEnabled"
								/>
							</div>
							<div class="figma-pack-java-card">
								<div class="figma-pack-java-path">
									<input
										v-model="manageJava"
										:disabled="busy || !manageJavaEnabled"
										placeholder="Автоматический выбор Java"
										aria-label="Путь Java для этой сборки"
									/><img v-if="manageJavaEnabled && manageJava" src="/figma/c00b7.svg" alt="" />
								</div>
								<div class="figma-pack-java-actions">
									<button :disabled="busy" @click="detectManagedJava">
										<img src="/figma/2c95b.svg" alt="" />Обнаружить</button
									><button :disabled="busy" @click="pickManagedJava">
										<img src="/figma/8c998.svg" alt="" />Указать
									</button>
								</div>
							</div>
							<p v-if="manageJavaMessage" class="figma-pack-java-message" role="status">
								{{ manageJavaMessage }}
							</p>
						</section>
						<button class="figma-pack-button red" :disabled="busy" @click="manageInstance">
							Сохранить
						</button>
					</div>
				</div>
				<div v-if="error" class="banner error figma-pack-error" role="alert">{{ error }}</div>
			</div>
			<template v-else>
				<button
					class="modal-close icon-button"
					aria-label="Закрыть окно"
					:disabled="busy"
					@click="manageDialog?.close()"
				>
					<AppIcon name="close" />
				</button>
				<h2 id="manage-title">
					{{
						manageAction === 'delete'
							? 'Удалить сборку?'
							: manageAction === 'duplicate'
								? 'Создать копию'
								: manageAction === 'configure'
									? 'Параметры сборки'
									: 'Название сборки'
					}}
				</h2>
				<p class="modal-intro">
					{{
						manageAction === 'delete'
							? `«${managed?.name}» исчезнет из библиотеки. Файлы сборки будут перемещены в локальную корзину лаунчера.`
							: manageAction === 'configure'
								? 'RAM, Java и настройки окна используются только этой сборкой. Версия Minecraft и загрузчик сохраняются.'
								: 'Имя помогает найти свой мир в библиотеке.'
					}}
				</p>
				<form @submit.prevent="manageInstance">
					<template v-if="manageAction === 'configure'"
						><label for="instance-memory"
							>Оперативная память · {{ (manageMemory / 1024).toFixed(1) }} ГБ</label
						><input
							id="instance-memory"
							v-model.number="manageMemory"
							type="range"
							min="512"
							:max="memoryBudget.maximum_mb"
							step="256"
							:disabled="busy"
						/><label for="instance-java" class="field-label-spaced"
							>Путь к исполняемому файлу Java</label
						><input
							id="instance-java"
							v-model="manageJava"
							name="instance-java"
							autocomplete="off"
							spellcheck="false"
							placeholder="Автоматический выбор установленной Java"
							:disabled="busy"
						/>
						<button type="button" class="button secondary" @click="pickManagedJava">
							Выбрать Java вручную
						</button>
						<p class="field-help">
							Укажи путь к java, например /usr/lib/jvm/java-21-openjdk/bin/java. Лаунчер проверит
							версию перед установкой и запуском.
						</p></template
					>
					<template v-else-if="manageAction !== 'delete'"
						><label for="manage-name">Название</label
						><input
							id="manage-name"
							v-model="manageName"
							name="manage-name"
							maxlength="80"
							autocomplete="off"
							required
					/></template>
					<div v-if="error" class="banner error" role="alert">{{ error }}</div>
					<div class="dialog-actions">
						<button
							type="button"
							class="button subtle"
							:disabled="busy"
							@click="manageDialog?.close()"
						>
							Отмена</button
						><button
							class="button"
							:class="manageAction === 'delete' ? 'danger' : 'primary'"
							:disabled="busy"
						>
							{{ busy ? 'Сохраняем…' : manageAction === 'delete' ? 'Удалить сборку' : 'Сохранить' }}
						</button>
					</div>
				</form>
			</template>
		</dialog>
	</div>
</template>
