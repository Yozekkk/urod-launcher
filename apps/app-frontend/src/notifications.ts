import { reactive } from 'vue'

/**
 * Notification queue. Behaviour (timer paused on hover, newest at the bottom, bounded list) follows
 * Modrinth App's `NotificationPanel.vue` / notification manager.
 * Copyright Rinth, Inc. and contributors, GPL-3.0-only. Modified for UrodLauncher in December 2026.
 */
export type Notice = {
	id: number
	type: 'success' | 'info' | 'error'
	title?: string
	text: string
	count: number
}
export const NOTICE_MS = 5000
export const ERROR_NOTICE_MS = 12000
const LIMIT = 4

export function createNotifications() {
	const items = reactive<Notice[]>([])
	const timers = new Map<
		number,
		{ handle: ReturnType<typeof setTimeout>; at: number; left: number }
	>()
	let next = 1
	function dismiss(id: number) {
		const index = items.findIndex((item) => item.id === id)
		if (index >= 0) items.splice(index, 1)
		clearTimeout(timers.get(id)?.handle)
		timers.delete(id)
	}
	function arm(id: number, left: number) {
		clearTimeout(timers.get(id)?.handle)
		timers.set(id, { handle: setTimeout(() => dismiss(id), left), at: Date.now(), left })
	}
	function notify(notice: { type?: Notice['type']; title?: string; text?: string }) {
		const type = notice.type || 'success'
		const text = notice.text || ''
		const duration = type === 'error' ? ERROR_NOTICE_MS : NOTICE_MS
		const same = items.find(
			(item) => item.type === type && item.text === text && item.title === notice.title,
		)
		if (same) {
			same.count++
			arm(same.id, duration)
			return same.id
		}
		const id = next++
		items.push({ id, type, title: notice.title, text, count: 1 })
		arm(id, duration)
		while (items.length > LIMIT) dismiss(items[0].id)
		return id
	}
	function pause(id: number) {
		const timer = timers.get(id)
		if (!timer) return
		clearTimeout(timer.handle)
		timer.left = Math.max(800, timer.left - (Date.now() - timer.at))
	}
	function resume(id: number) {
		const timer = timers.get(id)
		if (timer) arm(id, timer.left)
	}
	return { items, notify, dismiss, pause, resume }
}
export const notifications = createNotifications()
export const notify = notifications.notify
