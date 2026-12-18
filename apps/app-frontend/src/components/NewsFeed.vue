<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '../ipc-diagnostics.ts'
import AppIcon from './AppIcon.vue'
type Post = { id: number; text: string; date: string; images: string[] }
const posts = ref<Post[]>([]),
	error = ref(''),
	loading = ref(false),
	expanded = ref<Record<number, boolean>>({})
let timer: ReturnType<typeof setTimeout> | undefined,
	stopped = false
const dates = new Intl.DateTimeFormat('ru', {
	day: 'numeric',
	month: 'short',
	hour: '2-digit',
	minute: '2-digit',
})
async function refresh(force = false) {
	if (loading.value || stopped) return
	clearTimeout(timer)
	loading.value = true
	try {
		const feed = await invoke<{ posts: Post[]; error: string | null }>('news_feed', { force })
		posts.value = feed.posts
		error.value = feed.error || ''
	} catch {
		error.value = 'Не удалось загрузить новости'
	} finally {
		loading.value = false
		if (!stopped) timer = setTimeout(() => refresh(), 300000)
	}
}
async function open(id: number) {
	try {
		await invoke('news_open', { id })
	} catch {
		error.value = 'Не удалось открыть Telegram'
	}
}
onMounted(() => refresh())
onUnmounted(() => {
	stopped = true
	clearTimeout(timer)
})
</script>
<template>
	<div class="telegram-news">
		<header>
			<h2>НОВОСТИ</h2>
			<button
				class="news-refresh"
				:class="{ loading }"
				aria-label="Обновить новости"
				title="Обновить новости"
				:disabled="loading"
				@click="refresh(true)"
			>
				<AppIcon name="refresh" :size="16" />
			</button>
		</header>
		<p v-if="error" class="news-error" role="status">{{ error }}</p>
		<div v-if="!posts.length && !error" class="news-skeleton" role="status">
			<span class="sr-only">Загрузка новостей…</span><i /><b /><b />
		</div>
		<TransitionGroup name="fade">
			<article v-for="post in posts" :key="post.id">
				<img
					v-for="src in post.images"
					:key="src"
					:src="src"
					alt="Изображение публикации"
					loading="lazy"
				/>
				<p :class="{ compact: !expanded[post.id] }">{{ post.text }}</p>
				<button
					v-if="post.text.length > 240"
					class="news-expand"
					:aria-expanded="!!expanded[post.id]"
					@click="expanded[post.id] = !expanded[post.id]"
				>
					{{ expanded[post.id] ? 'Свернуть' : 'Читать полностью' }}
				</button>
				<footer>
					<time :datetime="post.date">{{ dates.format(new Date(post.date)) }}</time>
					<a :href="`https://t.me/YrodNews/${post.id}`" @click.prevent="open(post.id)"
						>Telegram ↗</a
					>
				</footer>
			</article>
		</TransitionGroup>
	</div>
</template>
<style scoped>
.telegram-news {
	height: 100%;
	overflow: hidden auto;
}
.telegram-news header {
	display: flex;
	align-items: center;
	justify-content: space-between;
	margin-bottom: 8px;
}
.telegram-news h2 {
	margin: 0;
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 400;
	line-height: 25px;
}
.news-refresh {
	display: grid;
	place-items: center;
	width: 28px;
	height: 28px;
	border: 0;
	border-radius: calc(8px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-muted);
	cursor: pointer;
	transition:
		color var(--motion-base),
		background-color var(--motion-base);
}
.news-refresh:hover {
	background: var(--figma-control);
	color: var(--figma-text-soft);
}
.news-refresh:disabled {
	cursor: default;
}
.news-refresh.loading svg {
	animation: spin 0.9s linear infinite;
}
.news-error {
	margin: 0 0 12px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
}
article {
	margin-bottom: 26px;
	overflow-wrap: anywhere;
}
article img {
	display: block;
	width: 100%;
	margin-bottom: 14px;
	border: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(20px * var(--ui-round, 1));
}
article p {
	margin: 0;
	color: var(--figma-text-soft);
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 400;
	line-height: 1.25;
	white-space: pre-wrap;
}
article p.compact {
	display: -webkit-box;
	overflow: hidden;
	-webkit-box-orient: vertical;
	-webkit-line-clamp: 6;
}
.news-expand,
footer {
	margin-top: 8px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.news-expand {
	padding: 0;
	border: 0;
	background: transparent;
	font-family: inherit;
	cursor: pointer;
}
.news-expand:hover,
footer a:hover {
	color: var(--figma-text);
}
footer {
	display: flex;
	justify-content: space-between;
	gap: 10px;
}
footer a {
	color: inherit;
	text-decoration: none;
	white-space: nowrap;
}
.news-skeleton {
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.news-skeleton i,
.news-skeleton b {
	display: block;
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--figma-control);
}
.news-skeleton i {
	height: 98px;
	margin-bottom: 14px;
}
.news-skeleton b {
	height: 10px;
	margin-bottom: 8px;
}
.news-skeleton b:last-child {
	width: 60%;
}
</style>
