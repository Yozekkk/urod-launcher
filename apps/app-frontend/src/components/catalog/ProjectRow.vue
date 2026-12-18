<script setup lang="ts">
import { computed, ref } from 'vue'
import type { SearchHit } from '../../game-api'
import { relativeTime } from '../../relative-time'
import { formatCount } from '../../routes'
import AppIcon from '../AppIcon.vue'
import MenuIcon from '../ui/MenuIcon.vue'

const props = defineProps<{
	hit: SearchHit
	href: string
	busy: boolean
	installed: boolean
	gameVersion: string
}>()
const emit = defineEmits<{ install: [] }>()
const broken = ref(false)
const dates = new Intl.DateTimeFormat('ru', { dateStyle: 'long' })
const updated = computed(() => relativeTime(props.hit.date_modified))
const version = computed(() =>
	props.hit.versions.includes(props.gameVersion)
		? props.gameVersion
		: props.hit.versions[props.hit.versions.length - 1],
)
</script>

<template>
	<article class="project-row">
		<a :href="href" class="project-row-icon" tabindex="-1" aria-hidden="true">
			<img
				v-if="hit.icon_url?.startsWith('https://') && !broken"
				:src="hit.icon_url"
				width="53"
				height="53"
				alt=""
				loading="lazy"
				@error="broken = true"
			/>
			<span v-else>{{ hit.title.slice(0, 1).toUpperCase() }}</span>
		</a>
		<div class="project-row-copy">
			<p>
				<a :href="href">{{ hit.title }}</a
				><small>by {{ hit.author }}</small>
			</p>
			<p class="project-row-description">{{ hit.description }}</p>
			<p class="project-row-tags">
				<span v-if="version" :title="hit.versions.join(', ')">{{ version }}</span
				><span v-for="tag in hit.categories.slice(0, 3)" :key="tag">{{ tag }}</span>
			</p>
		</div>
		<div class="project-row-side">
			<button :class="{ installed }" :disabled="busy || installed" @click="emit('install')">
				<AppIcon v-if="installed" name="check" :size="11" />{{
					installed ? 'Установлено' : '+ Установить'
				}}
			</button>
			<small :title="`${hit.downloads.toLocaleString('ru')} загрузок`"
				><MenuIcon name="download" :size="10" />{{ formatCount(hit.downloads) }}</small
			>
			<small v-if="updated" :title="dates.format(new Date(hit.date_modified))"
				><MenuIcon name="restore" :size="10" />{{ updated }}</small
			>
		</div>
	</article>
</template>

<style scoped>
.project-row {
	position: relative;
	display: grid;
	grid-template-columns: 53px minmax(0, 1fr) auto;
	align-items: center;
	gap: 9px 12px;
	min-height: 80px;
	padding: 12px 14px;
	border: 1px solid transparent;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-control);
	transition:
		background-color var(--motion-base),
		border-color var(--motion-base);
}
.project-row:hover,
.project-row:focus-within {
	border-color: var(--figma-border);
	background: var(--tone-raised);
}
.project-row-icon {
	display: grid;
	place-items: center;
	width: 53px;
	height: 53px;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-muted);
	font-size: calc(20px * var(--ui-text, 1));
	overflow: hidden;
}
.project-row-icon img {
	width: 100%;
	height: 100%;
	object-fit: cover;
}
.project-row-copy {
	min-width: 0;
}
.project-row p {
	margin: 0;
}
.project-row-copy > p:first-child {
	display: flex;
	align-items: baseline;
	gap: 7px;
	white-space: nowrap;
}
.project-row-copy a {
	overflow: hidden;
	font-size: calc(14px * var(--ui-text, 1));
	text-overflow: ellipsis;
}
/* The title link covers the whole row; the install button stays above it. */
.project-row-copy a::after {
	position: absolute;
	inset: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	content: '';
}
.project-row-copy a:focus-visible {
	outline: none;
}
.project-row-copy a:focus-visible::after {
	outline: 2px solid var(--figma-accent);
}
.project-row small {
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
}
.project-row-description {
	margin-top: 2px !important;
	overflow: hidden;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
	text-overflow: ellipsis;
	white-space: nowrap;
}
.project-row-tags {
	display: flex;
	gap: 5px;
	margin-top: 5px !important;
	overflow: hidden;
}
.project-row-tags span {
	flex: none;
	padding: 1px 7px;
	border-radius: calc(6px * var(--ui-round, 1));
	background: var(--tone-raised);
	color: var(--figma-muted);
	font-size: calc(9px * var(--ui-text, 1));
	line-height: 14px;
}
.project-row-side {
	display: flex;
	flex-direction: column;
	align-items: flex-end;
	gap: 3px;
}
.project-row-side small {
	display: flex;
	align-items: center;
	gap: 5px;
	white-space: nowrap;
}
.project-row-side button {
	position: relative;
	z-index: 1;
	display: flex;
	align-items: center;
	gap: 4px;
	min-height: 23px;
	margin-bottom: 3px;
	padding: 0 11px;
	border: 1px solid var(--figma-accent);
	border-radius: calc(8px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-accent);
	font:
		400 calc(10px * var(--ui-text, 1)) var(--ui-font),
		sans-serif;
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		color var(--motion-base),
		transform var(--motion-base);
}
.project-row-side button:hover:not(:disabled) {
	background: var(--figma-accent);
	color: #fff;
}
.project-row-side button:active:not(:disabled) {
	transform: scale(0.96);
}
.project-row-side button:disabled {
	opacity: 0.6;
}
.project-row-side button.installed {
	border-color: var(--figma-border);
	color: var(--figma-muted);
	opacity: 1;
}
</style>
