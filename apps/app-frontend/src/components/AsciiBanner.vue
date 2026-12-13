<script setup lang="ts">
import banner from '../../../../shared/ascii-banner.json'

defineProps<{ version: string; mode: string; startedAt?: string; compact?: boolean }>()
const navigatorPlatform = navigator.platform || 'desktop'
</script>

<template>
	<div
		class="ascii-banner"
		:class="{ 'ascii-banner-compact': compact }"
		aria-label="UrodLauncher ASCII"
	>
		<div v-if="compact" class="ascii-banner-compact-lines">
			<div v-for="(row, index) in banner.compact" :key="index">{{ row }}</div>
		</div>
		<div v-else class="ascii-banner-full">
			<div v-for="(row, index) in banner.rows" :key="index" class="ascii-banner-row">
				<span
					v-for="(segment, segmentIndex) in row"
					:key="segmentIndex"
					:style="{ color: segment.fg, backgroundColor: 'bg' in segment ? segment.bg : undefined }"
					>{{ segment.text }}</span
				>
			</div>
		</div>
		<div class="ascii-banner-meta">
			UrodLauncher {{ version }} · {{ navigatorPlatform }} · {{ mode }} ·
			{{ startedAt || new Date().toLocaleString() }}
		</div>
	</div>
</template>
