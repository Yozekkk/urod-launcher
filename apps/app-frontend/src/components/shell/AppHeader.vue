<script setup lang="ts">
import { ref, watch } from 'vue'
import AccountSwitcher from './AccountSwitcher.vue'
import WindowControls from './WindowControls.vue'
import type { Account, Skin } from '../../models'

const props = defineProps<{
	accounts: Account[]
	activeAccount: Account | null | undefined
	skins: Record<string, Skin | undefined>
	/** Changes on every navigation, so the buttons know where they are in the history. */
	location: string
}>()
const emit = defineEmits<{ activate: [account: Account]; accounts: []; home: []; about: [] }>()
// WebView2 and current WebKit expose the Navigation API; without it both buttons stay enabled.
type NavigationState = { canGoBack: boolean; canGoForward: boolean }
const state = () => (window as unknown as { navigation?: NavigationState }).navigation
const back = ref(true)
const forward = ref(true)
watch(
	() => props.location,
	() => {
		back.value = state()?.canGoBack ?? true
		forward.value = state()?.canGoForward ?? true
	},
	{ immediate: true, flush: 'post' },
)
const go = (step: 1 | -1) => window.history.go(step)
</script>

<template>
	<header class="app-header" data-tauri-drag-region>
		<AccountSwitcher
			:accounts="accounts"
			:active-account="activeAccount"
			:skins="skins"
			@activate="emit('activate', $event)"
			@manage="emit('accounts')"
		/>
		<div class="header-right" data-tauri-drag-region>
			<nav class="header-history" aria-label="История навигации">
				<button aria-label="Назад" :disabled="!back" @click="go(-1)">
					<svg viewBox="0 0 12 17" aria-hidden="true"><path d="M11 1 2 8.5l9 7.5" /></svg>
				</button>
				<button aria-label="Вперёд" :disabled="!forward" @click="go(1)">
					<svg viewBox="0 0 12 17" aria-hidden="true"><path d="m1 1 9 7.5L1 16" /></svg>
				</button>
			</nav>
			<a href="#/library" class="header-wordmark" @click.prevent="emit('home')">urodlauncher</a>
			<button class="header-logo" aria-label="О приложении" @click="emit('about')">
				<img src="/figma/2927a.svg" width="32" height="32" alt="" draggable="false" />
			</button>
			<WindowControls />
		</div>
	</header>
</template>
