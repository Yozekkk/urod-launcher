<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { placeTooltip } from '../../floating'
import { tooltip } from '../../tooltip'

const bubble = ref<HTMLElement | null>(null)
const style = ref<Record<string, string>>({})
watch(tooltip, async (tip) => {
	if (!tip) return
	style.value = { visibility: 'hidden' }
	await nextTick()
	if (!bubble.value || tooltip.value !== tip) return
	// The top layer keeps the bubble above modal dialogs.
	if (!bubble.value.matches(':popover-open')) bubble.value.showPopover?.()
	const rect = tip.target.getBoundingClientRect()
	const place = placeTooltip(
		rect,
		{ width: bubble.value.offsetWidth, height: bubble.value.offsetHeight },
		{ width: window.innerWidth, height: window.innerHeight },
		tip.side || 'bottom',
	)
	style.value = {
		left: `${place.left}px`,
		top: `${place.top}px`,
		transformOrigin: place.origin,
	}
})
</script>
<template>
	<Transition name="tooltip">
		<div
			v-if="tooltip"
			ref="bubble"
			class="tooltip-bubble"
			popover="manual"
			role="tooltip"
			:style="style"
		>
			{{ tooltip.text }}<small v-if="tooltip.detail">{{ tooltip.detail }}</small>
		</div>
	</Transition>
</template>
