import type { InstalledContent } from './game-api.ts'

/** Plain list of mods, resource packs and shaders for a message or a document. */
export function contentListText(
	content: readonly InstalledContent[],
	format: 'text' | 'markdown',
): string {
	const titles = { mod: 'Моды', resourcepack: 'Наборы ресурсов', shader: 'Шейдеры' } as const
	return (Object.keys(titles) as (keyof typeof titles)[])
		.flatMap((kind) => {
			const items = content
				.filter((item) => item.kind === kind)
				.sort((a, b) => a.name.localeCompare(b.name, 'ru'))
			if (!items.length) return []
			const lines = items.map((item) => {
				const name =
					format === 'markdown' && item.project_id
						? `[${item.name.replace(/[[\]\\]/g, '\\$&')}](https://modrinth.com/project/${item.project_id})`
						: item.name
				const version = item.version_number ? ` ${item.version_number}` : ''
				return `${format === 'markdown' ? '- ' : ''}${name}${version}${item.enabled ? '' : ' (выключен)'}`
			})
			const title = `${titles[kind]} (${items.length})`
			return [[format === 'markdown' ? `## ${title}\n` : `${title}:`, ...lines].join('\n')]
		})
		.join('\n\n')
}
