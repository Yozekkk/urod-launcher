const numbers = new Intl.NumberFormat('ru', { maximumFractionDigits: 1 })
/** Readable size with the binary step that Windows Explorer uses. */
export function fileSize(bytes: number): string {
	const units = ['Б', 'КБ', 'МБ', 'ГБ', 'ТБ']
	let value = Math.max(0, bytes)
	let unit = 0
	while (value >= 1024 && unit < units.length - 1) {
		value /= 1024
		unit++
	}
	return `${numbers.format(value)} ${units[unit]}`
}
