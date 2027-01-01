<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import AppIcon from './AppIcon.vue'
import MenuIcon from './ui/MenuIcon.vue'
import SelectMenu from './ui/SelectMenu.vue'
import SettingsSwitch from './settings/SettingsSwitch.vue'
import {
	applyPreset,
	currentPreset,
	defaults,
	fields,
	presets,
	randomLook,
	sections,
	validateCustomization,
	type Customization,
	type Field,
} from '../customization'
import { applyLook, MAX_LOOKS, type SavedLook } from '../looks'
const model = defineModel<Customization>({ required: true })
defineProps<{ still: boolean; busy: boolean; looks: SavedLook[] }>()
const emit = defineEmits<{ saveLook: [name: string]; removeLook: [name: string] }>()
const query = ref('')
const lookName = ref('')
/** Sections with the options that match the search; without a query the panel stays as it was. */
const shownSections = computed(() => {
	const text = query.value.trim().toLocaleLowerCase('ru')
	return sections
		.map((section) => ({
			...section,
			fields: section.fields.filter((field) =>
				`${field.label} ${section.title}`.toLocaleLowerCase('ru').includes(text),
			),
		}))
		.filter((section) => section.fields.length)
})
function storeLook() {
	const name = lookName.value.trim()
	if (!name) return
	emit('saveLook', name)
	lookName.value = ''
}
const selectedPreset = computed(() => currentPreset(model.value))
const presetDetails: Record<string, string> = {
	Обычная: 'Тёмная тема с красным акцентом.',
	Город: 'Градиентный фон ночного города.',
	Минимализм: 'Контурные карточки и меньше движения.',
	Лес: 'Зелёный акцент, лесной градиент и узор из блоков.',
	Незер: 'Янтарный акцент и отсвет лавы.',
	Край: 'Фиолетовый акцент, звёздный узор и стеклянные карточки.',
	Океан: 'Бирюзовый акцент, глубокая вода и стеклянные карточки.',
	Светлая: 'Светлые панели и синий акцент.',
	Новогодняя: 'Зимние цвета, снег, снежки и Дед Мороз. Остальные настройки сохраняются.',
}
const error = shallowRef('')
const fileInput = shallowRef<HTMLInputElement | null>(null)
const count = computed(() => fields.length)
const optionNames: Record<string, string> = {
	dark: 'Тёмная',
	light: 'Светлая',
	system: 'Системная',
	red: 'Красная',
	crimson: 'Бордовая',
	violet: 'Фиолетовая',
	blue: 'Синяя',
	custom: 'Свой цвет',
	solid: 'Однотонный',
	gradient: 'Градиент',
	image: 'Изображение',
	graphite: 'Графит',
	city: 'Город',
	ember: 'Жар',
	sunset: 'Закат',
	forest: 'Лес',
	ocean: 'Океан',
	aurora: 'Северное сияние',
	nether: 'Незер',
	end: 'Край',
	green: 'Зелёная',
	amber: 'Янтарная',
	cyan: 'Бирюзовая',
	pink: 'Розовая',
	dots: 'Точки',
	grid: 'Сетка',
	stripes: 'Полосы',
	blocks: 'Блоки',
	list: 'Список',
	rounded: 'Скруглённые',
	square: 'Квадратные',
	circle: 'Круглые',
	library: 'Библиотека',
	content: 'Каталог',
	gallery: 'Галерея',
	accounts: 'Аккаунты',
	cover: 'Заполнить',
	contain: 'Уместить',
	center: 'По центру',
	top: 'Сверху',
	bottom: 'Снизу',
	left: 'Слева',
	right: 'Справа',
	lift: 'Подъём',
	glow: 'Свечение',
	none: 'Без эффекта',
	fade: 'Плавный',
	slide: 'Сдвиг',
	tabs: 'Вкладки',
	pills: 'Капсулы',
	underline: 'Подчёркивание',
	compact: 'Компактная',
	comfortable: 'Обычная',
	spacious: 'Просторная',
	'community-first': 'Сообщество сначала',
	'server-first': 'Сервер сначала',
	outline: 'Контур',
	glass: 'Стекло',
	'top-right': 'Сверху справа',
	'bottom-right': 'Снизу справа',
	ru: 'Русский',
	en: 'English',
}
/** The same stored word can mean different things in different options. */
const fieldOptionNames: Record<string, string> = {
	'cardStyle:solid': 'Сплошной',
	'hoverStyle:none': 'Без эффекта',
	'pageTransition:none': 'Без перехода',
	'backgroundPattern:none': 'Без узора',
	'libraryView:compact': 'Мелкая сетка',
}
function optionLabel(option: string, key: string) {
	if (model.value.language !== 'en' && fieldOptionNames[`${key}:${option}`])
		return fieldOptionNames[`${key}:${option}`]!
	return model.value.language === 'en' ? option : optionNames[option] || option
}
function update(field: Field, value: string | boolean) {
	const typed = field.kind === 'range' ? Number(value) : value
	model.value = { ...model.value, [field.key]: typed }
}
function reset(key: keyof Customization) {
	model.value = { ...model.value, [key]: defaults[key] }
}
function preset(name: string) {
	model.value = applyPreset(model.value, name)
	error.value = ''
}
function exportJson() {
	const blob = new Blob([JSON.stringify(model.value, null, 2)], { type: 'application/json' })
	const url = URL.createObjectURL(blob)
	const link = document.createElement('a')
	link.href = url
	link.download = 'urodlauncher-customization.json'
	link.click()
	setTimeout(() => URL.revokeObjectURL(url), 1000)
}
async function importJson(event: Event) {
	const file = (event.target as HTMLInputElement).files?.[0]
	if (!file) return
	try {
		if (file.size > 3_000_000) throw Error('Файл слишком большой')
		model.value = validateCustomization(JSON.parse(await file.text()))
		error.value = ''
	} catch (reason) {
		error.value = reason instanceof Error ? reason.message : 'Не удалось импортировать файл'
	}
	if (fileInput.value) fileInput.value.value = ''
}
function uploadBackground(event: Event) {
	const file = (event.target as HTMLInputElement).files?.[0]
	if (!file) return
	if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type) || file.size > 2_000_000) {
		error.value = 'Выберите PNG, JPG или WebP до 2 МБ'
		return
	}
	const reader = new FileReader()
	reader.onload = () => {
		if (typeof reader.result === 'string')
			model.value = { ...model.value, customBackground: reader.result, backgroundType: 'image' }
	}
	reader.onerror = () => {
		error.value = 'Не удалось прочитать фон'
	}
	reader.readAsDataURL(file)
}
</script>
<template>
	<div class="customization-panel">
		<div class="customization-heading">
			<div>
				<h2>Кастомизация</h2>
				<p>{{ count }} параметров · изменения видны сразу и сохраняются автоматически.</p>
			</div>
			<button class="settings-button" @click="model = { ...defaults }">Сбросить всё</button>
		</div>
		<div class="customization-looks" role="radiogroup" aria-label="Готовое оформление">
			<label
				v-for="(_, name) in presets"
				:key="name"
				class="customization-look"
				:class="{ selected: selectedPreset === name }"
			>
				<input
					type="radio"
					name="customization-look"
					class="sr-only"
					:checked="selectedPreset === name"
					@change="preset(name)"
				/>
				<span
					><strong>{{ name }}</strong
					><small>{{ presetDetails[name] }}</small></span
				>
				<AppIcon v-if="selectedPreset === name" name="check" :size="15" />
			</label>
		</div>
		<p v-if="model.newYear" class="customization-hint" role="status">
			{{
				still
					? 'Снега нет, потому что анимации выключены режимом «Минимальная», настройками движения или системой.'
					: 'Зажмите кнопку мыши на пустом месте и ведите, чтобы скатать снежок. Поднесите один снежок к другому, и они склеятся; три друг на друге станут снеговиком. Щелчок разбивает снежок.'
			}}
		</p>
		<div class="customization-presets">
			<button class="settings-button" @click="model = randomLook(model)">Случайное</button>
			<button class="settings-button" @click="exportJson">Экспорт JSON</button>
			<label class="settings-button"
				>Импорт JSON<input
					ref="fileInput"
					type="file"
					accept="application/json,.json"
					aria-label="Импорт настроек JSON"
					@change="importJson"
			/></label>
		</div>
		<p v-if="error" role="alert" class="customization-error">{{ error }}</p>
		<div class="customization-own">
			<h3>Свои оформления</h3>
			<ul v-if="looks.length">
				<li v-for="look in looks" :key="look.name">
					<button class="settings-button" @click="model = applyLook(model, look)">
						{{ look.name }}</button
					><button
						class="customization-reset"
						:aria-label="`Удалить оформление ${look.name}`"
						title="Удалить оформление"
						:disabled="busy"
						@click="emit('removeLook', look.name)"
					>
						<AppIcon name="close" :size="14" />
					</button>
				</li>
			</ul>
			<form @submit.prevent="storeLook">
				<input
					v-model="lookName"
					class="settings-input"
					maxlength="40"
					aria-label="Название оформления"
					placeholder="Название, например «Вечер»"
				/><button
					class="settings-button"
					:disabled="
						busy ||
						!lookName.trim() ||
						(looks.length >= MAX_LOOKS && !looks.some((look) => look.name === lookName.trim()))
					"
				>
					Сохранить текущее
				</button>
			</form>
			<p>Своё фоновое изображение в оформление не входит. То же название заменит прежнее.</p>
		</div>
		<input
			v-model="query"
			type="search"
			class="settings-input customization-search"
			aria-label="Поиск параметра"
			placeholder="Поиск параметра"
		/>
		<p v-if="!shownSections.length" role="status" class="customization-hint">
			Такого параметра нет.
		</p>
		<details
			v-for="section in shownSections"
			:key="section.title"
			class="customization-group"
			:open="!!query.trim() || undefined"
		>
			<summary>{{ section.title }}</summary>
			<div
				v-for="field in section.fields"
				:key="field.key"
				class="customization-row"
				:class="{ idle: field.idle?.(model) }"
			>
				<label :for="`custom-${field.key}`"
					>{{ field.label }}<small v-if="field.idle?.(model)">{{ field.idle(model) }}</small></label
				>
				<SelectMenu
					v-if="field.kind === 'select'"
					:label="field.label"
					:model-value="String(model[field.key])"
					:options="
						field.options!.map((value) => ({ value, label: optionLabel(value, field.key) }))
					"
					@update:model-value="update(field, $event)"
				/>
				<span v-else-if="field.kind === 'range'" class="settings-range">
					<input
						:id="`custom-${field.key}`"
						type="range"
						:min="field.min"
						:max="field.max"
						:step="field.step"
						:value="model[field.key]"
						@input="update(field, ($event.target as HTMLInputElement).value)"
					/><output>{{ model[field.key] }}</output>
				</span>
				<input
					v-else-if="field.kind === 'color'"
					:id="`custom-${field.key}`"
					type="color"
					:value="model[field.key]"
					@input="update(field, ($event.target as HTMLInputElement).value)"
				/>
				<SettingsSwitch
					v-else-if="field.kind === 'toggle'"
					:label="field.label"
					:model-value="model[field.key] === true"
					@update:model-value="update(field, $event)"
				/>
				<label v-else class="settings-button customization-file"
					>Выбрать файл<input
						:id="`custom-${field.key}`"
						type="file"
						accept="image/png,image/jpeg,image/webp"
						@change="uploadBackground"
				/></label>
				<button
					class="customization-reset"
					:aria-label="`Сбросить ${field.label}`"
					title="Сбросить параметр"
					@click="reset(field.key)"
				>
					<MenuIcon name="restore" :size="14" />
				</button>
			</div>
		</details>
	</div>
</template>

<style scoped>
.customization-panel {
	padding-top: 18px;
	border-top: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
}
.customization-heading {
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 16px;
}
.customization-heading p {
	margin: 4px 0 0;
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
}
.customization-looks {
	display: flex;
	flex-direction: column;
	gap: 6px;
	margin-top: 16px;
}
.customization-look {
	position: relative;
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 14px;
	padding: 9px 14px;
	border: 1.5px solid transparent;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--tone-sunken);
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		border-color var(--motion-base);
}
.customization-look:hover {
	background: var(--tone-raised);
}
.customization-look.selected {
	border-color: var(--figma-accent);
}
.customization-look:has(input:focus-visible) {
	outline: 2px solid var(--figma-text);
	outline-offset: 2px;
}
.customization-look strong {
	display: block;
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
}
.customization-look small,
.customization-hint {
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	line-height: 1.35;
}
.customization-look svg {
	flex: none;
	color: var(--figma-accent);
}
.customization-hint {
	margin: 10px 0 0;
}
.customization-presets {
	display: flex;
	flex-wrap: wrap;
	gap: 8px;
	margin: 16px 0;
}
.customization-panel label.settings-button {
	position: relative;
	overflow: hidden;
}
.customization-panel label.settings-button input {
	position: absolute;
	inset: 0;
	opacity: 0;
	cursor: pointer;
}
.customization-panel label.settings-button:focus-within {
	outline: 2px solid var(--figma-accent);
	outline-offset: 2px;
}
.customization-group {
	border-top: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
}
.customization-group summary {
	padding: 12px 0;
	font-size: calc(15px * var(--ui-text, 1));
	font-weight: 500;
	cursor: pointer;
}
.customization-row {
	display: grid;
	grid-template-columns: minmax(0, 1fr) minmax(0, 220px) 28px;
	align-items: center;
	gap: 12px;
	min-height: 42px;
	font-size: calc(13px * var(--ui-text, 1));
}
.customization-row label > small {
	display: block;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.customization-row.idle > :nth-child(2) {
	opacity: 0.45;
}
.customization-search {
	width: 100%;
	margin-bottom: 12px;
}
.customization-own {
	margin-bottom: 18px;
}
.customization-own h3 {
	margin: 0 0 8px;
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
}
.customization-own ul {
	display: flex;
	flex-wrap: wrap;
	gap: 6px 10px;
	margin: 0 0 10px;
	padding: 0;
	list-style: none;
}
.customization-own li {
	display: flex;
	align-items: center;
}
.customization-own form {
	display: flex;
	gap: 8px;
}
.customization-own form input {
	flex: 1;
	min-width: 0;
}
.customization-own p {
	margin: 6px 0 0;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
.customization-row > :nth-child(2) {
	justify-self: end;
}
.customization-row > .settings-range {
	width: 100%;
}
.customization-row input[type='color'] {
	width: 54px;
	height: 28px;
	padding: 3px;
}
.customization-reset {
	display: grid;
	place-items: center;
	width: 28px;
	height: 28px;
	padding: 0;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-muted);
	cursor: pointer;
	transition: color var(--motion-base);
}
.customization-reset:hover {
	color: var(--figma-text);
}
.customization-error {
	color: var(--tone-danger);
}
</style>
