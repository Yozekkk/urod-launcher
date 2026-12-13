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
				aria-label="Обновить новости"
				title="Обновить новости"
				:disabled="loading"
				@click="refresh(true)"
			>
				<AppIcon name="refresh" :size="18" />
			</button>
		</header>
		<p v-if="error" role="status">{{ error }}</p>
		<p v-if="!posts.length && !error">Загрузка новостей…</p>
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
			<time :datetime="post.date">{{ new Date(post.date).toLocaleString() }}</time>
			<a :href="`https://t.me/YrodNews/${post.id}`" @click.prevent="open(post.id)"
				>Посмотреть в Telegram ↗</a
			>
		</article>
	</div>
</template>
<style scoped>
.telegram-news {
	height: 100%;
	overflow-y: auto;
	overflow-x: hidden;
}
.telegram-news header {
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 8px;
}
.news-refresh {
	display: grid;
	place-items: center;
	width: 28px;
	height: 28px;
	border: 0;
	border-radius: 8px;
	background: transparent;
	color: #848488;
	cursor: pointer;
}
.news-refresh:hover,
.news-expand:hover {
	color: #e7e7e7;
}
.news-refresh:disabled {
	opacity: 0.5;
	cursor: wait;
}
.news-expand {
	border: 0;
	padding: 0;
	background: transparent;
	color: #848488;
	cursor: pointer;
	font: inherit;
	font-size: 12px;
}
.telegram-news .compact {
	display: -webkit-box;
	-webkit-line-clamp: 5;
	-webkit-box-orient: vertical;
	overflow: hidden;
}
.telegram-news article {
	margin: 18px 0 24px;
	overflow-wrap: anywhere;
}
.telegram-news a {
	color: inherit;
	text-decoration: none;
	display: block;
}
.telegram-news a::before {
	content: none;
}
.telegram-news img {
	width: 100%;
	border-radius: 18px;
	margin-bottom: 8px;
}
.telegram-news p {
	white-space: pre-wrap;
	font-size: 13px;
	line-height: 1.5;
}
.telegram-news time,
.telegram-news article > a {
	display: block;
	color: #999;
	font-size: 11px;
	margin-top: 8px;
}
</style>
