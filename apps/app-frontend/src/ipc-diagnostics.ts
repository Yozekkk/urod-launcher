import { invoke as nativeInvoke, type InvokeArgs, type InvokeOptions } from '@tauri-apps/api/core'

const excluded = new Set([
	'diagnostic_event',
	'diagnostic_events',
	'core_game_log_tail',
	'core_jobs',
	'core_instances',
])

export async function invoke<T>(
	command: string,
	args?: InvokeArgs,
	options?: InvokeOptions,
): Promise<T> {
	if (excluded.has(command) || !/^[a-z][a-z0-9_]{0,79}$/.test(command))
		return nativeInvoke<T>(command, args, options)
	const started = performance.now()
	try {
		const result = await nativeInvoke<T>(command, args, options)
		void nativeInvoke('diagnostic_event', {
			code: 'ipc_completed',
			detail: command,
			durationMs: Math.round(performance.now() - started),
		}).catch(() => {})
		return result
	} catch (reason) {
		void nativeInvoke('diagnostic_event', {
			code: 'ipc_failed',
			detail: command,
			durationMs: Math.round(performance.now() - started),
		}).catch(() => {})
		throw reason
	}
}
