import { defaults, normalizeCustomization, type Customization } from './customization.ts'

/** A named set of personal settings that the player saved. */
export type SavedLook = { name: string; customization: Partial<Customization> }
export const MAX_LOOKS = 24
/** The settings a look must not carry: the picture is too large, the other one depends on the computer. */
const personal = ['customBackground', 'performance'] as const

export function makeLook(name: string, current: Customization): SavedLook {
	const customization: Partial<Customization> = { ...current }
	for (const key of personal) delete customization[key]
	// Only changed values are stored, so a look keeps following improved defaults.
	for (const key of Object.keys(customization) as (keyof Customization)[])
		if (customization[key] === defaults[key]) delete customization[key]
	return { name: name.trim().slice(0, 40), customization }
}
export function applyLook(current: Customization, look: SavedLook): Customization {
	const next = normalizeCustomization(look.customization)
	return {
		...next,
		customBackground: current.customBackground,
		performance: current.performance,
	}
}
/** Adds the look or replaces the one with the same name. */
export function putLook(looks: readonly SavedLook[], look: SavedLook): SavedLook[] {
	const exists = looks.some((item) => item.name === look.name)
	return exists
		? looks.map((item) => (item.name === look.name ? look : item))
		: [...looks, look].slice(0, MAX_LOOKS)
}
export function readLooks(input: unknown): SavedLook[] {
	if (!Array.isArray(input)) return []
	return input.filter(
		(look): look is SavedLook =>
			!!look &&
			typeof look === 'object' &&
			typeof look.name === 'string' &&
			!!look.name &&
			!!look.customization &&
			typeof look.customization === 'object',
	)
}
