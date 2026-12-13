import fs from 'node:fs'
import path from 'node:path'

const source = process.argv[2]
if (!source) throw new Error('Pass the pasted HTML file path')
const html = fs.readFileSync(source, 'utf8')
const pre = html.match(/<pre\b[^>]*>([\s\S]*?)<\/pre>/i)?.[1]
if (!pre) throw new Error('The attachment has no <pre> banner')
const decode = (value) => value.replace(/&(?:amp|lt|gt|quot|#39);/g, (entity) => ({
	'&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#39;': "'",
})[entity])
const rows = pre.split(/\r?\n/).map((line) => {
	const segments = []
	for (const match of line.matchAll(/<span\s+style="([^"]*)">([^<]*)<\/span>/g)) {
		const style = match[1]
		const text = decode(match[2])
		const fg = style.match(/(?:^|;)color:(#[0-9A-Fa-f]{6})/)?.[1] ?? '#AAAAAA'
		const bg = style.match(/background-color:(#[0-9A-Fa-f]{6})/)?.[1] ?? null
		if (text) segments.push({ text, fg, ...(bg ? { bg } : {}) })
	}
	return segments
}).filter((row) => row.length)
if (rows.length < 3) throw new Error('The parsed banner has too few rows')
const width = Math.max(...rows.map((row) => row.reduce((sum, segment) => sum + [...segment.text].length, 0)))
const output = path.resolve('shared/ascii-banner.json')
fs.mkdirSync(path.dirname(output), { recursive: true })
const compact = [
	' _   _ ____   ___  ____  ',
	'| | | |  _ \\ / _ \\|  _ \\ ',
	'| | | | |_) | | | | | | | |',
	'| |_| |  _ <| |_| | |_| |',
	' \\___/|_| \\_\\___/|____/  LAUNCHER',
]
fs.writeFileSync(output, JSON.stringify({ schema_version: 1, width, rows, compact }, null, '\t') + '\n')
console.log(`Saved ${rows.length} rows, ${width} columns to ${output}`)
