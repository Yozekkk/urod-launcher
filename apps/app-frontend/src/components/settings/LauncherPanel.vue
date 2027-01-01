<script setup lang="ts">
import type { Settings } from '../../models'
import SelectMenu from '../ui/SelectMenu.vue'
import SettingRow from './SettingRow.vue'
import SettingsSwitch from './SettingsSwitch.vue'

defineProps<{
	version: string
	busy: boolean
	autostart: boolean
	autostartAvailable: boolean
}>()
const emit = defineEmits<{ toggleAutostart: []; about: []; restart: [] }>()
const settings = defineModel<Settings>({ required: true })
const languages = [
	{ value: 'ru', label: 'Русский' },
	{ value: 'en', label: 'English' },
] as const
const launchBehaviors = [
	{ value: 'keep', label: 'Оставить открытым' },
	{ value: 'minimize', label: 'Свернуть' },
	{ value: 'hide', label: 'Скрыть до выхода из игры' },
] as const
</script>

<template>
	<div class="settings-panel">
		<SettingRow title="Язык навигации" detail="Названия разделов и часть подписей лаунчера.">
			<SelectMenu
				v-model="settings.customization.language"
				label="Язык навигации"
				:options="languages"
			/>
		</SettingRow>
		<SettingRow
			title="Запуск вместе с системой"
			:detail="
				autostartAvailable
					? 'Открывать UrodLauncher при входе в систему.'
					: 'Недоступно в текущей среде.'
			"
		>
			<SettingsSwitch
				label="Запуск вместе с системой"
				:model-value="autostart"
				:disabled="!autostartAvailable"
				@update:model-value="emit('toggleAutostart')"
			/>
		</SettingRow>
		<SettingRow
			title="Лаунчер после запуска игры"
			detail="Скрытое окно вернётся само, когда игра закроется."
		>
			<SelectMenu
				v-model="settings.launch_behavior"
				label="Лаунчер после запуска игры"
				:options="launchBehaviors"
			/>
		</SettingRow>
		<SettingRow title="О приложении" :detail="`UrodLauncher ${version}, лицензии и авторы.`">
			<button class="settings-button" @click="emit('about')">Открыть</button>
		</SettingRow>
		<SettingRow title="Перезапуск" detail="Закрыть и снова открыть лаунчер.">
			<button class="settings-button" :disabled="busy" @click="emit('restart')">
				Перезапустить
			</button>
		</SettingRow>
	</div>
</template>
