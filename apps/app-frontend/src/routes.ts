export type Page = 'gallery' | 'library' | 'content' | 'accounts' | 'skins' | 'settings'
export type LauncherRoute = { page: Page; detail: string | null }

export function parseLauncherRoute(hash: string): LauncherRoute {
	const parts =
		hash
			.replace(/^#?\/?/, '')
			.split('?')[0]
			?.split('/') || []
	const page = parts[0] === 'skins' ? 'accounts' : parts[0]
	if (page === 'library' || page === 'content') {
		const detail = parts[1]
		return { page, detail: detail && /^[A-Za-z0-9_-]{1,128}$/.test(detail) ? detail : null }
	}
	if (page === 'accounts') {
		// Sections of one account are routed, so the header's back button leaves them.
		const section = parts[0] === 'accounts' ? parts[1] : undefined
		return { page, detail: section === 'skins' || section === 'statistics' ? section : null }
	}
	if (page === 'gallery' || page === 'settings') return { page, detail: null }
	return { page: 'library', detail: null }
}

export function canonicalLauncherHash(hash: string): string {
	const route = parseLauncherRoute(hash)
	const query = route.page === 'content' && hash.includes('?') ? hash.slice(hash.indexOf('?')) : ''
	return `#/${route.page}${route.detail ? `/${route.detail}` : ''}${query}`
}

export function formatCount(value: number): string {
	return new Intl.NumberFormat('ru', {
		notation: value >= 10000 ? 'compact' : 'standard',
		maximumFractionDigits: 1,
	}).format(value)
}
