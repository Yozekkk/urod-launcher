const CONTROLS =
	'a,button,input,select,textarea,label,summary,option,dialog,[role]:not(main),[contenteditable],[data-tauri-drag-region]'
const CONTENT = 'img,canvas,video,svg,pre,code'

function onScrollbar(target: HTMLElement, event: PointerEvent) {
	return (
		(target.scrollHeight > target.clientHeight && event.offsetX > target.clientWidth) ||
		(target.scrollWidth > target.clientWidth && event.offsetY > target.clientHeight)
	)
}

/**
 * What a press may do with snow. Controls always win, text stays selectable, and a new
 * ball starts only on an empty place.
 */
export function snowAccess(event: PointerEvent): 'none' | 'grab' | 'roll' {
	const target = event.target
	if (event.button !== 0 || !(target instanceof HTMLElement)) return 'none'
	if (target.closest(CONTROLS) || onScrollbar(target, event)) return 'none'
	const hasText = [...target.childNodes].some(
		(node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim(),
	)
	return hasText || target.closest(CONTENT) ? 'grab' : 'roll'
}
