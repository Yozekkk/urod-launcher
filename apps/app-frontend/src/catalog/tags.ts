import type { CategoryTag, ContentKind, SearchHit } from '../game-api.ts'

/**
 * Russian names of Modrinth tags. Most follow the Russian locale of Modrinth,
 * `packages/ui/src/locales/ru-RU/index.json`, Copyright Rinth, Inc. and contributors, GPL-3.0-only.
 */
const names: Record<string, string> = {
	adventure: 'Приключения',
	atmosphere: 'Атмосфера',
	audio: 'Звуки',
	blocks: 'Блоки',
	bloom: 'Свечение',
	cartoon: 'Мультяшные',
	challenging: 'Испытания',
	'colored-lighting': 'Цветное освещение',
	combat: 'Бой',
	'core-shaders': 'Шейдеры ядра',
	cursed: 'Странные',
	decoration: 'Оформление',
	economy: 'Экономика',
	entities: 'Сущности',
	environment: 'Окружение',
	equipment: 'Снаряжение',
	fantasy: 'Фэнтези',
	foliage: 'Растительность',
	fonts: 'Шрифты',
	food: 'Еда',
	'game-mechanics': 'Игровые механики',
	gui: 'Интерфейс',
	high: 'Высокая',
	items: 'Предметы',
	'kitchen-sink': 'Всё подряд',
	library: 'Библиотеки',
	lightweight: 'Легковесные',
	locale: 'Языки',
	low: 'Низкая',
	magic: 'Магия',
	management: 'Управление',
	medium: 'Средняя',
	minigame: 'Мини-игры',
	mobs: 'Мобы',
	modded: 'Модовые',
	models: 'Модели',
	multiplayer: 'Сетевая игра',
	optimization: 'Оптимизация',
	'path-tracing': 'Трассировка пути',
	pbr: 'Поддержка PBR',
	potato: 'Минимальная',
	quests: 'Квесты',
	realistic: 'Реализм',
	reflections: 'Отражения',
	screenshot: 'Максимальная',
	'semi-realistic': 'Полуреализм',
	shadows: 'Тени',
	simplistic: 'Простые',
	social: 'Социальные',
	storage: 'Хранение',
	technology: 'Технологии',
	themed: 'Тематические',
	transportation: 'Передвижение',
	tweaks: 'Улучшения',
	utility: 'Утилиты',
	'vanilla-like': 'Ванильный вид',
	worldgen: 'Генерация мира',
	fabric: 'Fabric',
	forge: 'Forge',
	neoforge: 'NeoForge',
	quilt: 'Quilt',
	iris: 'Iris',
	optifine: 'OptiFine',
	canvas: 'Canvas',
	vanilla: 'Ванильный',
	'8x-': '8x и ниже',
	'512x+': '512x и выше',
}
const performance = ['potato', 'low', 'medium', 'high', 'screenshot']
const headers: Record<string, string> = {
	categories: 'Категории',
	features: 'Особенности',
	resolutions: 'Разрешение',
	'performance impact': 'Нагрузка на видеокарту',
}
const loaderTags = ['fabric', 'forge', 'neoforge', 'quilt', 'iris', 'optifine', 'canvas', 'vanilla']
/** Loaders that the launcher can install, and shader loaders. */
export const catalogLoaders: Record<ContentKind, string[]> = {
	mod: loaderTags.slice(0, 4),
	modpack: loaderTags.slice(0, 4),
	resourcepack: [],
	shader: loaderTags.slice(4),
}
export function tagName(tag: string): string {
	return names[tag] || tag.charAt(0).toUpperCase() + tag.slice(1).replace(/-/g, ' ')
}
export const isLoaderTag = (tag: string) => loaderTags.includes(tag)

export type TagGroup = { id: string; title: string; tags: string[] }
/** Splits categories into the sections of the filter column. */
export function groupCategories(tags: CategoryTag[]): TagGroup[] {
	const groups = new Map<string, string[]>()
	for (const { name, header } of tags) groups.set(header, [...(groups.get(header) || []), name])
	return [...groups].map(([id, list]) => ({
		id,
		title: headers[id] || tagName(id),
		tags: list.sort((a, b) =>
			id === 'resolutions'
				? Number.parseInt(a) - Number.parseInt(b)
				: id === 'performance impact'
					? performance.indexOf(a) - performance.indexOf(b)
					: tagName(a).localeCompare(tagName(b), 'ru'),
		),
	}))
}

/** Tags of a card: chosen categories first, then loaders. The rest is listed under «+N». */
export function cardTags(hit: SearchHit, hideLoaders: boolean, limit: number) {
	const sorted = (tags: string[]) =>
		[...new Set(tags)].sort(
			(a, b) => Number(isLoaderTag(a)) - Number(isLoaderTag(b)) || a.localeCompare(b),
		)
	const shown = sorted(hit.display_categories || hit.categories)
		.filter((tag) => !hideLoaders || !isLoaderTag(tag))
		.slice(0, limit)
	return { shown, rest: sorted(hit.categories).filter((tag) => !shown.includes(tag)) }
}

/** Where a project runs, in the words of a Modrinth card. */
export function environmentOf(
	hit: SearchHit,
): { icon: 'client' | 'server' | 'both'; text: string } | null {
	const { client_side: client, server_side: server } = hit
	const works = (side?: string) => side === 'optional' || side === 'required'
	if (client === 'optional' && server === 'optional')
		return { icon: 'both', text: 'Клиент или сервер' }
	if (client === 'required' && server === 'required')
		return { icon: 'both', text: 'Клиент и сервер' }
	if (works(client) && (server === 'optional' || server === 'unsupported'))
		return { icon: 'client', text: 'Клиент' }
	if (works(server) && (client === 'optional' || client === 'unsupported'))
		return { icon: 'server', text: 'Сервер' }
	return null
}
