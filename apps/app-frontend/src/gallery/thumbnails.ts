import { reactive } from 'vue'
import { readThumbnail, shotId, shotVersion, type Shot } from './api.ts'

const PARALLEL = 4
const ATTEMPTS = 3
/** Previews of cards that are far away are kept up to this number. */
const KEEP = 200
// Survives leaving the page, so coming back does not decode the same files again.
const pictures = reactive(new Map<string, string>())

/** Loads previews only for cards near the visible part of the page. */
export function useThumbnails() {
	const near = new Map<string, Shot>()
	const failures = reactive(new Map<string, number>())
	const running = new Set<string>()
	let stopped = false

	function next() {
		while (!stopped && running.size < PARALLEL) {
			const shot = [...near.values()].find((item) => {
				const version = shotVersion(item)
				return (
					!pictures.has(version) && !running.has(version) && (failures.get(version) || 0) < ATTEMPTS
				)
			})
			if (!shot) return
			void read(shot)
		}
	}
	async function read(shot: Shot) {
		const version = shotVersion(shot)
		running.add(version)
		try {
			pictures.set(version, await readThumbnail(shot))
			trim()
		} catch {
			// Minecraft may still be writing the file; the finished one is a new version.
			failures.set(version, (failures.get(version) || 0) + 1)
		}
		running.delete(version)
		next()
	}
	function trim() {
		if (pictures.size <= KEEP) return
		const needed = new Set([...near.values()].map(shotVersion))
		for (const version of [...pictures.keys()]) {
			if (pictures.size <= KEEP) return
			if (!needed.has(version)) pictures.delete(version)
		}
	}
	return {
		source: (shot: Shot) => pictures.get(shotVersion(shot)),
		failed: (shot: Shot) => (failures.get(shotVersion(shot)) || 0) >= ATTEMPTS,
		enter(shot: Shot) {
			near.set(shotId(shot), shot)
			next()
		},
		leave(shot: Shot) {
			near.delete(shotId(shot))
		},
		stop() {
			stopped = true
			near.clear()
		},
	}
}
