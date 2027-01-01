/** Placement helpers for menus and tooltips. Pure so they can be unit tested. */
export type Rect = { left: number; top: number; width: number; height: number }
export type Size = { width: number; height: number }
const MARGIN = 8

function clamp(value: number, min: number, max: number) {
	return Math.min(Math.max(value, min), Math.max(min, max))
}
/** Opens at the pointer and flips to stay inside the window; origin follows the pointer. */
export function placeAtPointer(x: number, y: number, menu: Size, view: Size) {
	const flipX = x + menu.width + MARGIN > view.width
	const flipY = y + menu.height + MARGIN > view.height
	const left = clamp(flipX ? x - menu.width : x, MARGIN, view.width - menu.width - MARGIN)
	const top = clamp(flipY ? y - menu.height : y, MARGIN, view.height - menu.height - MARGIN)
	return { left, top, origin: `${x - left}px ${y - top}px` }
}
/** Opens under the trigger (above it when there is no room below). */
export function placeUnder(
	anchor: Rect,
	menu: Size,
	view: Size,
	align: 'start' | 'end' = 'start',
	gap = 6,
) {
	const below = anchor.top + anchor.height + gap
	const above = anchor.top - gap - menu.height
	const flip = below + menu.height + MARGIN > view.height && above >= MARGIN
	const left = clamp(
		align === 'end' ? anchor.left + anchor.width - menu.width : anchor.left,
		MARGIN,
		view.width - menu.width - MARGIN,
	)
	return {
		left,
		top: flip ? above : below,
		origin: `${align === 'end' ? 'right' : 'left'} ${flip ? 'bottom' : 'top'}`,
	}
}
export function placeTooltip(
	anchor: Rect,
	tip: Size,
	view: Size,
	side: 'right' | 'left' | 'bottom',
	gap = 10,
) {
	if (side !== 'bottom')
		return {
			left: side === 'right' ? anchor.left + anchor.width + gap : anchor.left - gap - tip.width,
			top: clamp(
				anchor.top + (anchor.height - tip.height) / 2,
				MARGIN,
				view.height - tip.height - MARGIN,
			),
			origin: side === 'right' ? 'left center' : 'right center',
		}
	const below = anchor.top + anchor.height + gap
	const flip = below + tip.height + MARGIN > view.height
	return {
		left: clamp(
			anchor.left + (anchor.width - tip.width) / 2,
			MARGIN,
			view.width - tip.width - MARGIN,
		),
		top: flip ? anchor.top - gap - tip.height : below,
		origin: flip ? 'center bottom' : 'center top',
	}
}
