<script setup lang="ts">
import { computed, ref } from 'vue'
import { contentKindNames, loaderNames, type Project, type ProjectVersion } from '../../game-api'
import { renderProjectMarkdown } from '../../project-markdown'
import { relativeTime } from '../../relative-time'
import { formatCount } from '../../routes'
import type { InstallState } from '../../catalog/installs'
import InstallButton from './InstallButton.vue'
import MenuIcon from '../ui/MenuIcon.vue'

const SHOWN = 12
const props = defineProps<{
	project: Project
	versions: ProjectVersion[]
	state: InstallState
	/** Name of the instance that the main button installs into. */
	target?: string
}>()
const emit = defineEmits<{ install: []; choose: [] }>()
const allVersions = ref(false)
const body = computed(() => renderProjectMarkdown(props.project.body || ''))
// Newest Minecraft versions matter most; the API lists them oldest first.
const gameVersions = computed(() => [...props.project.game_versions].reverse())
const shownGameVersions = computed(() =>
	allVersions.value ? gameVersions.value : gameVersions.value.slice(0, SHOWN),
)
const loaderName = (value: string) => (loaderNames as Record<string, string>)[value] || value
</script>

<template>
	<div class="project-hero">
		<img
			v-if="project.icon_url?.startsWith('https://')"
			:src="project.icon_url"
			width="72"
			height="72"
			alt=""
		/>
		<span v-else>{{ project.title.slice(0, 1).toUpperCase() }}</span>
		<div>
			<h1>{{ project.title }}</h1>
			<p>{{ project.description }}</p>
			<small>
				<b>{{ contentKindNames[project.project_type] || 'Проект' }}</b>
				<span><MenuIcon name="download" :size="11" />{{ formatCount(project.downloads) }}</span>
				<span><MenuIcon name="restore" :size="11" />{{ relativeTime(project.updated) }}</span>
			</small>
		</div>
		<div class="project-install">
			<InstallButton
				:state="state"
				:title="project.title"
				:disabled="!versions.length"
				:choice="!!target"
				look="filled"
				@install="emit('install')"
				@choose="emit('choose')"
			/>
			<small v-if="target">в «{{ target }}»</small>
		</div>
	</div>
	<div class="project-layout">
		<article>
			<h2>О проекте</h2>
			<!-- Only tag-allowlisted, attribute-free DOMPurify output reaches this surface. -->
			<!-- eslint-disable-next-line vue/no-v-html -->
			<div v-if="body" class="project-markdown" v-html="body" />
			<p v-else>{{ project.description }}</p>
		</article>
		<aside>
			<h2>Совместимость</h2>
			<h3>Minecraft</h3>
			<p class="project-chips">
				<span v-for="version in shownGameVersions" :key="version">{{ version }}</span>
				<button v-if="gameVersions.length > SHOWN" @click="allVersions = !allVersions">
					{{ allVersions ? 'Свернуть' : `Ещё ${gameVersions.length - SHOWN}` }}
				</button>
			</p>
			<template v-if="project.loaders.length">
				<h3>Загрузчики</h3>
				<p class="project-chips">
					<span v-for="item in project.loaders" :key="item">{{ loaderName(item) }}</span>
				</p>
			</template>
			<h3>Последние версии</h3>
			<ul>
				<li v-for="version in versions.slice(0, SHOWN)" :key="version.id">
					<strong :title="version.version_number">{{ version.version_number }}</strong>
					<small :class="version.version_type">{{ version.version_type }}</small>
					<span :title="version.game_versions.join(', ')">{{
						version.game_versions.join(', ')
					}}</span>
				</li>
			</ul>
		</aside>
	</div>
</template>

<style scoped>
.project-hero {
	display: flex;
	align-items: center;
	gap: 16px;
	padding: 16px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
}
.project-hero > img,
.project-hero > span {
	display: grid;
	flex: none;
	place-items: center;
	width: 72px;
	height: 72px;
	border-radius: calc(12px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-muted);
	font-size: calc(28px * var(--ui-text, 1));
	object-fit: cover;
}
.project-hero > .project-install {
	display: grid;
	flex: none;
	justify-items: end;
	gap: 8px;
	max-width: 200px;
}
.project-install small {
	max-width: 100%;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.project-hero > div:not(.project-install) {
	flex: 1;
	min-width: 0;
}
h1 {
	margin: 0;
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 500;
	overflow-wrap: anywhere;
}
.project-hero p {
	margin: 4px 0 8px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	line-height: 1.4;
}
.project-hero small,
.project-hero small span {
	display: flex;
	align-items: center;
	gap: 4px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.project-hero small {
	gap: 16px;
}
.project-hero b {
	color: var(--figma-accent);
	font-weight: 500;
}
.project-layout {
	display: grid;
	grid-template-columns: minmax(0, 1fr) 240px;
	align-items: start;
	gap: 16px;
	margin-top: 16px;
}
.project-layout > * {
	min-width: 0;
	padding: 20px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
	font-size: calc(13px * var(--ui-text, 1));
	line-height: 1.6;
}
h2 {
	margin: 0 0 12px;
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 500;
}
h3 {
	margin: 16px 0 8px;
	color: var(--figma-muted);
	font-size: calc(12px * var(--ui-text, 1));
	font-weight: 400;
}
.project-chips {
	display: flex;
	flex-wrap: wrap;
	gap: 4px;
	margin: 0;
}
.project-chips > * {
	padding: 2px 8px;
	border: 0;
	border-radius: calc(8px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text-soft);
	font: inherit;
	font-size: calc(11px * var(--ui-text, 1));
}
.project-chips button {
	background: none;
	color: var(--figma-accent);
	cursor: pointer;
}
aside ul {
	margin: 0;
	padding: 0;
	list-style: none;
}
aside li {
	display: grid;
	grid-template-columns: minmax(0, 1fr) auto;
	gap: 0 8px;
	padding: 8px 0;
	border-top: calc(1px * var(--ui-line, 1)) solid var(--figma-border);
	font-size: calc(11px * var(--ui-text, 1));
}
aside li > :is(strong, span) {
	overflow: hidden;
	font-weight: 500;
	text-overflow: ellipsis;
	white-space: nowrap;
}
aside li span {
	grid-column: 1 / -1;
	color: var(--figma-muted);
	font-weight: 400;
}
aside li small {
	color: var(--figma-muted);
}
aside li small.beta,
aside li small.alpha {
	color: #e0a458;
}
@media (max-width: 1100px) {
	.project-layout {
		grid-template-columns: 1fr;
	}
}
</style>
