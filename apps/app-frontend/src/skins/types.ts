/*
 * Adapted from Modrinth App: packages/ui/src/composables/skin-rendering/types.ts
 * https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
 * Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
 * Modified for UrodLauncher in December 2026: Ears mod types removed.
 */
export interface SkinPreviewAnimationConfig {
	baseAnimation: string
	randomAnimations: string[]
	randomAnimationInterval?: number
	transitionDuration?: number
}

export type SkinPreviewFraming = 'page' | 'modal'

export interface SkinPreviewFitPadding {
	top: number
	right: number
	bottom: number
	left: number
}

export interface SkinPreviewBounds {
	min: SkinPreviewTuple
	max: SkinPreviewTuple
}

export interface SkinPreviewFitLock {
	containerSize: {
		width: number
		height: number
	}
	modelCenter: SkinPreviewTuple
	modelSize: SkinPreviewTuple
	padding: SkinPreviewFitPadding
	rotation: number
	visibleBounds: SkinPreviewBounds
}

export type SkinPreviewTuple = [number, number, number]
