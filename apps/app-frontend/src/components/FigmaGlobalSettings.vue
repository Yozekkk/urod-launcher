<script setup lang="ts">
import { ref, watch } from 'vue'
import { displayError, gameApi } from '../game-api'
import type { useLauncherUpdates } from '../launcher-updates'
import type { Settings } from '../models'
import AppIcon from './AppIcon.vue'
import AppearancePanel from './settings/AppearancePanel.vue'
import LauncherPanel from './settings/LauncherPanel.vue'
import PerformancePanel from './settings/PerformancePanel.vue'
import SettingRow from './settings/SettingRow.vue'
import SettingsSwitch from './settings/SettingsSwitch.vue'
import StoragePanel from './settings/StoragePanel.vue'
import UpdatesPanel from './settings/UpdatesPanel.vue'

type Section =
	'global' | 'java' | 'resources' | 'launcher' | 'updates' | 'performance' | 'appearance'
defineProps<{
	memoryBudget: { physical_mb: number | null; maximum_mb: number }
	dataDir: string
	busy: boolean
	changed: boolean
	savedChannel: Settings['release_channel']
	version: string
	online: boolean
	updates: ReturnType<typeof useLauncherUpdates>
	autostart: boolean
	autostartAvailable: boolean
	/** Animations are off right now, whichever setting did it. */
	still: boolean
}>()
const emit = defineEmits<{
	close: []
	save: []
	toggleAutostart: []
	about: []
	restart: []
	saveLook: [name: string]
	removeLook: [name: string]
}>()
const settings = defineModel<Settings>({ required: true })
const groups: {
	title: string
	items: { id: Section; label: string; image?: string; icon?: string }[]
}[] = [
	{
		title: 'Сборки',
		items: [
			{ id: 'global', label: 'Глобальные настройки', image: '/figma/38640.svg' },
			{ id: 'java', label: 'Расположение Java', image: '/figma/6a8c5.svg' },
			{ id: 'resources', label: 'Управление ресурсами', image: '/figma/bd47c.svg' },
		],
	},
	{
		title: 'Лаунчер',
		items: [
			{ id: 'launcher', label: 'Общие', icon: 'settings' },
			{ id: 'updates', label: 'Обновления', icon: 'refresh' },
			{ id: 'performance', label: 'Производительность', icon: 'gauge' },
			{ id: 'appearance', label: 'Внешний вид', icon: 'moon' },
		],
	},
]
const section = ref<Section>('global')
const body = ref<HTMLElement | null>(null)
const javaBusy = ref(0)
const javaMessage = ref('')
const resourceMessage = ref('')
watch(section, () => body.value?.scrollTo({ top: 0 }), { flush: 'post' })

const inputNumber = (event: Event) => Number((event.target as HTMLInputElement).value)
// Width and height are stored together, so the missing one gets the Minecraft default.
function updateWindowSize(dimension: 'width' | 'height', event: Event) {
	const value = inputNumber(event)
	if (!value) {
		settings.value.window_width = null
		settings.value.window_height = null
		return
	}
	settings.value.window_width = dimension === 'width' ? value : (settings.value.window_width ?? 854)
	settings.value.window_height =
		dimension === 'height' ? value : (settings.value.window_height ?? 480)
}
function setJava(major: number, path: string) {
	settings.value.java_paths = { ...settings.value.java_paths, [major]: path }
}
async function withJava(major: number, action: () => Promise<string>) {
	javaBusy.value = major
	javaMessage.value = ''
	try {
		javaMessage.value = await action()
	} catch (reason) {
		javaMessage.value = displayError(reason)
	} finally {
		javaBusy.value = 0
	}
}
const installJava = (major: number) =>
	withJava(major, async () => {
		setJava(major, (await gameApi.javaDownload(major)).path)
		return `Java ${major} установлена и проверена.`
	})
const detectJava = (major: number) =>
	withJava(major, async () => {
		const runtime = (await gameApi.javaRuntimes()).find((item) => item.major === major)
		if (!runtime) return `Java ${major} не найдена на этом устройстве.`
		setJava(major, runtime.path)
		return `Найдена Java ${major}. Сохраните настройку.`
	})
const chooseJava = (major: number) =>
	withJava(major, async () => {
		const runtime = await gameApi.pickJava()
		if (!runtime) return ''
		if (runtime.major !== major)
			return `Выбрана Java ${runtime.major}; для этого поля нужна Java ${major}.`
		setJava(major, runtime.path)
		return `Java ${major} проверена. Сохраните настройку.`
	})
async function openBackupFolder() {
	resourceMessage.value = ''
	try {
		await gameApi.openBackupFolder()
	} catch (reason) {
		resourceMessage.value = displayError(reason)
	}
}
</script>

<template>
	<section class="settings-window" aria-label="Настройки лаунчера">
		<header>
			<h1>Настройки</h1>
			<Transition name="fade">
				<button
					v-if="changed"
					class="settings-button primary settings-save"
					:disabled="busy"
					@click="emit('save')"
				>
					{{ busy ? 'Сохранение…' : 'Сохранить' }}
				</button>
			</Transition>
			<button class="settings-close" aria-label="Закрыть настройки" @click="emit('close')">
				<img src="/figma/20469.svg" width="14" height="14" alt="" />
			</button>
		</header>
		<nav aria-label="Разделы настроек">
			<template v-for="group in groups" :key="group.title">
				<h2>{{ group.title }}</h2>
				<button
					v-for="item in group.items"
					:key="item.id"
					:class="{ selected: section === item.id }"
					:aria-current="section === item.id ? 'true' : undefined"
					@click="section = item.id"
				>
					<i
						v-if="item.image"
						:style="{ maskImage: `url(${item.image})` }"
						aria-hidden="true"
					/><AppIcon v-else-if="item.icon" :name="item.icon" :size="15" />{{ item.label }}
				</button>
			</template>
		</nav>
		<div ref="body" class="settings-body">
			<Transition name="settings-panel" mode="out-in">
				<div v-if="section === 'global'" class="settings-panel" data-figma-node="3:280">
					<h2>Окно</h2>
					<SettingRow
						title="Полноэкранный режим"
						detail="Запускать игру в полноэкранном режиме (через options.txt)."
					>
						<SettingsSwitch
							label="Полноэкранный режим"
							:model-value="settings.fullscreen === true"
							@update:model-value="settings.fullscreen = $event"
						/>
					</SettingRow>
					<SettingRow title="Ширина" detail="Ширина окна игры при запуске.">
						<input
							class="settings-input settings-number"
							type="number"
							min="320"
							max="7680"
							:value="settings.window_width ?? ''"
							placeholder="854"
							aria-label="Ширина окна игры"
							@change="updateWindowSize('width', $event)"
						/>
					</SettingRow>
					<SettingRow title="Высота" detail="Высота окна игры при запуске.">
						<input
							class="settings-input settings-number"
							type="number"
							min="240"
							max="4320"
							:value="settings.window_height ?? ''"
							placeholder="480"
							aria-label="Высота окна игры"
							@change="updateWindowSize('height', $event)"
						/>
					</SettingRow>
					<h2>Java и память</h2>
					<SettingRow
						stacked
						title="Выделенная память"
						:detail="`По умолчанию для новых сборок. ОЗУ компьютера: ${
							memoryBudget.physical_mb === null
								? 'не определена'
								: `${(memoryBudget.physical_mb / 1024).toFixed(1)} ГБ`
						}. Часть памяти оставлена системе.`"
					>
						<label class="settings-range">
							<span>512 МБ</span>
							<input
								v-model.number="settings.memory_mb"
								type="range"
								min="512"
								:max="memoryBudget.maximum_mb"
								step="256"
								aria-label="Выделенная память"
							/>
							<span>{{ (memoryBudget.maximum_mb / 1024).toFixed(1) }} ГБ</span>
							<output>{{ settings.memory_mb }}</output>
						</label>
					</SettingRow>
				</div>
				<div v-else-if="section === 'java'" class="settings-panel" data-figma-node="3:104">
					<p v-if="javaMessage" class="settings-message" role="status">{{ javaMessage }}</p>
					<section v-for="major in [25, 21, 17, 8]" :key="major" class="settings-java">
						<h2>Расположение Java {{ major }}</h2>
						<div>
							<label>
								<input
									class="settings-input"
									:value="settings.java_paths[String(major)] || ''"
									:aria-label="`Путь к Java ${major}`"
									placeholder="Автоматически"
									spellcheck="false"
									@input="setJava(major, ($event.target as HTMLInputElement).value)"
								/>
								<img v-if="settings.java_paths[String(major)]" src="/figma/c00b7.svg" alt="" />
							</label>
							<p>
								<button
									class="settings-button"
									:disabled="busy || !!javaBusy"
									@click="installJava(major)"
								>
									<img src="/figma/2c95b.svg" alt="" />{{
										javaBusy === major ? 'Подождите…' : 'Установить рекомендуемую'
									}}
								</button>
								<button
									class="settings-button"
									:disabled="busy || !!javaBusy"
									@click="detectJava(major)"
								>
									<img src="/figma/2c95b.svg" alt="" />Обнаружить
								</button>
								<button
									class="settings-button"
									:disabled="busy || !!javaBusy"
									@click="chooseJava(major)"
								>
									<img src="/figma/d4b65.svg" alt="" />Указать
								</button>
							</p>
						</div>
					</section>
					<SettingRow
						stacked
						title="Java для остальных версий"
						detail="Используется, если для нужной версии Java путь выше не задан."
					>
						<input
							v-model="settings.java_path"
							class="settings-input"
							aria-label="Путь к Java по умолчанию"
							autocomplete="off"
							spellcheck="false"
							placeholder="Автоматически"
						/>
					</SettingRow>
				</div>
				<div v-else-if="section === 'resources'" class="settings-panel" data-figma-node="3:199">
					<SettingRow
						stacked
						title="Каталог приложения"
						detail="Здесь хранятся настройки и журналы. Путь доступен только для просмотра."
					>
						<input
							class="settings-input"
							:value="dataDir"
							readonly
							aria-label="Каталог приложения"
						/>
					</SettingRow>
					<SettingRow
						stacked
						title="Каталог сборок"
						detail="Миры, моды и файлы Minecraft. Путь доступен только для просмотра."
					>
						<input
							class="settings-input"
							:value="`${settings.game_directory}/instances`"
							readonly
							aria-label="Каталог сборок"
						/>
					</SettingRow>
					<SettingRow
						stacked
						title="Одновременные загрузки"
						detail="Количество одновременно скачиваемых файлов. Уменьшите, если скачивание работает нестабильно. Требуется перезапуск."
					>
						<label class="settings-range">
							<span>1</span
							><input
								v-model.number="settings.download_parallelism"
								type="range"
								min="1"
								max="10"
								:disabled="busy"
								aria-label="Количество одновременных загрузок"
							/><span>10</span><output>{{ settings.download_parallelism }}</output>
						</label>
					</SettingRow>
					<SettingRow
						title="Резервные копии базы данных"
						detail="Копии важных данных приложения на случай их утери."
					>
						<button class="settings-button" @click="openBackupFolder">
							<img src="/figma/d4b65.svg" alt="" />Открыть папку
						</button>
					</SettingRow>
					<StoragePanel />
					<p v-if="resourceMessage" class="settings-message" role="alert">{{ resourceMessage }}</p>
				</div>
				<LauncherPanel
					v-else-if="section === 'launcher'"
					v-model="settings"
					:version="version"
					:busy="busy"
					:autostart="autostart"
					:autostart-available="autostartAvailable"
					@toggle-autostart="emit('toggleAutostart')"
					@about="emit('about')"
					@restart="emit('restart')"
				/>
				<UpdatesPanel
					v-else-if="section === 'updates'"
					v-model="settings"
					:updates="updates"
					:saved-channel="savedChannel"
					:version="version"
					:online="online"
					:changed="changed"
				/>
				<PerformancePanel
					v-else-if="section === 'performance'"
					v-model="settings.customization.performance"
					:still="still"
				/>
				<AppearancePanel
					v-else
					v-model="settings"
					:still="still"
					:busy="busy"
					@save-look="emit('saveLook', $event)"
					@remove-look="emit('removeLook', $event)"
				/>
			</Transition>
		</div>
	</section>
</template>

<style scoped>
.settings-window {
	display: grid;
	grid-template-rows: 93px minmax(0, 1fr);
	grid-template-columns: 252px minmax(0, 1fr);
	width: min(837px, 100%);
	height: clamp(360px, 100%, 620px);
	margin: 0 auto;
	border-radius: calc(27px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-text);
	font-family: var(--ui-font), sans-serif;
	overflow: hidden;
}
header {
	display: flex;
	grid-column: 1 / -1;
	align-items: center;
	gap: 18px;
	padding: 0 28px 0 32px;
	border-bottom: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
}
header h1 {
	flex: 1;
	margin: 0;
	font-size: calc(18px * var(--ui-text, 1));
	font-weight: 600;
}
.settings-close {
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
.settings-close:hover {
	background: var(--figma-border);
}
nav {
	margin: 32px 0 37px;
	padding-left: 28px;
	border-right: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	overflow: auto;
	scrollbar-width: none;
}
nav h2 {
	margin: 0 0 10px;
	color: var(--figma-muted);
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 600;
	line-height: 1.2;
}
nav button + h2 {
	margin-top: 22px;
}
nav button {
	display: flex;
	align-items: center;
	gap: 15px;
	width: calc(100% - 14px);
	min-height: 30px;
	line-height: 1.2;
	padding: 0;
	border: 0;
	background: transparent;
	color: var(--figma-muted);
	font: inherit;
	font-size: calc(14px * var(--ui-text, 1));
	text-align: left;
	cursor: pointer;
	transition:
		color var(--motion-base),
		transform var(--motion-base) var(--ease-out-expo);
}
nav button:hover {
	color: var(--figma-text);
	transform: translateX(2px);
}
nav button.selected {
	color: var(--figma-accent);
}
nav i {
	flex: none;
	width: 15px;
	height: 15px;
	background: currentColor;
	mask: center / contain no-repeat;
}
.settings-body {
	margin: 30px 0 0;
	padding: 0 34px 32px 32px;
	overflow: auto;
	scrollbar-gutter: stable;
}
.settings-java h2 {
	margin-bottom: 12px;
}
.settings-java > div {
	padding: 16px 18px;
	border-radius: calc(18px * var(--ui-round, 1));
	background: var(--tone-sunken);
}
.settings-java label {
	display: flex;
	align-items: center;
	gap: 12px;
}
.settings-java label img {
	width: 20px;
	height: 20px;
}
.settings-java p {
	display: flex;
	flex-wrap: wrap;
	gap: 8px;
	margin: 12px 0 0;
}
.settings-panel-enter-active,
.settings-panel-leave-active {
	transition:
		opacity var(--motion-fast),
		transform var(--motion-base) var(--ease-out-expo);
}
.settings-panel-enter-from {
	opacity: 0;
	transform: translateY(6px);
}
.settings-panel-leave-to {
	opacity: 0;
}
@media (max-width: 900px) {
	.settings-window {
		grid-template-columns: 212px minmax(0, 1fr);
	}
	nav {
		padding-left: 20px;
	}
	.settings-body {
		padding: 0 20px 24px;
	}
}
@media (max-width: 760px) {
	.settings-window {
		grid-template: 64px auto minmax(0, 1fr) / minmax(0, 1fr);
	}
	nav {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 18px;
		margin: 0 24px;
		padding: 12px 0;
		border-right: 0;
		border-bottom: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
		overflow: visible;
	}
	nav h2 {
		display: none;
	}
	nav button {
		gap: 8px;
		width: auto;
	}
	.settings-body {
		padding-inline: 24px;
	}
}
</style>
