<script setup lang="ts">
import {
	Copy,
	Download,
	FolderOpen,
	Image,
	PackageOpen,
	Pencil,
	Play,
	Plus,
	RefreshCw,
	RotateCcw,
	Settings,
	Square,
	Trash2,
	Upload,
} from 'lucide-vue-next'

defineProps<{ name: string; size?: number }>()
const icons = {
	play: Play,
	stop: Square,
	download: Download,
	open: PackageOpen,
	plus: Plus,
	settings: Settings,
	edit: Pencil,
	image: Image,
	folder: FolderOpen,
	copy: Copy,
	export: Upload,
	trash: Trash2,
	refresh: RefreshCw,
	restore: RotateCcw,
} as const
</script>
<template>
	<component
		:is="icons[name as keyof typeof icons] || PackageOpen"
		:size="size || 16"
		:stroke-width="1.8"
		aria-hidden="true"
	/>
</template>
