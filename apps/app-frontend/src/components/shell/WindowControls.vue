<!--
	Adapted from Modrinth App: apps/app-frontend/src/app/shell/title-bar/window-controls.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: drawn from the UrodLauncher mockup, always custom.
-->
<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

const maximized = ref(false)
let unlisten: (() => void) | undefined
let mounted = true
const appWindow = getCurrentWindow()
async function sync() {
	try {
		maximized.value = await appWindow.isMaximized()
	} catch {
		// The state only selects the icon; the button itself keeps working.
	}
}
onMounted(() => {
	void sync()
	void appWindow
		.onResized(() => void sync())
		.then((stop) => {
			if (mounted) unlisten = stop
			else stop()
		})
		.catch(() => {})
})
onUnmounted(() => {
	mounted = false
	unlisten?.()
})
</script>

<template>
	<div class="window-controls">
		<button aria-label="Свернуть окно" @click="appWindow.minimize()">
			<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M1.5 8h13" /></svg>
		</button>
		<button
			:aria-label="maximized ? 'Восстановить размер окна' : 'Развернуть окно'"
			@click="appWindow.toggleMaximize()"
		>
			<svg viewBox="0 0 16 16" aria-hidden="true">
				<path v-if="maximized" d="M4.5 4.5v-3h10v10h-3M1.5 4.5h10v10h-10z" />
				<rect v-else x="1.2" y="1.2" width="13.6" height="13.6" rx=".5" />
			</svg>
		</button>
		<button class="close" aria-label="Закрыть окно" @click="appWindow.close()">
			<svg viewBox="0 0 16 16" aria-hidden="true"><path d="m2.5 2.5 11 11m0-11-11 11" /></svg>
		</button>
	</div>
</template>
