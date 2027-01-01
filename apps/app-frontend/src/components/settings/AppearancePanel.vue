<script setup lang="ts">
import { computed } from 'vue'
import type { Settings } from '../../models'
import CustomizationPanel from '../CustomizationPanel.vue'
import SettingRow from './SettingRow.vue'
import SettingsSwitch from './SettingsSwitch.vue'

defineProps<{ still: boolean; busy: boolean }>()
const emit = defineEmits<{ saveLook: [name: string]; removeLook: [name: string] }>()
const settings = defineModel<Settings>({ required: true })
// The light or dark theme is chosen in the customization below; this one only deepens the dark one.
const deepBlack = computed({
	get: () => settings.value.theme === 'oled',
	set: (on) => (settings.value.theme = on ? 'oled' : 'dark'),
})
const switches = [
	{ key: 'animations', title: 'Плавные анимации', detail: 'Переходы страниц, меню и окон.' },
	{ key: 'blur', title: 'Прозрачность и размытие', detail: 'Размытие фона под окнами.' },
	{
		key: 'reduced_motion',
		title: 'Уменьшить движение',
		detail: 'Отключить необязательные анимации, включая 3D-модель скина.',
	},
] as const
</script>

<template>
	<div class="settings-panel">
		<SettingRow title="Глубокий чёрный" detail="Чисто чёрный фон в тёмной теме, удобно для OLED.">
			<SettingsSwitch v-model="deepBlack" label="Глубокий чёрный" />
		</SettingRow>
		<SettingRow v-for="item in switches" :key="item.key" :title="item.title" :detail="item.detail">
			<SettingsSwitch v-model="settings[item.key]" :label="item.title" />
		</SettingRow>
		<CustomizationPanel
			v-model="settings.customization"
			:still="still"
			:busy="busy"
			:looks="settings.looks"
			@save-look="emit('saveLook', $event)"
			@remove-look="emit('removeLook', $event)"
		/>
	</div>
</template>
