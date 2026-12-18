/*
 * determineModelType is adapted from Modrinth App: apps/app-frontend/src/helpers/skins.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: split into image loading and a pure pixel check,
 * old 64x32 skins are always classic.
 */
const maxSkinBytes = 1_048_576

/** Slim skins leave the last two columns of the right arm transparent. */
export function isSlimSkin(width: number, height: number, armAlpha: ArrayLike<number>) {
	if (width !== 64 || height !== 64) return false
	for (let index = 3; index < armAlpha.length; index += 4) {
		if (armAlpha[index] !== 0) return false
	}
	return true
}

export async function detectSlim(texture: string) {
	const image = new Image()
	image.src = texture
	await image.decode()
	const canvas = document.createElement('canvas')
	canvas.width = image.width
	canvas.height = image.height
	const context = canvas.getContext('2d', { willReadFrequently: true })
	if (!context) return false
	context.drawImage(image, 0, 0)
	return isSlimSkin(image.width, image.height, context.getImageData(54, 20, 2, 12).data)
}

/** Reads a PNG chosen by the user; the backend validates and normalises it again. */
export async function readSkinFile(file: File) {
	if (file.type !== 'image/png' || file.size > maxSkinBytes)
		throw new Error('Выберите PNG размером до 1 МБ')
	const texture = await new Promise<string>((resolve, reject) => {
		const reader = new FileReader()
		reader.onload = () => resolve(String(reader.result))
		reader.onerror = () => reject(new Error('Не удалось прочитать файл'))
		reader.readAsDataURL(file)
	})
	const image = new Image()
	image.src = texture
	try {
		await image.decode()
	} catch {
		throw new Error('Файл повреждён или не является PNG')
	}
	if (image.width !== 64 || ![32, 64].includes(image.height))
		throw new Error('Нужна текстура скина 64×64 или 64×32')
	return { texture, slim: await detectSlim(texture), name: file.name.replace(/\.png$/i, '') }
}
