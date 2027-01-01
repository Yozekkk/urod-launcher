<!--
	Card of the catalog. Its grid (icon, text, actions, tags, statistics) follows Modrinth's
	packages/ui/src/components/project/card/ProjectCard.vue
	(Copyright Rinth, Inc. and contributors, GPL-3.0-only). Rewritten for UrodLauncher in December 2026.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { Calendar, Download, Globe, Heart, History } from 'lucide-vue-next'
import type { SearchHit } from '../../game-api'
import type { InstallState } from '../../catalog/installs'
import { cardTags, environmentOf, isLoaderTag, tagName } from '../../catalog/tags'
import { relativeTime } from '../../relative-time'
import { formatCount } from '../../routes'
import { vTooltip } from '../../tooltip'
import InstallButton from './InstallButton.vue'
import TagIcon from './TagIcon.vue'

const props = defineProps<{
	hit: SearchHit
	href: string
	state: InstallState
	/** A target instance is selected, so the main button installs without questions. */
	direct: boolean
	hideLoaders: boolean
	/** Shows the publication date instead of the last update. */
	published: boolean
}>()
const emit = defineEmits<{ install: []; choose: [] }>()
const broken = ref(false)
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'long' })
const environment = computed(() =>
	['mod', 'modpack'].includes(props.hit.project_type) ? environmentOf(props.hit) : null,
)
const tags = computed(() => cardTags(props.hit, props.hideLoaders, environment.value ? 4 : 5))
const date = computed(() => {
	const value = (props.published && props.hit.date_created) || props.hit.date_modified
	const text = relativeTime(value)
	return text && { text, full: dates.format(new Date(value)) }
})
</script>

<template>
	<article class="project-card">
		<a :href="href" class="project-card-icon" tabindex="-1" aria-hidden="true">
			<img
				v-if="hit.icon_url?.startsWith('https://') && !broken"
				:src="hit.icon_url"
				width="72"
				height="72"
				alt=""
				loading="lazy"
				@error="broken = true"
			/>
			<span v-else>{{ hit.title.slice(0, 1).toUpperCase() }}</span>
		</a>
		<div class="project-card-info">
			<h2>
				<a :href="href">{{ hit.title }}</a
				><small>от {{ hit.author }}</small>
			</h2>
			<p>{{ hit.description }}</p>
		</div>
		<ul class="project-card-tags" aria-label="Категории">
			<li v-if="environment">
				<Globe v-if="environment.icon === 'both'" :size="12" aria-hidden="true" /><TagIcon
					v-else
					:name="environment.icon"
					:size="12"
				/>{{ environment.text }}
			</li>
			<li v-for="tag in tags.shown" :key="tag">
				<TagIcon v-if="isLoaderTag(tag)" :name="tag" :size="12" />{{ tagName(tag) }}
			</li>
			<li v-if="tags.rest.length" v-tooltip="tags.rest.map(tagName).join(', ')" class="more">
				+{{ tags.rest.length }}
			</li>
		</ul>
		<div class="project-card-stats">
			<span v-tooltip="`${hit.downloads.toLocaleString('ru')} загрузок`"
				><Download :size="14" aria-label="Загрузки" />{{ formatCount(hit.downloads) }}</span
			>
			<span
				v-if="hit.follows !== undefined"
				v-tooltip="`${hit.follows.toLocaleString('ru')} подписчиков`"
				><Heart :size="14" aria-label="Подписчики" />{{ formatCount(hit.follows) }}</span
			>
			<span v-if="date" v-tooltip="`${published ? 'Опубликован' : 'Обновлён'} ${date.full}`"
				><component
					:is="published ? Calendar : History"
					:size="14"
					:aria-label="published ? 'Опубликован' : 'Обновлён'"
				/>{{ date.text }}</span
			>
		</div>
		<InstallButton
			class="project-card-actions"
			:state="state"
			:title="hit.title"
			:choice="direct"
			@install="emit('install')"
			@choose="emit('choose')"
		/>
	</article>
</template>

<style scoped>
.project-card {
	position: relative;
	display: grid;
	grid-template:
		'icon info stats actions' 1fr
		'icon tags stats actions' auto / 72px minmax(0, 1fr) auto 52px;
	gap: 8px 16px;
	padding: 16px;
	border: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
	transition:
		background-color var(--motion-base),
		border-color var(--motion-base);
}
.project-card:hover {
	background: var(--tone-raised);
}
.project-card-icon {
	display: grid;
	grid-area: icon;
	place-items: center;
	align-self: center;
	width: 72px;
	height: 72px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-muted);
	font-size: calc(26px * var(--ui-text, 1));
	overflow: hidden;
}
.project-card-icon img {
	width: 100%;
	height: 100%;
	object-fit: cover;
}
.project-card-info {
	grid-area: info;
	min-width: 0;
}
h2 {
	display: flex;
	align-items: baseline;
	gap: 8px;
	margin: 0;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 500;
	line-height: 1.25;
	white-space: nowrap;
}
h2 a,
h2 small {
	overflow: hidden;
	text-overflow: ellipsis;
}
h2 a {
	color: var(--figma-text);
}
h2 small {
	flex: 0 1 auto;
	min-width: 40px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	font-weight: 400;
}
/* The title link covers the whole card; buttons and hints stay above it. */
h2 a::after {
	position: absolute;
	inset: 0;
	border-radius: calc(16px * var(--ui-round, 1));
	content: '';
}
h2 a:focus-visible {
	outline: none;
}
h2 a:focus-visible::after {
	outline: 2px solid var(--figma-accent);
}
.project-card-info p {
	display: -webkit-box;
	margin: 4px 0 0;
	overflow: hidden;
	-webkit-box-orient: vertical;
	-webkit-line-clamp: 2;
	color: var(--figma-text-soft);
	font-size: calc(12px * var(--ui-text, 1));
	/* Two lines are reserved, so every card has the same height. */
	min-height: 2.8em;
	line-height: 1.4;
	opacity: 0.8;
	overflow-wrap: anywhere;
}
.project-card-actions {
	position: relative;
	z-index: 1;
	grid-area: actions;
	align-self: center;
}
.project-card-stats {
	display: grid;
	grid-area: stats;
	align-content: center;
	gap: 8px;
	width: 136px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	font-variant-numeric: tabular-nums;
}
.project-card-stats span {
	position: relative;
	z-index: 1;
	display: flex;
	align-items: center;
	justify-self: start;
	gap: 8px;
	white-space: nowrap;
}
.project-card-stats svg {
	flex: none;
}
.project-card-tags {
	display: flex;
	grid-area: tags;
	flex-wrap: wrap;
	gap: 4px;
	align-self: end;
	margin: 0;
	padding: 0;
	list-style: none;
}
.project-card-tags li {
	display: inline-flex;
	align-items: center;
	gap: 4px;
	padding: 2px 8px;
	border: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
	line-height: 1.4;
	white-space: nowrap;
}
.project-card-tags .more {
	position: relative;
	z-index: 1;
}
@container catalog (max-width: 620px) {
	.project-card {
		grid-template:
			'icon info actions' auto
			'tags tags tags' auto
			'stats stats stats' auto / 56px minmax(0, 1fr) auto;
	}
	.project-card-icon {
		width: 56px;
		height: 56px;
	}
	.project-card-stats {
		display: flex;
		gap: 16px;
		width: auto;
	}
}
</style>
