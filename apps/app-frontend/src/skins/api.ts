import { invoke } from '../ipc-diagnostics.ts'
import type { Skin } from '../models.ts'

export type SavedSkin = {
	id: string
	name: string
	slim: boolean
	active_for: string[]
	preview: Skin | null
	/** `null` keeps the cape of the profile, `none` removes it, otherwise a cape id. */
	cape_id: string | null
	texture_key: string | null
}
export type Cape = { id: string; name: string; texture: string; equipped: boolean }
export type SkinProfile = {
	current: { texture: string; head: string | null; slim: boolean; saved_id: string | null } | null
	capes: Cape[]
}
export type SkinHistoryEntry = {
	id: number
	account_uuid: string
	skin_id: string | null
	skin_name: string
	applied_at: string
}
export type SkinDraft = { name: string; slim: boolean; capeId: string | null }

export const skinApi = {
	list: (account: string) => invoke<SavedSkin[]>('skin_library_list', { account }),
	history: (account: string) => invoke<SkinHistoryEntry[]>('skin_library_history', { account }),
	profile: (account: string, force = false) =>
		invoke<SkinProfile>('skin_profile', { account, force }),
	importCurrent: (account: string) => invoke<SavedSkin[]>('skin_import_current', { account }),
	save: (account: string, draft: SkinDraft, data: string) =>
		invoke<SavedSkin[]>('skin_library_save', { account, ...draft, data }),
	update: (account: string, id: string, draft: SkinDraft, data: string | null) =>
		invoke<SavedSkin[]>('skin_library_update', { account, id, ...draft, data }),
	remove: (account: string, id: string) =>
		invoke<SavedSkin[]>('skin_library_remove', { account, id }),
	apply: (account: string, id: string) =>
		invoke<SavedSkin[]>('skin_library_apply', { account, id }),
	reset: (account: string) => invoke<SavedSkin[]>('skin_library_reset', { account }),
}
