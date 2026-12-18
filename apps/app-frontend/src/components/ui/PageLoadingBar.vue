<!--
	Adapted from Modrinth App: packages/ui/src/components/base/PageLoadingBar.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: CSS transitions instead of an interval, own colours.
-->
<script setup lang="ts">
import { onUnmounted, ref, watch } from 'vue'
import { pageLoading } from '../../loading-bar'

const SHOW_DELAY = 120
const phase = ref<'idle' | 'start' | 'creep' | 'done'>('idle')
let timers: ReturnType<typeof setTimeout>[] = []
function later(action: () => void, delay: number) {
	timers.push(setTimeout(action, delay))
}
function clear() {
	timers.forEach(clearTimeout)
	timers = []
}
watch(
	() => pageLoading.value > 0,
	(loading) => {
		clear()
		if (loading) {
			// Fast pages never flash the bar.
			later(() => {
				phase.value = 'start'
				later(() => (phase.value = 'creep'), 900)
			}, SHOW_DELAY)
		} else if (phase.value !== 'idle') {
			phase.value = 'done'
			later(() => (phase.value = 'idle'), 750)
		}
	},
	{ immediate: true },
)
onUnmounted(clear)
</script>
<template>
	<div class="page-loading-bar" :class="phase" aria-hidden="true"><span /></div>
</template>
