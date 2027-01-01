export const defaults = {
	theme: 'dark',
	palette: 'red',
	accentCustom: '#d73547',
	secondaryColor: '#ff817f',
	fontFamily: 'Geologica',
	fontSize: 14,
	fontWeight: 400,
	scale: 1,
	radius: 12,
	borderWidth: 1,
	shadow: 0.5,
	panelOpacity: 0.95,
	backgroundType: 'solid',
	builtinBackground: 'graphite',
	customBackground: '',
	backgroundSize: 'cover',
	backgroundPosition: 'center',
	backgroundDim: 0.4,
	overlayColor: '#11171c',
	backgroundBlur: 0,
	reducedMotion: false,
	animationSpeed: 1,
	hoverStyle: 'lift',
	pageTransition: 'fade',
	focusGlow: true,
	buttonMotion: true,
	navStyle: 'tabs',
	sidebarWidth: 220,
	density: 'comfortable',
	homeOrder: 'community-first',
	showServer: true,
	showNews: true,
	cardStyle: 'solid',
	libraryColumns: 3,
	playPosition: 'right',
	showVersions: true,
	showModCount: true,
	showAccountHead: true,
	toastPosition: 'top-right',
	language: 'ru',
	highContrast: false,
	backgroundPattern: 'none',
	patternStrength: 0.3,
	backgroundMotion: false,
	libraryView: 'grid',
	coverShape: 'rounded',
	railSide: 'left',
	compactHeader: false,
	startPage: 'library',
	showPlaytime: true,
	logFontSize: 10,
	performance: 'standard',
	newYear: false,
} as const
export type Customization = {
	[K in keyof typeof defaults]: (typeof defaults)[K] extends number
		? number
		: (typeof defaults)[K] extends boolean
			? boolean
			: string
}
export type Field = {
	key: keyof Customization
	label: string
	kind: 'select' | 'range' | 'color' | 'toggle' | 'image'
	options?: readonly string[]
	min?: number
	max?: number
	step?: number
	/** Why the option changes nothing right now, or an empty string when it works. */
	idle?: (value: Customization) => string
}
const onlyImage = (value: Customization) =>
	value.backgroundType === 'image' ? '' : 'Нужен тип фона «Изображение».'
const onlyBackdrop = (value: Customization) =>
	value.backgroundType === 'solid' ? 'Нужен градиент или изображение на фоне.' : ''
const choices = (key: keyof Customization, label: string, options: readonly string[]): Field => ({
	key,
	label,
	kind: 'select',
	options,
})
const range = (
	key: keyof Customization,
	label: string,
	min: number,
	max: number,
	step: number,
): Field => ({ key, label, kind: 'range', min, max, step })
const color = (key: keyof Customization, label: string): Field => ({ key, label, kind: 'color' })
const toggle = (key: keyof Customization, label: string): Field => ({ key, label, kind: 'toggle' })
export const sections: { title: string; fields: Field[] }[] = [
	{
		title: 'Внешний вид',
		fields: [
			choices('theme', 'Тема', ['dark', 'light', 'system']),
			choices('palette', 'Акцентная палитра', [
				'red',
				'crimson',
				'amber',
				'green',
				'cyan',
				'blue',
				'violet',
				'pink',
				'custom',
			]),
			{
				...color('accentCustom', 'Свой акцент'),
				idle: (value) => (value.palette === 'custom' ? '' : 'Нужна палитра «Свой цвет».'),
			},
			color('secondaryColor', 'Дополнительный цвет'),
			choices('fontFamily', 'Шрифт', ['Geologica', 'Inter', 'Manrope', 'Poppins', 'system-ui']),
			range('fontSize', 'Размер текста', 12, 18, 1),
			range('fontWeight', 'Толщина шрифта', 400, 700, 100),
			range('scale', 'Масштаб', 0.8, 1.3, 0.05),
			range('radius', 'Скругление', 0, 24, 1),
			range('borderWidth', 'Толщина границ', 0, 3, 1),
			range('shadow', 'Интенсивность теней', 0, 1, 0.1),
			{
				...range('panelOpacity', 'Непрозрачность панелей', 0.65, 1, 0.05),
				idle: (value) => (value.cardStyle === 'glass' ? '' : onlyBackdrop(value)),
			},
			toggle('highContrast', 'Повышенный контраст'),
		],
	},
	{
		title: 'Фон приложения',
		fields: [
			choices('backgroundType', 'Тип фона', ['solid', 'gradient', 'image']),
			{
				...choices('builtinBackground', 'Встроенный градиент', [
					'graphite',
					'city',
					'ember',
					'sunset',
					'forest',
					'ocean',
					'aurora',
					'nether',
					'end',
				]),
				idle: (value) => (value.backgroundType === 'gradient' ? '' : 'Нужен тип фона «Градиент».'),
			},
			{ key: 'customBackground', label: 'Своё изображение', kind: 'image' },
			{
				...choices('backgroundSize', 'Масштаб изображения', ['cover', 'contain']),
				idle: onlyImage,
			},
			{
				...choices('backgroundPosition', 'Положение изображения', [
					'center',
					'top',
					'bottom',
					'left',
					'right',
				]),
				idle: onlyImage,
			},
			{ ...range('backgroundDim', 'Затемнение', 0, 0.9, 0.05), idle: onlyBackdrop },
			{ ...color('overlayColor', 'Цвет затемнения'), idle: onlyBackdrop },
			{ ...range('backgroundBlur', 'Размытие под панелями', 0, 20, 1), idle: onlyBackdrop },
			{
				...toggle('backgroundMotion', 'Медленное движение фона'),
				idle: (value) =>
					value.reducedMotion || value.performance === 'low'
						? 'Движение выключено другой настройкой.'
						: onlyBackdrop(value),
			},
			choices('backgroundPattern', 'Узор на фоне', ['none', 'dots', 'grid', 'stripes', 'blocks']),
			{
				...range('patternStrength', 'Заметность узора', 0.1, 1, 0.1),
				idle: (value) => (value.backgroundPattern === 'none' ? 'Сначала выберите узор.' : ''),
			},
		],
	},
	{
		title: 'Анимации',
		fields: [
			toggle('reducedMotion', 'Уменьшить движение'),
			range('animationSpeed', 'Скорость анимаций', 0.5, 2, 0.1),
			choices('hoverStyle', 'Эффект наведения', ['lift', 'glow', 'none']),
			choices('pageTransition', 'Переход страниц', ['fade', 'slide', 'none']),
			toggle('focusGlow', 'Подсветка фокуса'),
			toggle('buttonMotion', 'Микроанимации кнопок'),
		],
	},
	{
		title: 'Компоновка',
		fields: [
			choices('navStyle', 'Стиль навигации', ['tabs', 'pills', 'underline']),
			choices('railSide', 'Сторона боковой панели', ['left', 'right']),
			toggle('compactHeader', 'Низкая шапка'),
			toggle('showNews', 'Панель новостей'),
			range('sidebarWidth', 'Ширина боковой панели', 180, 300, 10),
			choices('density', 'Плотность', ['compact', 'comfortable', 'spacious']),
			choices('cardStyle', 'Стиль карточек', ['solid', 'outline', 'glass']),
			choices('libraryView', 'Вид библиотеки', ['grid', 'list', 'compact']),
			{
				...range('libraryColumns', 'Количество карточек в ряду', 1, 4, 1),
				idle: (value) =>
					value.libraryView === 'grid' ? '' : 'Действует для вида библиотеки «Сетка».',
			},
			choices('coverShape', 'Форма обложек', ['rounded', 'square', 'circle']),
		],
	},
	{
		title: 'Дополнительное отображение',
		fields: [
			choices('playPosition', 'Кнопка запуска', ['left', 'right']),
			toggle('showVersions', 'Версии Minecraft'),
			toggle('showModCount', 'Количество модов'),
			toggle('showPlaytime', 'Время в игре на карточках'),
			toggle('showAccountHead', 'Голова аккаунта в шапке'),
			choices('toastPosition', 'Положение уведомлений', ['top-right', 'bottom-right']),
			choices('startPage', 'Раздел при запуске', ['library', 'content', 'gallery', 'accounts']),
			range('logFontSize', 'Размер текста журнала', 9, 16, 1),
			choices('language', 'Язык навигации', ['ru', 'en']),
		],
	},
]
export const fields = sections.flatMap((section) => section.fields)
const legacyHomeFields = [
	choices('homeOrder', 'Порядок главной', ['community-first', 'server-first']),
	toggle('showServer', 'Карточка сервера'),
]
/** Shown as their own controls in the settings instead of rows of the customization panel. */
const separateFields = [
	choices('performance', 'Режим производительности', ['low', 'standard', 'high']),
	toggle('newYear', 'Новогодняя тема'),
]
const hex = /^#[0-9a-fA-F]{6}$/
export function validateCustomization(input: unknown): Customization {
	if (!input || typeof input !== 'object' || Array.isArray(input))
		throw Error('Ожидается объект настроек')
	const source = input as Record<string, unknown>
	if (Object.keys(source).some((key) => !(key in defaults)))
		throw Error('Файл содержит неизвестные параметры')
	const result = { ...defaults } as Customization
	for (const field of [...fields, ...separateFields, ...legacyHomeFields]) {
		const value =
			field.key === 'homeOrder' && source[field.key] === 'academy-first'
				? 'community-first'
				: source[field.key]
		if (value === undefined) continue
		if (
			field.kind === 'range' &&
			(typeof value !== 'number' ||
				!Number.isFinite(value) ||
				value < field.min! ||
				value > field.max!)
		)
			throw Error(`Некорректное значение: ${field.label}`)
		if (field.kind === 'toggle' && typeof value !== 'boolean')
			throw Error(`Некорректное значение: ${field.label}`)
		if (field.kind === 'color' && (typeof value !== 'string' || !hex.test(value)))
			throw Error(`Некорректный цвет: ${field.label}`)
		if (field.kind === 'select' && !field.options?.includes(String(value)))
			throw Error(`Некорректный выбор: ${field.label}`)
		if (
			field.kind === 'image' &&
			(typeof value !== 'string' ||
				(value !== '' &&
					(!/^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(value) ||
						value.length > 2_800_000)))
		)
			throw Error('Некорректное фоновое изображение')
		;(result as unknown as Record<string, unknown>)[field.key] = value
	}
	return result
}
export function normalizeCustomization(input: unknown): Customization {
	const result = { ...defaults } as Customization
	if (!input || typeof input !== 'object' || Array.isArray(input)) return result
	const source = input as Record<string, unknown>
	for (const key of Object.keys(defaults) as (keyof Customization)[]) {
		if (!(key in source)) continue
		try {
			;(result as unknown as Record<string, unknown>)[key] = validateCustomization({
				[key]: source[key],
			})[key]
		} catch {
			// Keep valid saved options when one older or damaged option cannot be used.
		}
	}
	return result
}
export const presets: Record<string, Partial<Customization>> = {
	Обычная: {},
	Город: {
		palette: 'red',
		theme: 'dark',
		backgroundType: 'gradient',
		builtinBackground: 'city',
		cardStyle: 'solid',
	},
	Минимализм: {
		palette: 'crimson',
		backgroundType: 'solid',
		cardStyle: 'outline',
		hoverStyle: 'none',
		reducedMotion: true,
	},
	Лес: {
		palette: 'green',
		backgroundType: 'gradient',
		builtinBackground: 'forest',
		backgroundPattern: 'blocks',
	},
	Незер: { palette: 'amber', backgroundType: 'gradient', builtinBackground: 'nether' },
	Край: {
		palette: 'violet',
		backgroundType: 'gradient',
		builtinBackground: 'end',
		backgroundPattern: 'dots',
		cardStyle: 'glass',
	},
	Океан: {
		palette: 'cyan',
		backgroundType: 'gradient',
		builtinBackground: 'ocean',
		cardStyle: 'glass',
	},
	Светлая: { theme: 'light', palette: 'blue', backgroundType: 'solid', cardStyle: 'solid' },
	// Winter colours lie over the chosen theme, so this look keeps the other settings.
	Новогодняя: { newYear: true },
}
export function applyPreset(current: Customization, name: string): Customization {
	if (presets[name]?.newYear) return { ...current, reducedMotion: false, ...presets[name] }
	// A look does not decide how much the computer should work.
	return { ...defaults, performance: current.performance, ...presets[name] }
}
const pick = <Value>(values: readonly Value[], random: () => number): Value =>
	values[Math.floor(random() * values.length)]!
/** Mixes colours, background and shapes; size, motion and layout stay as the person set them. */
export function randomLook(current: Customization, random: () => number = Math.random) {
	const options = (key: keyof Customization) =>
		fields
			.find((field) => field.key === key)!
			.options!.filter((option) => option !== 'custom' && option !== 'system')
	return {
		...current,
		newYear: false,
		theme: random() < 0.75 ? 'dark' : 'light',
		palette: pick(options('palette'), random),
		backgroundType: random() < 0.7 ? 'gradient' : 'solid',
		builtinBackground: pick(options('builtinBackground'), random),
		backgroundPattern: pick(options('backgroundPattern'), random),
		patternStrength: pick([0.2, 0.3, 0.4, 0.5], random),
		cardStyle: pick(options('cardStyle'), random),
		coverShape: pick(options('coverShape'), random),
		radius: pick([4, 8, 12, 16, 20], random),
	}
}
/** The look that the current settings match, if the person has not changed it further. */
export function currentPreset(current: Customization) {
	if (current.newYear) return Object.keys(presets).find((name) => presets[name]!.newYear)
	return Object.keys(presets).find((name) => {
		const look = applyPreset(current, name)
		return (Object.keys(look) as (keyof Customization)[]).every((key) => look[key] === current[key])
	})
}
const paletteColors: Record<string, string> = {
	red: '#d73547',
	crimson: '#b42a3b',
	violet: '#9269d9',
	blue: '#498ad6',
	green: '#2f9e5b',
	amber: '#c9781c',
	cyan: '#1f95a8',
	pink: '#d1508c',
}
export function applyCustomization(input: unknown) {
	const value = normalizeCustomization(input)
	const root = document.documentElement
	const theme =
		value.theme === 'system'
			? matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark'
			: value.theme
	root.dataset.theme = theme
	root.dataset.palette = value.palette
	root.dataset.performance = value.performance
	root.dataset.season = value.newYear ? 'new-year' : 'none'
	root.dataset.navStyle = value.navStyle
	root.dataset.density = value.density
	root.dataset.cardStyle = value.cardStyle
	root.dataset.hoverStyle = value.hoverStyle
	root.dataset.pageTransition = value.pageTransition
	root.dataset.focusGlow = String(value.focusGlow)
	root.dataset.buttonMotion = String(value.buttonMotion)
	root.dataset.playPosition = value.playPosition
	root.dataset.showVersions = String(value.showVersions)
	root.dataset.showModCount = String(value.showModCount)
	root.dataset.showAccountHead = String(value.showAccountHead)
	root.dataset.showPlaytime = String(value.showPlaytime)
	root.dataset.contrast = value.highContrast ? 'high' : 'normal'
	root.dataset.backgroundPattern = value.backgroundPattern
	root.dataset.backgroundMotion = String(
		value.backgroundMotion && !value.reducedMotion && value.performance !== 'low',
	)
	root.dataset.libraryView = value.libraryView
	root.dataset.coverShape = value.coverShape
	root.dataset.railSide = value.railSide
	root.dataset.compactHeader = String(value.compactHeader)
	root.dataset.showNews = String(value.showNews)
	root.dataset.toastPosition = value.toastPosition
	root.lang = value.language
	root.style.setProperty(
		'--accent-custom',
		value.palette === 'custom' ? value.accentCustom : paletteColors[value.palette]!,
	)
	root.style.setProperty('--accent-secondary', value.secondaryColor)
	root.style.setProperty('--ui-font', value.fontFamily)
	root.style.setProperty('--ui-font-size', `${value.fontSize}px`)
	root.style.setProperty('--ui-font-weight', String(value.fontWeight))
	root.style.setProperty('--ui-text', String(value.fontSize / defaults.fontSize))
	root.style.setProperty('--ui-scale', String(value.scale))
	root.style.setProperty('--ui-radius', `${value.radius}px`)
	root.style.setProperty('--ui-round', String(value.radius / defaults.radius))
	root.style.setProperty('--ui-border', `${value.borderWidth}px`)
	root.style.setProperty('--ui-line', String(value.borderWidth))
	root.style.setProperty('--ui-shadow', String(value.shadow))
	root.style.setProperty('--ui-opacity', String(value.panelOpacity))
	root.style.setProperty(
		'--ui-panel-bg',
		`${theme === 'light' ? '#ffffff' : '#151c22'}${Math.round(value.panelOpacity * 255)
			.toString(16)
			.padStart(2, '0')}`,
	)
	root.style.setProperty('--ui-rail', String(value.sidebarWidth / defaults.sidebarWidth))
	root.style.setProperty('--ui-columns', String(value.libraryColumns))
	root.style.setProperty(
		'--ui-motion',
		value.reducedMotion || value.performance === 'low'
			? '0'
			: // The variable multiplies durations, so a higher speed means a smaller number.
				String(Math.round((1 / value.animationSpeed) * 1000) / 1000),
	)
	root.style.setProperty('--ui-bg-size', value.backgroundSize)
	root.style.setProperty('--ui-bg-position', value.backgroundPosition)
	root.style.setProperty('--ui-bg-blur', `${value.backgroundBlur}px`)
	root.style.setProperty(
		'--ui-bg-overlay',
		theme === 'light' && value.backgroundType === 'solid'
			? '#00000000'
			: `${value.overlayColor}${Math.round(value.backgroundDim * 255)
					.toString(16)
					.padStart(2, '0')}`,
	)
	root.style.setProperty('--ui-bg-dim', String(value.backgroundDim))
	root.style.setProperty('--ui-pattern', String(value.patternStrength))
	root.style.setProperty('--ui-log-size', String(value.logFontSize))
	const builtin: Record<string, string> = {
		graphite: 'linear-gradient(160deg,#34383f,#16181b 58%,#24262b)',
		sunset: 'linear-gradient(165deg,#5b2a4e,#a2453f 52%,#d98a45)',
		forest: 'radial-gradient(circle at 20% 15%,#3f7a45,#16321f 45%,#0d1a13)',
		ocean: 'linear-gradient(165deg,#2b7f9c,#123c63 48%,#0a1830)',
		aurora:
			'radial-gradient(circle at 22% 12%,#2d9d86,transparent 46%),radial-gradient(circle at 78% 22%,#6a49b8,transparent 50%),linear-gradient(#0b1626,#0b1626)',
		nether: 'radial-gradient(circle at 50% 100%,#b5431b,#571313 42%,#1d0909)',
		end: 'radial-gradient(circle at 68% 24%,#6d5a95,#241b3a 48%,#0d0a16)',
		city: 'linear-gradient(135deg,#26252b,#11171c 52%,#351b26)',
		ember: 'radial-gradient(circle at 75% 20%,#632432,#11171c 60%)',
	}
	root.style.setProperty(
		'--ui-bg-image',
		value.backgroundType === 'image' && value.customBackground
			? `url("${value.customBackground}")`
			: value.backgroundType === 'gradient'
				? builtin[value.builtinBackground]!
				: 'none',
	)
	root.dataset.backgroundType = value.backgroundType
}
