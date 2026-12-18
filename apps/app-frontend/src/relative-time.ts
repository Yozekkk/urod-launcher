const format = new Intl.RelativeTimeFormat('ru', { numeric: 'auto' })
const units: [Intl.RelativeTimeFormatUnit, number][] = [
	['year', 31_536_000],
	['month', 2_592_000],
	['week', 604_800],
	['day', 86_400],
	['hour', 3600],
	['minute', 60],
]

/** «3 недели назад» for an ISO date; an empty string for an unknown date. */
export function relativeTime(value: string, now = Date.now()): string {
	const time = Date.parse(value)
	if (!Number.isFinite(time)) return ''
	const seconds = Math.min(0, Math.round((time - now) / 1000))
	const [unit, size] = units.find(([, size]) => -seconds >= size) || ['minute' as const, 60]
	return format.format(Math.trunc(seconds / size) || 0, unit)
}
