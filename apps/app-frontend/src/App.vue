<script setup lang="ts">
import {
	computed,
	defineAsyncComponent,
	nextTick,
	onMounted,
	onUnmounted,
	provide,
	reactive,
	ref,
	shallowRef,
	watch,
} from 'vue'
import { operationTitle, operationMessage } from './operation-labels'
import { invoke } from './ipc-diagnostics.ts'
import { getVersion } from '@tauri-apps/api/app'
import { isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { enable, disable, isEnabled } from '@tauri-apps/plugin-autostart'
import AppIcon from './components/AppIcon.vue'
import AsciiBanner from './components/AsciiBanner.vue'
import AppHeader from './components/shell/AppHeader.vue'
import AppSidebar from './components/shell/AppSidebar.vue'
import InstanceDialogs from './components/InstanceDialogs.vue'
import ContextMenu from './components/ui/ContextMenu.vue'
import PageLoadingBar from './components/ui/PageLoadingBar.vue'
import ToastStack from './components/ui/ToastStack.vue'
import TooltipHost from './components/ui/TooltipHost.vue'
import JavaRuntimeDialog from './components/JavaRuntimeDialog.vue'
import FigmaGlobalSettings from './components/FigmaGlobalSettings.vue'
import ElyLoginDialog from './components/ElyLoginDialog.vue'
import LibraryPage from './components/LibraryPage.vue'
const AccountsPage = defineAsyncComponent(() => import('./components/AccountsPage.vue'))
const SnowLayer = defineAsyncComponent(() => import('./components/SnowLayer.vue'))
const SkinsPage = defineAsyncComponent(() => import('./components/SkinsPage.vue'))
import ContentPage from './components/ContentPage.vue'
import GalleryPage from './components/GalleryPage.vue'
import AccountStatistics from './components/AccountStatistics.vue'
import NewsFeed from './components/NewsFeed.vue'
import { applyCustomization, normalizeCustomization } from './customization'
import OperationPanel from './components/OperationPanel.vue'
import { isTerminalPhase, operationPercent, useGameOperations } from './game-operations'
import { parseLauncherRoute, canonicalLauncherHash, type Page } from './routes'
import { useSystemReducedMotion } from './skins/motion'
import { usePressMotion } from './press-motion'
import { type Account, type Settings, type Skin, type Snapshot } from './models'
import { gameApi, type Instance } from './game-api'
import { createInstanceActions, instanceActionsKey } from './instance-actions'
import { instanceMenu, type InstanceMenuAction } from './instance-menu'
import { instanceMenuKey, type MenuExtras } from './instance-menu-host'
import { library } from './library-store'
import { notify } from './notifications'
import { configureEditionInstaller } from './edition-installer'
import { useLauncherUpdates } from './launcher-updates'
import { messages } from './i18n'
import { parseJavaFailure } from './java-runtime'

const english = computed(() => draft.value?.customization.language === 'en')
const navigation = computed<{ id: Page; label: string }[]>(() =>
	english.value
		? [
				{ id: 'library', label: 'Library' },
				{ id: 'content', label: 'Catalog' },
				{ id: 'accounts', label: 'Accounts' },
				{ id: 'gallery', label: 'Gallery' },
				{ id: 'settings', label: 'Settings' },
			]
		: [
				{ id: 'library', label: 'Библиотека' },
				{ id: 'content', label: 'Каталог' },
				{ id: 'accounts', label: messages.navigation.accounts },
				{ id: 'gallery', label: 'Галерея' },
				{ id: 'settings', label: messages.navigation.settings },
			],
)
const page = ref<Page>('library')
async function openDebugConsole() {
	try {
		await invoke('open_debug_console')
	} catch (reason) {
		error.value = errorMessage(reason)
	}
}
const operations = useGameOperations()
const instanceActions = createInstanceActions({
	library,
	operations,
	settings: () => snapshot.value?.settings,
	accountName: () => activeAccount.value?.nickname || null,
	notify: (text) => notify({ text }),
})
provide(instanceActionsKey, instanceActions)
const contextMenu = ref<InstanceType<typeof ContextMenu> | null>(null)
let menuInstanceId = ''
let menuExtras: MenuExtras | undefined
provide(instanceMenuKey, {
	open(event: MouseEvent, instance: Instance, anchor?: HTMLElement, extras?: MenuExtras) {
		menuInstanceId = instance.id
		menuExtras = extras
		void contextMenu.value?.show(
			event,
			instanceMenu(
				instance,
				{
					busy: instanceActions.busy.value || instanceActions.isBusy(instance.id),
					hasAccount: !!activeAccount.value,
					opened: page.value === 'library' && routeDetail.value === instance.id,
				},
				extras?.items,
			),
			instance.name,
			anchor,
		)
	},
})
function performMenuAction(action: string) {
	if (menuExtras?.items.some((item) => item.type !== 'divider' && item.id === action))
		return menuExtras.perform(action)
	const instance = library.instances.value.find((item) => item.id === menuInstanceId)
	if (instance) instanceActions.perform(action as InstanceMenuAction, instance)
}
// The library page shows action errors in place; elsewhere they would be invisible.
watch(instanceActions.error, (value) => {
	if (value && page.value !== 'library') notify({ type: 'error', text: value })
})
watch(
	() =>
		operations.jobs.value
			.filter((job) => isTerminalPhase(job.phase))
			.map((job) => job.id)
			.join(','),
	() => void library.refresh(true),
)
const launcherUpdates = useLauncherUpdates()
const routeDetail = ref<string | null>(null)
const packLogSearch = ref('')
type PackLogLevel = 'errors' | 'warnings' | 'information'
const packLogFilter = ref<'all' | PackLogLevel>('all')
const packLogLines = shallowRef<string[]>([])
const packLogError = ref('')
const packLogOpen = ref(false)
let packLogRequest = 0
let packLogText = ''
let packLogTimer: ReturnType<typeof setInterval> | undefined
async function refreshPackLog() {
	const instanceId = page.value === 'library' ? routeDetail.value : null
	if (!instanceId) return
	const request = ++packLogRequest
	try {
		const text = await gameApi.gameLogTail(instanceId)
		if (request !== packLogRequest || routeDetail.value !== instanceId) return
		// The log is read every few seconds; an unchanged one must not redraw its 200 lines.
		if (text !== packLogText) {
			packLogText = text
			packLogLines.value = text.split(/\r?\n/).filter(Boolean).slice(-200)
		}
		packLogError.value = ''
	} catch (reason) {
		if (request !== packLogRequest || routeDetail.value !== instanceId) return
		packLogError.value = String(reason)
	}
}
watch([page, routeDetail], () => {
	packLogRequest++
	packLogText = ''
	packLogLines.value = []
	packLogError.value = ''
	packLogOpen.value = false
	if (page.value === 'library' && routeDetail.value) void refreshPackLog()
})
const visiblePackLogLines = computed(() => {
	const operationLines = operations.active.value
		.filter((job) => job.instance_id === routeDetail.value)
		.map((job) => ({
			text: operationMessage(job),
			level: (job.error ? 'errors' : 'information') as PackLogLevel,
		}))
	const gameLines = packLogLines.value.map((line) => ({
		text: line,
		level: (/\b(?:ERROR|FATAL)\b/i.test(line)
			? 'errors'
			: /\bWARN(?:ING)?\b/i.test(line)
				? 'warnings'
				: 'information') as PackLogLevel,
	}))
	const query = packLogSearch.value.toLocaleLowerCase()
	return [...operationLines, ...gameLines].filter(
		(line) =>
			(packLogFilter.value === 'all' || line.level === packLogFilter.value) &&
			line.text.toLocaleLowerCase().includes(query),
	)
})
const snapshot = ref<Snapshot | null>(null)
const draft = ref<Settings | null>(null)
const memoryBudget = ref<{ physical_mb: number | null; maximum_mb: number }>({
	physical_mb: null,
	maximum_mb: 4096,
})
let customizationTimer: ReturnType<typeof setTimeout> | undefined
watch(
	() => draft.value?.customization,
	(input) => {
		if (!input) return
		const value = normalizeCustomization(input)
		applyCustomization(value)
		if (isTauri())
			void getCurrentWebview()
				.setZoom(value.scale)
				.catch(() => {})
		if (
			!snapshot.value ||
			JSON.stringify(value) ===
				JSON.stringify(normalizeCustomization(snapshot.value.settings.customization))
		)
			return
		clearTimeout(customizationTimer)
		customizationTimer = setTimeout(() => {
			void invoke<Snapshot>('save_customization', { customization: value })
				.then((result) => {
					if (snapshot.value) snapshot.value.settings.customization = result.settings.customization
				})
				.catch((reason) => {
					error.value = String(reason)
				})
		}, 450)
	},
	{ deep: true },
)
const loading = ref(true)
const busy = ref(false)
const authenticating = ref(false)
const authProvider = ref<'microsoft' | 'ely_by'>('microsoft')
configureEditionInstaller(async ({ editionId }) => {
	await operations.track(
		await gameApi.installEdition(editionId, snapshot.value?.settings.release_channel || 'stable'),
	)
	notify({ text: 'Установка сборки сообщества началась' })
	return true
})
const error = ref('')
watch(error, (value) => {
	if (value) void invoke('diagnostic_event', { code: 'frontend_error' }).catch(() => {})
})
watch(page, (value) => {
	void invoke('diagnostic_event', { code: 'view_changed', detail: value }).catch(() => {})
})
const online = ref(navigator.onLine)
const elyLoginDialog = ref<InstanceType<typeof ElyLoginDialog> | null>(null)
const authStage = ref<'browser' | 'minecraft'>('browser')
const eventCleanup: UnlistenFn[] = []
let mounted = true
const autostart = ref(false)
const autostartAvailable = ref(false)
const version = ref('…')
const license = ref('')
const fontLicenses = ref('')
const skins = reactive<Record<string, Skin | undefined>>({})
const skinLoading = reactive<Record<string, boolean>>({})
const generations = new Map<string, number>()
const offlineDialog = ref<HTMLDialogElement | null>(null)
const accountDialog = ref<HTMLDialogElement | null>(null)
const aboutDialog = ref<HTMLDialogElement | null>(null)
const nicknameInput = ref<HTMLInputElement | null>(null)
const nickname = ref('')
const nicknameError = ref('')
const selectedUuid = ref('')
const accountSection = computed(() =>
	page.value === 'accounts' &&
	(routeDetail.value === 'statistics' ||
		(routeDetail.value === 'skins' && selectedAccount.value?.kind === 'microsoft'))
		? routeDetail.value
		: null,
)
const skinAccessLoading = ref(false)
const systemReducedMotion = useSystemReducedMotion()
// Customization applies before it is saved, so the draft is the current state.
const look = computed(() => draft.value?.customization)
const lightTheme = computed(
	() =>
		look.value?.theme === 'light' ||
		(look.value?.theme === 'system' && matchMedia('(prefers-color-scheme: light)').matches),
)
const lowPerformance = computed(() => look.value?.performance === 'low')
const stillPreviews = computed(
	() =>
		lowPerformance.value ||
		systemReducedMotion.value ||
		!!snapshot.value?.settings.reduced_motion ||
		snapshot.value?.settings.animations === false,
)
const still = computed(() => stillPreviews.value || !!look.value?.reducedMotion)
usePressMotion(() => look.value?.performance === 'high' && look.value.buttonMotion && !still.value)
const editNickname = ref('')
const deleting = ref(false)
const activeAccount = computed(() => snapshot.value?.accounts.find((account) => account.active))
const selectedAccount = computed(() =>
	snapshot.value?.accounts.find(
		(account) => account.uuid === (selectedUuid.value || activeAccount.value?.uuid),
	),
)
function completeSettings(settings: Settings | undefined): Settings | undefined {
	return (
		settings && {
			...settings,
			release_channel: settings.release_channel || 'stable',
			customization: normalizeCustomization(settings.customization),
		}
	)
}
function serializeSettings(value: Settings | null | undefined) {
	return JSON.stringify(value, (_key, item) =>
		item && typeof item === 'object' && !Array.isArray(item)
			? Object.fromEntries(
					Object.entries(item).sort(([left], [right]) => left.localeCompare(right)),
				)
			: item,
	)
}
// Older databases lack newer fields: compare with the same defaults that the draft received.
const savedSettings = computed(() => completeSettings(snapshot.value?.settings))
const settingsChanged = computed(
	() => serializeSettings(draft.value) !== serializeSettings(savedSettings.value),
)
const usernameValid = (value: string) => /^[A-Za-z0-9_]{3,16}$/.test(value)
const accountType = (account: Account) =>
	account.kind === 'microsoft'
		? 'Microsoft'
		: account.kind === 'ely_by'
			? 'Ely.by'
			: skins[account.uuid]?.provider === 'ely_by'
				? 'Офлайн · скин Ely.by'
				: 'Офлайн'
const errorMessage = (reason: unknown) =>
	typeof reason === 'string'
		? parseJavaFailure(reason)?.message || reason
		: reason instanceof Error
			? reason.message
			: 'Не удалось выполнить действие. Попробуйте ещё раз.'

function showElyLogin() {
	authProvider.value = 'ely_by'
	void elyLoginDialog.value?.open()
}
function updateRoute() {
	const route = parseLauncherRoute(location.hash)
	const canonical = canonicalLauncherHash(location.hash)
	if (location.hash !== canonical) window.history.replaceState(null, '', canonical)
	page.value = route.page
	routeDetail.value = route.detail
}
function focusMain() {
	document.getElementById('main-content')?.focus()
}
function setPage(value: Page) {
	location.hash = `/${value}`
	page.value = value
	routeDetail.value = null
	error.value = ''
}
function connectivity() {
	online.value = navigator.onLine
	void invoke('diagnostic_event', {
		code: online.value ? 'network_online' : 'network_offline',
	}).catch(() => {})
	if (online.value)
		for (const account of snapshot.value?.accounts || [])
			if (skins[account.uuid]?.status === 'network_error') void loadSkin(account, true)
}
async function loadSkin(account: Account, force = false) {
	if (!force && (skins[account.uuid] || skinLoading[account.uuid])) return
	const generation = (generations.get(account.uuid) || 0) + 1
	generations.set(account.uuid, generation)
	skinLoading[account.uuid] = true
	try {
		const result = await invoke<Skin>('skin', { uuid: account.uuid, force })
		if (
			generations.get(account.uuid) === generation &&
			snapshot.value?.accounts.some((item) => item.uuid === account.uuid)
		)
			skins[account.uuid] = result
	} catch {
		if (generations.get(account.uuid) === generation)
			skins[account.uuid] = {
				provider: 'fallback',
				head: null,
				texture: null,
				status: 'network_error',
			}
	} finally {
		if (generations.get(account.uuid) === generation) skinLoading[account.uuid] = false
	}
}
function applySnapshot(result: Snapshot) {
	const pendingSettings = draft.value && settingsChanged.value ? draft.value : null
	snapshot.value = result
	if (!pendingSettings || serializeSettings(pendingSettings) === serializeSettings(result.settings))
		draft.value = completeSettings(result.settings) || null
	for (const uuid of Object.keys(skins))
		if (!result.accounts.some((account) => account.uuid === uuid)) {
			delete skins[uuid]
			generations.set(uuid, (generations.get(uuid) || 0) + 1)
		}
	for (const account of result.accounts) void loadSkin(account)
}
async function initialize() {
	const started = performance.now()
	loading.value = true
	error.value = ''
	try {
		const result = await invoke<Snapshot>('snapshot')
		applySnapshot(result)
		memoryBudget.value = await invoke<{
			physical_mb: number | null
			maximum_mb: number
		}>('system_memory_budget').catch(() => memoryBudget.value)
		void invoke('diagnostic_event', {
			code: 'frontend_ready',
			durationMs: Math.round(performance.now() - started),
		}).catch(() => {})
		if (result.settings.auto_updates)
			void launcherUpdates.check(result.settings.release_channel || 'stable')
	} catch (reason) {
		error.value = errorMessage(reason)
	} finally {
		loading.value = false
	}
}
async function mutate(command: string, args?: Record<string, unknown>, success?: string) {
	busy.value = true
	error.value = ''
	try {
		applySnapshot(await invoke<Snapshot>(command, args))
		if (success) notify({ text: success })
		return true
	} catch (reason) {
		error.value = errorMessage(reason)
		return false
	} finally {
		busy.value = false
	}
}
async function showOffline() {
	error.value = ''
	nickname.value = ''
	nicknameError.value = ''
	offlineDialog.value?.showModal()
	await nextTick()
	nicknameInput.value?.focus()
}
async function addOffline() {
	if (!usernameValid(nickname.value)) {
		nicknameError.value = 'От 3 до 16 символов: латинские буквы, цифры и _.'
		nicknameInput.value?.focus()
		return
	}
	if (await mutate('add_offline', { nickname: nickname.value }, 'Офлайн аккаунт добавлен'))
		offlineDialog.value?.close()
}
function openAccountSkins(account: Account) {
	selectedUuid.value = account.uuid
	void showAccountSkins()
}
function openAccountStatistics(account: Account) {
	selectedUuid.value = account.uuid
	location.hash = '/accounts/statistics'
}
async function showAccountSkins() {
	if (!selectedAccount.value || skinAccessLoading.value) return
	const account = selectedAccount.value.uuid
	skinAccessLoading.value = true
	try {
		await invoke('skin_access', { account })
		if (selectedAccount.value?.uuid !== account) return
		accountDialog.value?.close()
		location.hash = '/accounts/skins'
	} catch (reason) {
		error.value = String(reason)
	} finally {
		skinAccessLoading.value = false
	}
}
function showAccountStatistics() {
	accountDialog.value?.close()
	location.hash = '/accounts/statistics'
}
function showAccount(account: Account) {
	selectedUuid.value = account.uuid
	editNickname.value = account.nickname
	deleting.value = false
	error.value = ''
	accountDialog.value?.showModal()
}
async function renameAccount() {
	if (!selectedAccount.value || !usernameValid(editNickname.value)) {
		error.value = 'Никнейм: от 3 до 16 латинских букв, цифр и _.'
		return
	}
	const result = await mutate(
		'rename_offline',
		{ uuid: selectedUuid.value, nickname: editNickname.value },
		'Никнейм обновлён',
	)
	if (result) accountDialog.value?.close()
}
async function deleteAccount() {
	if (await mutate('remove_account', { uuid: selectedUuid.value }, 'Аккаунт удалён'))
		accountDialog.value?.close()
}
async function refreshAccount() {
	const uuid = selectedUuid.value
	if (await mutate('refresh_account', { uuid }, 'Данные профиля обновлены')) {
		const account = snapshot.value?.accounts.find((item) => item.uuid === uuid)
		if (account) void loadSkin(account, true)
	}
}
async function microsoftLogin() {
	authenticating.value = true
	authProvider.value = 'microsoft'
	authStage.value = 'browser'
	error.value = ''
	try {
		const result = await invoke<Snapshot | null>('microsoft_login')
		if (result) {
			applySnapshot(result)
			notify({ text: 'Microsoft аккаунт добавлен' })
		}
	} catch (reason) {
		error.value = errorMessage(reason)
	} finally {
		authenticating.value = false
	}
}
async function cancelLogin() {
	try {
		await invoke('cancel_login')
	} catch (reason) {
		error.value = errorMessage(reason)
	}
}
async function toggleAutostart() {
	try {
		if (autostart.value) await disable()
		else await enable()
		autostart.value = await isEnabled()
	} catch (reason) {
		error.value = errorMessage(reason)
	}
}
async function saveSettings() {
	if (!draft.value) return
	const previous = snapshot.value?.settings
	if (await mutate('save_settings', { settings: { ...draft.value } }, 'Настройки сохранены')) {
		const settings = snapshot.value?.settings
		if (
			settings?.auto_updates &&
			(!previous?.auto_updates || previous.release_channel !== settings.release_channel)
		)
			void launcherUpdates.check(settings.release_channel)
	}
}
async function restart() {
	try {
		await invoke('restart_launcher')
	} catch (reason) {
		error.value = errorMessage(reason)
	}
}

function recordButtonClick(event: MouseEvent) {
	if (!(event.target instanceof Element)) return
	const button = event.target.closest('button')
	if (!button) return
	const actions: Record<string, string> = {
		играть: 'play',
		play: 'play',
		стоп: 'stop',
		остановить: 'stop',
		stop: 'stop',
		'открыть debug console': 'open_debug_console',
		'новая сборка': 'new_instance',
		'new instance': 'new_instance',
	}
	const label = (
		button.getAttribute('aria-label') ||
		button.textContent?.trim() ||
		''
	).toLocaleLowerCase()
	const action = actions[label]
	void invoke('diagnostic_event', {
		code: 'button_clicked',
		detail: action ? `${page.value}_${action}` : page.value,
	}).catch(() => {})
}
onMounted(() => {
	void invoke('diagnostic_event', { code: 'frontend_started' }).catch(() => {})
	document.addEventListener('click', recordButtonClick, true)
	window.history.replaceState(null, '', '#/library')
	updateRoute()
	packLogTimer = setInterval(() => {
		if (page.value === 'library' && routeDetail.value) void refreshPackLog()
	}, 3000)
	window.addEventListener('hashchange', updateRoute)
	window.addEventListener('online', connectivity)
	window.addEventListener('offline', connectivity)
	void listen<string>('urod-route', (event) => {
		location.hash = canonicalLauncherHash(event.payload)
		updateRoute()
	})
		.then((cleanup) => {
			if (mounted) eventCleanup.push(cleanup)
			else cleanup()
		})
		.catch(() => {})
	void listen<string>('auth-progress', (event) => {
		if (event.payload === 'browser' || event.payload === 'minecraft')
			authStage.value = event.payload
	})
		.then((cleanup) => {
			if (mounted) eventCleanup.push(cleanup)
			else cleanup()
		})
		.catch(() => {})
	void initialize()
	void library.start()
	void fetch('/LICENSE.txt')
		.then((response) => response.text())
		.then((text) => {
			license.value = text
		})
		.catch(() => {
			license.value =
				'Не удалось загрузить текст. Лицензия находится в файле LICENSE исходного репозитория.'
		})
	void Promise.all(
		['/fonts/Poppins-OFL.txt', '/fonts/Manrope-OFL.txt', '/fonts/Unbounded-OFL.txt'].map((path) =>
			fetch(path).then((response) => response.text()),
		),
	)
		.then((texts) => {
			fontLicenses.value = texts.join('\n\n')
		})
		.catch(() => {})
	void getVersion()
		.then((value) => {
			version.value = value
		})
		.catch(() => {})
	void isEnabled()
		.then((value) => {
			autostart.value = value
			autostartAvailable.value = true
		})
		.catch(() => {})
})
onUnmounted(() => {
	document.removeEventListener('click', recordButtonClick, true)
	clearTimeout(customizationTimer)
	clearInterval(packLogTimer)
	library.stop()
	mounted = false
	for (const cleanup of eventCleanup) cleanup()
	window.removeEventListener('hashchange', updateRoute)
	window.removeEventListener('online', connectivity)
	window.removeEventListener('offline', connectivity)
})
</script>

<template>
	<div
		class="launcher"
		:class="{
			oled: snapshot?.settings.theme === 'oled',
			'no-motion':
				lowPerformance ||
				snapshot?.settings.reduced_motion ||
				snapshot?.settings.animations === false,
			'no-blur': lowPerformance || snapshot?.settings.blur === false,
			'rich-motion': look?.performance === 'high' && !still,
			'is-settings': page === 'settings',
			'is-pack-detail': page === 'library' && !!routeDetail,
		}"
	>
		<a href="#main-content" class="skip-link" @click.prevent="focusMain">Перейти к содержимому</a>
		<AppHeader
			:accounts="snapshot?.accounts || []"
			:active-account="activeAccount"
			:skins="skins"
			:location="`${page}/${routeDetail || ''}`"
			@home="setPage('library')"
			@accounts="setPage('accounts')"
			@activate="
				(account) => mutate('set_active', { uuid: account.uuid }, 'Активный аккаунт изменён')
			"
			@about="aboutDialog?.showModal()"
		/>
		<AppSidebar
			:page="page"
			:detail="routeDetail"
			:navigation="navigation"
			:create-label="english ? 'New instance' : 'Новая сборка'"
			@navigate="setPage"
			@console="openDebugConsole"
		/>
		<JavaRuntimeDialog
			:operations="operations"
			:channel="snapshot?.settings.release_channel || 'stable'"
		/>
		<main id="main-content" tabindex="-1" class="main-area">
			<PageLoadingBar />
			<div v-if="!online" class="banner network" role="status">
				Нет подключения к интернету. Офлайн аккаунты и настройки доступны; скины загрузятся после
				подключения.
			</div>
			<div
				v-if="launcherUpdates.phase.value === 'available' && page !== 'settings'"
				class="banner launcher-update-banner"
				role="status"
			>
				<span>Доступно обновление UrodLauncher {{ launcherUpdates.candidate.value?.version }}</span>
				<div class="launcher-update-banner-actions">
					<button class="button secondary" @click="setPage('settings')">Подробнее</button>
					<button class="icon-button" aria-label="Напомнить позже" @click="launcherUpdates.later()">
						<AppIcon name="close" :size="16" />
					</button>
				</div>
			</div>
			<div
				v-if="error && !offlineDialog?.open && !accountDialog?.open"
				class="banner error"
				role="alert"
			>
				<span>{{ error }}</span
				><button class="icon-button" aria-label="Закрыть сообщение" @click="error = ''">
					<AppIcon name="close" :size="16" />
				</button>
			</div>
			<div
				v-if="operations.error.value && page !== 'library' && page !== 'content'"
				class="banner error"
				role="alert"
			>
				<span>{{ operations.error.value }}</span
				><button
					class="icon-button"
					aria-label="Закрыть ошибку установки"
					@click="operations.clearError()"
				>
					<AppIcon name="close" :size="16" />
				</button>
			</div>
			<div v-if="loading" class="loading-screen" role="status">
				<img src="/figma/2927a.svg" width="72" height="72" alt="" /><span class="spinner" />
				<h1>Готовим UrodLauncher…</h1>
				<p>Загружаем аккаунты и настройки</p>
			</div>
			<div v-else-if="!snapshot" class="empty-state">
				<AppIcon name="info" :size="44" />
				<h1>Не удалось открыть лаунчер</h1>
				<p>Проверьте сообщение об ошибке и попробуйте снова.</p>
				<button class="button primary" @click="initialize">
					<AppIcon name="refresh" />Повторить
				</button>
			</div>
			<template v-else>
				<OperationPanel
					v-for="job in page === 'library' || page === 'content' ? [] : operations.active.value"
					:key="job.id"
					class="global-operation"
					:title="operationTitle(job.operation)"
					:message="operationMessage(job)"
					:progress="operationPercent(job)"
					:bytes-per-second="job.phase === 'downloading' ? job.bytes_per_second : undefined"
					:cancellable="job.cancellable"
					:cancelling="operations.cancelling.value === job.id"
					@cancel="operations.cancel(job.id)"
				/>
				<LibraryPage
					v-if="page === 'library'"
					:detail="routeDetail"
					:settings="snapshot.settings"
					:account-name="activeAccount?.nickname || null"
					:operations="operations"
					@open-log="packLogOpen = true"
				/>
				<ContentPage
					v-else-if="page === 'content'"
					:detail="routeDetail"
					:operations="operations"
					:release-channel="snapshot.settings.release_channel || 'stable'"
				/>
				<GalleryPage v-else-if="page === 'gallery'" />
				<SkinsPage
					v-else-if="accountSection === 'skins' && selectedAccount"
					:key="selectedAccount.uuid"
					:account="selectedAccount"
					:reduced-motion="stillPreviews"
					@applied="(account) => loadSkin(account, true)"
				/>
				<AccountStatistics
					v-else-if="accountSection === 'statistics' && selectedAccount"
					:key="selectedAccount.uuid"
					:account="selectedAccount.uuid"
					:nickname="selectedAccount.nickname"
				/>
				<AccountsPage
					v-else-if="page === 'accounts'"
					:accounts="snapshot.accounts"
					:skins="skins"
					:skin-loading="skinLoading"
					:account-type="accountType"
					:busy="busy"
					:online="online"
					:authenticating="authenticating"
					:auth-stage="authenticating && authProvider === 'microsoft' ? authStage : null"
					@open="showAccount"
					@activate="
						(account) => mutate('set_active', { uuid: account.uuid }, 'Активный аккаунт изменён')
					"
					@skins="openAccountSkins"
					@statistics="openAccountStatistics"
					@offline="showOffline"
					@microsoft="microsoftLogin"
					@ely="showElyLogin"
					@cancel="cancelLogin"
				/>
				<section v-else-if="draft" class="settings-view">
					<FigmaGlobalSettings
						v-model="draft"
						:memory-budget="memoryBudget"
						:data-dir="snapshot.data_dir"
						:busy="busy"
						:changed="settingsChanged"
						:saved-channel="snapshot.settings.release_channel"
						:version="version"
						:online="online"
						:updates="launcherUpdates"
						:autostart="autostart"
						:autostart-available="autostartAvailable"
						:still="still"
						@close="setPage('library')"
						@save="saveSettings"
						@toggle-autostart="toggleAutostart"
						@about="aboutDialog?.showModal()"
						@restart="restart"
					/>
				</section>
			</template>
		</main>
		<aside
			v-if="page !== 'settings'"
			class="figma-news"
			:class="{
				'figma-pack-log': page === 'library' && !!routeDetail,
				'compact-open': packLogOpen,
			}"
			:aria-label="page === 'library' && routeDetail ? 'Журнал сборки' : 'Новости сообщества'"
		>
			<template v-if="page === 'library' && routeDetail">
				<div class="figma-pack-log-controls">
					<input
						v-model="packLogSearch"
						type="search"
						aria-label="Поиск по журналу"
						placeholder="Поиск"
					/><span title="Журнал игры и операций сборки">Игра</span>
					<button class="pack-log-close" aria-label="Закрыть журнал" @click="packLogOpen = false">
						Закрыть
					</button>
				</div>
				<div class="figma-pack-log-filters">
					<button :class="{ selected: packLogFilter === 'all' }" @click="packLogFilter = 'all'">
						Всё</button
					><button
						:class="{ selected: packLogFilter === 'errors' }"
						@click="packLogFilter = 'errors'"
					>
						Ошибки</button
					><button
						:class="{ selected: packLogFilter === 'warnings' }"
						@click="packLogFilter = 'warnings'"
					>
						Предупреждения</button
					><button
						:class="{ selected: packLogFilter === 'information' }"
						@click="packLogFilter = 'information'"
					>
						Информация
					</button>
				</div>
				<div class="figma-pack-log-lines" role="log" aria-label="Журнал сборки">
					<AsciiBanner :version="version" mode="Minecraft" />
					<p v-if="packLogError" role="alert">{{ packLogError }}</p>
					<p v-for="(line, index) in visiblePackLogLines" :key="index">&gt; {{ line.text }}</p>
					<p v-if="!packLogError && !visiblePackLogLines.length">&gt;_консоль</p>
				</div>
			</template>
			<template v-else>
				<NewsFeed />
			</template>
		</aside>
		<dialog
			ref="offlineDialog"
			class="modal offline-modal"
			aria-labelledby="offline-title"
			@close="nicknameError = ''"
		>
			<button
				class="modal-close icon-button"
				aria-label="Закрыть окно"
				:disabled="busy"
				@click="offlineDialog?.close()"
			>
				<AppIcon name="close" />
			</button>
			<h2 id="offline-title">Офлайн аккаунт</h2>
			<p class="modal-intro">Локальный профиль Minecraft без входа и пароля.</p>
			<form @submit.prevent="addOffline">
				<label for="nickname">Никнейм</label
				><input
					id="nickname"
					ref="nicknameInput"
					v-model="nickname"
					name="nickname"
					autocomplete="off"
					spellcheck="false"
					maxlength="16"
					placeholder="Например, UrodPlayer"
					:aria-invalid="!!nicknameError"
					aria-describedby="nickname-help"
					@input="nicknameError = ''"
				/>
				<p
					id="nickname-help"
					class="field-help"
					:class="{ 'field-error': nicknameError }"
					aria-live="polite"
				>
					{{ nicknameError || '3–16 символов: латинские буквы, цифры и _' }}
				</p>
				<div v-if="error" class="banner error" role="alert">{{ error }}</div>
				<div class="skin-note">
					<AppIcon name="shield" :size="20" />
					<p>Если у этого никнейма есть скин Ely.by, он покажется автоматически.</p>
				</div>
				<button class="button primary full-width" type="submit" :disabled="busy">
					{{ busy ? 'Создаём аккаунт…' : 'Добавить аккаунт' }}<AppIcon name="plus" :size="18" />
				</button>
			</form>
		</dialog>
		<dialog
			ref="accountDialog"
			class="modal account-modal"
			aria-labelledby="account-title"
			@close="deleting = false"
		>
			<template v-if="selectedAccount">
				<button
					class="modal-close icon-button"
					aria-label="Закрыть окно"
					:disabled="busy"
					@click="accountDialog?.close()"
				>
					<AppIcon name="close" />
				</button>
				<div class="profile-hero">
					<img
						v-if="skins[selectedUuid]?.head"
						:src="skins[selectedUuid]?.head || ''"
						width="88"
						height="88"
						alt="Аватар аккаунта"
					/><span v-else class="pixel-avatar large" /><span
						v-if="selectedAccount.active"
						class="active-badge"
						><span />Активный аккаунт</span
					>
				</div>
				<h2 id="account-title">{{ selectedAccount.nickname }}</h2>
				<p class="profile-type">{{ accountType(selectedAccount) }}</p>
				<div class="profile-actions">
					<button class="button secondary" @click="showAccountStatistics">Статистика</button>
					<button
						v-if="selectedAccount.kind === 'microsoft'"
						class="button secondary"
						:disabled="skinAccessLoading"
						@click="showAccountSkins"
					>
						{{ skinAccessLoading ? 'Проверяем лицензию…' : 'Управление скинами' }}
					</button>
					<p v-else>Управление скинами доступно только лицензионному аккаунту Microsoft.</p>
				</div>
				<div class="uuid-field">
					<span>UUID</span><code>{{ selectedAccount.uuid }}</code>
				</div>
				<div
					v-if="selectedAccount.kind === 'microsoft' && skins[selectedUuid]?.texture"
					class="skin-preview"
				>
					<img
						:src="skins[selectedUuid]?.texture || ''"
						width="192"
						height="192"
						alt="Развёртка скина Minecraft"
					/>
					<div>
						<strong>{{
							skins[selectedUuid]?.provider === 'fallback' ? 'Стандартный скин' : 'Твой скин'
						}}</strong>
						<p>
							{{
								skins[selectedUuid]?.provider === 'ely_by'
									? 'Ely.by Skin System'
									: skins[selectedUuid]?.provider === 'fallback'
										? 'Steve · локальный резервный скин'
										: 'Minecraft / Mojang'
							}}
						</p>
					</div>
				</div>
				<p v-else-if="selectedAccount.kind === 'microsoft'" class="skin-fallback">
					{{
						skinLoading[selectedUuid]
							? 'Загружаем скин…'
							: 'Скин не найден или сеть недоступна. Используем резервный аватар.'
					}}
				</p>
				<form
					v-if="selectedAccount.kind === 'offline'"
					class="rename-form"
					@submit.prevent="renameAccount"
				>
					<label for="rename">Никнейм</label>
					<div class="rename-row">
						<input
							id="rename"
							v-model="editNickname"
							name="rename"
							autocomplete="off"
							spellcheck="false"
							maxlength="16"
						/><button
							class="button secondary"
							:disabled="busy || editNickname === selectedAccount.nickname"
						>
							Сохранить
						</button>
					</div>
					<p class="field-help">UUID и локальная статистика сохраняются при смене никнейма.</p>
				</form>
				<div v-if="error" class="banner error" role="alert">{{ error }}</div>
				<div class="profile-actions">
					<button
						v-if="!selectedAccount.active"
						class="button primary full-width"
						:disabled="busy"
						@click="mutate('set_active', { uuid: selectedUuid }, 'Активный аккаунт изменён')"
					>
						<AppIcon name="check" :size="17" />Сделать активным</button
					><button
						v-if="selectedAccount.kind !== 'offline'"
						class="button secondary full-width"
						:disabled="busy || !online"
						@click="refreshAccount"
					>
						<AppIcon name="refresh" :size="17" />Обновить данные профиля
					</button>
					<div v-if="deleting" class="delete-confirm">
						<p>
							Удалить аккаунт из лаунчера?<br /><small>Это не удалит сам Minecraft-аккаунт.</small>
						</p>
						<div>
							<button class="button subtle" :disabled="busy" @click="deleting = false">
								Отмена</button
							><button class="button danger" :disabled="busy" @click="deleteAccount">
								{{ busy ? 'Удаляем…' : 'Удалить' }}
							</button>
						</div>
					</div>
					<button
						v-else
						class="button delete-button full-width"
						:disabled="busy"
						@click="deleting = true"
					>
						<AppIcon name="trash" :size="16" />Удалить аккаунт
					</button>
				</div>
			</template>
		</dialog>
		<dialog ref="aboutDialog" class="modal about-modal" aria-labelledby="about-title">
			<button
				class="modal-close icon-button"
				aria-label="Закрыть окно"
				@click="aboutDialog?.close()"
			>
				<AppIcon name="close" /></button
			><img
				class="about-logo"
				src="/figma/2927a.svg"
				width="72"
				height="72"
				alt="Значок UrodLauncher"
			/>
			<h2 id="about-title">UrodLauncher</h2>
			<p class="profile-type">Версия {{ version }} · Pre-Release</p>
			<p>Minecraft-лаунчер Города Уродов.</p>
			<p>
				Основан на открытом desktop-коде Modrinth App (Theseus). Copyright © Modrinth и участники
				проекта. Изменения © 2026 UrodLauncher. Распространяется по GNU GPL v3.
			</p>
			<details>
				<summary>Текст лицензии GNU GPL v3</summary>
				<pre class="license-frame">{{ license || 'Загружаем лицензию…' }}</pre>
			</details>
			<details>
				<summary>Лицензии шрифтов Poppins, Manrope и Unbounded</summary>
				<pre class="license-frame">{{ fontLicenses || 'Загружаем лицензии…' }}</pre>
			</details>
			<p class="legal-note">
				Не является официальным продуктом Minecraft. Не одобрено и не связано с Mojang или
				Microsoft.
			</p>
		</dialog>
		<ElyLoginDialog ref="elyLoginDialog" @saved="applySnapshot" @busy="authenticating = $event" />
		<InstanceDialogs v-if="snapshot" :settings="snapshot.settings" :memory-budget="memoryBudget" />
		<ContextMenu ref="contextMenu" @select="performMenuAction" />
		<SnowLayer
			v-if="look?.newYear && !still"
			:key="look.performance"
			:light="lightTheme"
			:rich="look.performance === 'high'"
		/>
		<TooltipHost />
		<ToastStack />
	</div>
</template>
