/** Ready-made extra Java arguments. The launcher sets the memory limit itself. */
export const jvmPresets = [
	{ value: 'none', label: 'Без дополнительных', arguments: '' },
	{
		value: 'g1',
		label: 'G1: короче паузы',
		arguments:
			'-XX:+UseG1GC -XX:MaxGCPauseMillis=50 -XX:+ParallelRefProcEnabled -XX:G1HeapRegionSize=8M',
	},
	{ value: 'zgc', label: 'ZGC: Java 17 и новее, от 8 ГБ', arguments: '-XX:+UseZGC' },
	{
		value: 'mixin',
		label: 'Отладка миксинов',
		arguments: '-Dmixin.debug.export=true -Dmixin.debug.verbose=true',
	},
] as const
export function jvmPreset(text: string): string {
	const value = text.trim().replace(/\s+/g, ' ')
	return jvmPresets.find((preset) => preset.arguments === value)?.value || 'custom'
}
