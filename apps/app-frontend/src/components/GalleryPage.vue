<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '../ipc-diagnostics.ts'
type Shot = {
	instance_id: string
	instance_name: string
	name: string
	created: number
	modified: number
}
const shots = ref<Shot[]>([]),
	sort = ref<'newest' | 'oldest'>('newest'),
	error = ref(''),
	selected = ref<Shot | null>(null)
const thumbnails = ref<Record<string, string>>({}),
	full = ref(''),
	count = ref(30)
const dialog = ref<HTMLDialogElement | null>(null)
const key = (s: Shot) => `${s.instance_id}/${s.name}/${s.modified}`
// Adapted from Modrinth screenshots-page (Rinth, Inc., GPL-3.0-only).
const filtered = computed(() =>
	[...shots.value].sort((a, b) => {
		const difference = a.created - b.created
		return sort.value === 'oldest' ? difference : -difference
	}),
)
const visible = computed(() => filtered.value.slice(0, count.value))
let timer: ReturnType<typeof setTimeout> | undefined,
	stopped = false,
	loading = false
async function refresh() {
	if (loading || stopped) return
	loading = true
	try {
		shots.value = await invoke<Shot[]>('gallery_list')
		const keys = new Set(shots.value.map(key))
		for (const k of Object.keys(thumbnails.value)) if (!keys.has(k)) delete thumbnails.value[k]
		await loadThumbnails()
		error.value = ''
	} catch (e) {
		error.value = String(e)
	} finally {
		loading = false
		if (!stopped) timer = setTimeout(refresh, 5000)
	}
}
async function loadThumbnails() {
	for (const s of visible.value) {
		if (stopped) return
		if (!thumbnails.value[key(s)]) {
			try {
				thumbnails.value[key(s)] = await invoke<string>('gallery_image', {
					instanceId: s.instance_id,
					name: s.name,
					thumbnail: true,
				})
			} catch {
				/* A screenshot may still be written; the next scan retries it. */
			}
		}
	}
}
async function show(s: Shot) {
	selected.value = s
	full.value = ''
	dialog.value?.showModal()
	try {
		const value = await invoke<string>('gallery_image', {
			instanceId: s.instance_id,
			name: s.name,
			thumbnail: false,
		})
		if (selected.value === s) full.value = value
	} catch (e) {
		error.value = String(e)
	}
}
async function open(folder: boolean) {
	const s = selected.value
	if (!s) return
	try {
		await invoke('gallery_open', { instanceId: s.instance_id, name: s.name, folder })
	} catch (e) {
		error.value = String(e)
	}
}
function date(s: Shot) {
	return new Date(s.created * 1000).toLocaleString()
}
function changeFilter() {
	count.value = 30
	void loadThumbnails()
}
function showMore() {
	count.value += 30
	void loadThumbnails()
}
function closePreview() {
	selected.value = null
	full.value = ''
}
onMounted(refresh)
onUnmounted(() => {
	stopped = true
	clearTimeout(timer)
})
</script>
<template>
	<section class="page screenshot-gallery">
		<div class="gallery-heading">
			<h1>Галерея</h1>
			<label
				>Сортировка<select v-model="sort" @change="changeFilter">
					<option value="newest">Сначала новые</option>
					<option value="oldest">Сначала старые</option>
				</select></label
			>
		</div>
		<p v-if="error" role="alert">{{ error }}</p>
		<p v-if="!shots.length">Скриншотов пока нет. Сделайте снимок в Minecraft клавишей F2.</p>
		<div class="screenshot-grid">
			<button v-for="s in visible" :key="key(s)" class="screenshot-card" @click="show(s)">
				<img
					v-if="thumbnails[key(s)]"
					:src="thumbnails[key(s)]"
					:alt="s.name"
					loading="lazy"
				/><span>{{ s.instance_name }}</span
				><small>{{ date(s) }}</small>
			</button>
		</div>
		<button v-if="visible.length < filtered.length" @click="showMore">Показать ещё</button>
		<dialog ref="dialog" class="modal screenshot-preview" @close="closePreview">
			<button aria-label="Закрыть изображение" @click="dialog?.close()">Закрыть</button>
			<h2>{{ selected?.instance_name }}</h2>
			<p>{{ selected?.name }}</p>
			<img v-if="full" :src="full" :alt="selected?.name" />
			<p v-else>Загрузка…</p>
			<button @click="open(false)">Открыть файл</button
			><button @click="open(true)">Показать в папке</button>
		</dialog>
	</section>
</template>
<style scoped>
.gallery-heading {
	display: flex;
	align-items: center;
	gap: 24px;
	flex-wrap: wrap;
	margin-bottom: 24px;
}
.gallery-heading h1 {
	margin: 0;
}
.gallery-heading label {
	display: flex;
	align-items: center;
	gap: 12px;
}
.gallery-heading span,
small {
	color: var(--text-secondary, #999);
}
.screenshot-grid {
	display: grid;
	grid-template-columns: repeat(3, minmax(0, 1fr));
	gap: 14px;
}
.screenshot-card {
	display: flex;
	flex-direction: column;
	text-align: left;
	gap: 8px;
	border-radius: 18px;
	background: #222;
	padding: 12px;
	overflow: hidden;
}
.screenshot-card img {
	width: 100%;
	aspect-ratio: 16/9;
	object-fit: cover;
	border-radius: 12px;
}
.screenshot-preview {
	max-width: 90vw;
	width: 1000px;
}
.screenshot-preview img {
	display: block;
	max-width: 100%;
	max-height: 65vh;
	margin: auto;
	object-fit: contain;
}
@media (max-width: 1000px) {
	.screenshot-grid {
		grid-template-columns: repeat(2, minmax(0, 1fr));
	}
}
</style>
