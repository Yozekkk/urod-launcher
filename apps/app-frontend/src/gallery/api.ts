import { invoke as nativeInvoke } from '@tauri-apps/api/core'
import { invoke } from '../ipc-diagnostics.ts'
import { limitSize } from './geometry.ts'
import { shrink } from './paint.ts'

export type Shot = {
	instance_id: string
	instance_name: string
	name: string
	/** Milliseconds since the Unix epoch. */
	created: number
	modified: number
	size: number
}
export type Edit = Pick<Shot, 'instance_id' | 'name'>
/** One file keeps its identity when it is overwritten; the version changes. */
export const shotId = (shot: Edit) => `${shot.instance_id}/${shot.name}`
export const shotVersion = (shot: Shot) => `${shotId(shot)}/${shot.modified}/${shot.size}`

/** Polled, so it skips the diagnostics journal like the other polled commands. */
export const listShots = (known: string | null) =>
	nativeInvoke<{ revision: string; screenshots: Shot[] | null }>('gallery_list', { known })
export const readThumbnail = (shot: Shot) =>
	invoke<string>('gallery_thumbnail', { instanceId: shot.instance_id, name: shot.name })
export const openShot = (shot: Edit, folder: boolean) =>
	invoke<void>('gallery_open', { instanceId: shot.instance_id, name: shot.name, folder })

/** A screenshot reduced to Full HD, which is also the size of everything saved from it. */
export type Picture = { bitmap: ImageBitmap; width: number; height: number; reduced: boolean }
export async function readShot(shot: Edit): Promise<Picture> {
	const bytes = await invoke<ArrayBuffer>('gallery_read', {
		instanceId: shot.instance_id,
		name: shot.name,
	})
	let original: ImageBitmap
	try {
		original = await createImageBitmap(new Blob([bytes], { type: 'image/png' }), {
			colorSpaceConversion: 'none',
		})
	} catch {
		throw new Error('Не удалось прочитать изображение. Возможно, файл повреждён.')
	}
	const { width, height } = original
	const size = limitSize(width, height)
	if (size.x === width && size.y === height)
		return { bitmap: original, width, height, reduced: false }
	try {
		return { bitmap: await shrink(original, size.x, size.y), width, height, reduced: true }
	} finally {
		original.close()
	}
}
async function send<T>(command: string, shot: Edit, png: Blob, mode = ''): Promise<T> {
	const fields = new URLSearchParams({ instance: shot.instance_id, name: shot.name, mode })
	return invoke<T>(command, new Uint8Array(await png.arrayBuffer()), {
		headers: { 'x-screenshot': fields.toString() },
	})
}
/** Resolves to the name of the written file. */
export const saveShot = (shot: Edit, png: Blob, mode: 'copy' | 'replace') =>
	send<string>('gallery_save', shot, png, mode)
/** Resolves to the chosen path, or `null` when the dialog was cancelled. */
export const exportShot = (shot: Edit, png: Blob) =>
	send<string | null>('gallery_export', shot, png)
export const copyShot = (shot: Edit, png: Blob) => send<void>('gallery_copy', shot, png)
