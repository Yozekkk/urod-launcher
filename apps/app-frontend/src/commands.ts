/** One entry of the quick search opened with Ctrl+K. */
export type Command = {
	id: string
	label: string
	hint?: string
	icon?: string
	/** Instance icon; null shows the default one. */
	image?: string | null
	/** Extra words that find the entry. */
	words?: string
	run: () => unknown
}
const LIMIT = 40
/** Every typed word must match; entries whose name starts with the query come first. */
export function searchCommands(commands: readonly Command[], query: string): Command[] {
	const words = query.toLocaleLowerCase('ru').split(/\s+/).filter(Boolean)
	const label = (command: Command) => command.label.toLocaleLowerCase('ru')
	const starts = (command: Command) =>
		Number(words.length > 0 && label(command).startsWith(words[0]!))
	return commands
		.filter((command) => {
			const text = `${label(command)} ${(command.words || '').toLocaleLowerCase('ru')}`
			return words.every((word) => text.includes(word))
		})
		.map((command, index) => ({ command, index }))
		.sort((a, b) => starts(b.command) - starts(a.command) || a.index - b.index)
		.slice(0, LIMIT)
		.map((entry) => entry.command)
}
const digits: Record<string, number> = { Digit1: 0, Digit2: 1, Digit3: 2, Digit4: 3, Digit5: 4 }
export type Shortcut = { type: 'search' | 'create' } | { type: 'page'; index: number }
/** Uses physical keys, so shortcuts work with the Russian keyboard layout too. */
export function readShortcut(
	event: Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>,
): Shortcut | null {
	if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return null
	if (event.code === 'KeyK') return { type: 'search' }
	if (event.code === 'KeyN') return { type: 'create' }
	return event.code in digits ? { type: 'page', index: digits[event.code]! } : null
}
