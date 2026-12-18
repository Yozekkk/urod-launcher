<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { displayError } from '../game-api'
import { listShots, shotId, type Shot } from '../gallery/api'
import { useThumbnails } from '../gallery/thumbnails'
import { usePageLoading } from '../loading-bar'
import AppIcon from './AppIcon.vue'
import GalleryCard from './gallery/GalleryCard.vue'
import ScreenshotViewer from './gallery/ScreenshotViewer.vue'
import SelectMenu from './ui/SelectMenu.vue'

const POLL_MS = 2000
const PAGE = 60
const shots = ref<Shot[]>([]),
	sort = ref<'newest' | 'oldest'>('newest'),
	instance = ref(''),
	ready = ref(false),
	error = ref(''),
	count = ref(PAGE)
const viewer = ref<InstanceType<typeof ScreenshotViewer> | null>(null)
const thumbnails = useThumbnails()
const sorts = [
	{ value: 'newest', label: 'Сначала новые' },
	{ value: 'oldest', label: 'Сначала старые' },
] as const
// Only instances that have screenshots are offered.
const instances = computed(() => [
	{ value: '', label: 'Все' },
	...new Map(
		shots.value.map((s) => [s.instance_id, { value: s.instance_id, label: s.instance_name }]),
	).values(),
])
// The last screenshot of the chosen instance may be deleted.
watch(instances, (list) => {
	if (!list.some((item) => item.value === instance.value)) instance.value = ''
})
usePageLoading(computed(() => !ready.value))
// Adapted from Modrinth screenshots-page (Rinth, Inc., GPL-3.0-only).
const filtered = computed(() => {
	// The backend already sends the newest first.
	const list = shots.value.filter((s) => !instance.value || s.instance_id === instance.value)
	return sort.value === 'oldest' ? list.reverse() : list
})
const visible = computed(() => filtered.value.slice(0, count.value))
watch([instance, sort], () => (count.value = PAGE))

let timer: ReturnType<typeof setTimeout> | undefined,
	stopped = false,
	loading = false,
	again = false,
	revision: string | null = null
/** New and deleted files are noticed by a cheap listing of the folders while the page is seen. */
async function refresh() {
	if (stopped) return
	if (loading) {
		again = true
		return
	}
	loading = true
	clearTimeout(timer)
	try {
		const result = await listShots(revision)
		revision = result.revision
		if (result.screenshots) shots.value = result.screenshots
		error.value = ''
	} catch (e) {
		error.value = displayError(e)
	} finally {
		ready.value = true
		loading = false
		if (again) {
			again = false
			void refresh()
		} else if (!stopped && !document.hidden) timer = setTimeout(refresh, POLL_MS)
	}
}
function visibilityChanged() {
	if (document.hidden) clearTimeout(timer)
	else void refresh()
}
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'medium', timeStyle: 'short' })
const date = (s: Shot) => dates.format(new Date(s.created))

/** The next cards are added shortly before the end of the page is reached. */
const end = ref<HTMLElement | null>(null)
let observer: IntersectionObserver | undefined
watch(end, (element) => {
	observer?.disconnect()
	if (!element) return
	observer = new IntersectionObserver(
		(entries) => {
			if (entries[entries.length - 1].isIntersecting) count.value += PAGE
		},
		{ root: element.closest('.main-area'), rootMargin: '600px 0px' },
	)
	observer.observe(element)
})
onMounted(() => {
	void refresh()
	document.addEventListener('visibilitychange', visibilityChanged)
	window.addEventListener('focus', refresh)
})
onUnmounted(() => {
	stopped = true
	clearTimeout(timer)
	observer?.disconnect()
	thumbnails.stop()
	document.removeEventListener('visibilitychange', visibilityChanged)
	window.removeEventListener('focus', refresh)
})
</script>
<template>
	<section class="gallery">
		<header>
			<h1>Галерея</h1>
			<span>Сборка</span>
			<SelectMenu v-model="instance" label="Сборка" :options="instances" />
			<span>Сортировка</span>
			<SelectMenu v-model="sort" label="Сортировка" :options="sorts" />
		</header>
		<p v-if="error" class="gallery-error" role="alert">{{ error }}</p>
		<div v-if="!ready" class="gallery-grid" role="status" aria-label="Ищем скриншоты">
			<i v-for="index in 6" :key="index" class="gallery-loading" />
		</div>
		<div v-else-if="!filtered.length && !error" class="empty-state compact-empty">
			<AppIcon name="image" :size="35" />
			<h2>Скриншотов пока нет</h2>
			<p>Сделайте снимок в Minecraft клавишей F2, и он появится здесь.</p>
		</div>
		<TransitionGroup v-else name="gallery-item" tag="div" class="gallery-grid">
			<GalleryCard
				v-for="s in visible"
				:key="shotId(s)"
				:shot="s"
				:date="date(s)"
				:source="thumbnails.source(s)"
				:failed="thumbnails.failed(s)"
				@near="$event ? thumbnails.enter(s) : thumbnails.leave(s)"
				@open="viewer?.open(s)"
			/>
		</TransitionGroup>
		<!-- A new element for every page: an observer reports only changes. -->
		<i v-if="visible.length < filtered.length" :key="count" ref="end" class="gallery-end" />
		<ScreenshotViewer ref="viewer" :shots="filtered" :date="date" @changed="refresh" />
	</section>
</template>

<style scoped>
.gallery {
	padding: 26px 30px 32px 38px;
}
.gallery > header {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	gap: 10px 16px;
	margin-bottom: 22px;
	color: var(--figma-muted);
	font-size: calc(15px * var(--ui-text, 1));
}
.gallery h1 {
	flex: 1;
	margin: 0;
	color: var(--figma-text);
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 500;
}
.gallery > header :deep(.select-trigger) {
	min-width: 152px;
	height: 38px;
	padding: 0 14px;
	justify-content: space-between;
	border-radius: calc(14px * var(--ui-round, 1));
	color: var(--figma-text);
	font-size: calc(14px * var(--ui-text, 1));
}
.gallery-grid {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
	gap: 14px;
}
.gallery-loading {
	display: block;
	width: 100%;
	height: 100%;
	min-height: 120px;
	border-radius: calc(22px * var(--ui-round, 1));
	background: var(--figma-control);
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.gallery-end {
	display: block;
	height: 1px;
}
.gallery-item-enter-from {
	opacity: 0;
	transform: scale(0.94);
}
.gallery-error {
	color: var(--tone-danger);
	font-size: calc(13px * var(--ui-text, 1));
}
</style>
