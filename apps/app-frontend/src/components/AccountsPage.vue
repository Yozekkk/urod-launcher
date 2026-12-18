<script setup lang="ts">
import type { Account, Skin } from '../models'
import { vTooltip } from '../tooltip'
import AppIcon from './AppIcon.vue'

defineProps<{
	accounts: Account[]
	skins: Record<string, Skin | undefined>
	skinLoading: Record<string, boolean | undefined>
	accountType: (account: Account) => string
	busy: boolean
	online: boolean
	authenticating: boolean
	/** Set while the Microsoft sign-in runs. */
	authStage: string | null
}>()
const emit = defineEmits<{
	open: [account: Account]
	activate: [account: Account]
	skins: [account: Account]
	statistics: [account: Account]
	offline: []
	microsoft: []
	ely: []
	cancel: []
}>()
</script>

<template>
	<section class="accounts-view">
		<header>
			<h1>
				Аккаунты<small>{{ accounts.length }}</small>
			</h1>
			<button class="accounts-add" :disabled="busy || authenticating" @click="emit('offline')">
				<AppIcon name="plus" :size="14" />Офлайн аккаунт
			</button>
		</header>

		<Transition name="accounts-auth">
			<div v-if="authStage" class="accounts-progress" role="status">
				<span class="spinner" />
				<div>
					<strong>{{
						authStage === 'minecraft'
							? 'Проверяем профиль Minecraft…'
							: 'Ожидаем вход через Microsoft…'
					}}</strong>
					<p>
						{{
							authStage === 'minecraft'
								? 'Вход завершён. Проверяем игровой профиль и сохраняем аккаунт…'
								: 'Заверши авторизацию в открывшемся браузере. Пароль остаётся у Microsoft.'
						}}
					</p>
				</div>
				<button :disabled="authStage === 'minecraft'" @click="emit('cancel')">Отменить</button>
			</div>
		</Transition>

		<TransitionGroup v-if="accounts.length" name="accounts-row" tag="ul" class="accounts-list">
			<li v-for="account in accounts" :key="account.uuid" :class="{ active: account.active }">
				<button
					class="accounts-open"
					:aria-label="`Открыть профиль ${account.nickname}`"
					@click="emit('open', account)"
				/>
				<span class="accounts-head" :class="{ loading: skinLoading[account.uuid] }">
					<img v-if="skins[account.uuid]?.head" :src="skins[account.uuid]?.head || ''" alt="" />
					<AppIcon v-else name="accounts" :size="20" />
				</span>
				<span class="accounts-copy">
					<strong>{{ account.nickname }}</strong>
					<small
						>{{ accountType(account)
						}}{{
							skins[account.uuid]?.status === 'network_error' ? ' · скин недоступен' : ''
						}}</small
					>
				</span>
				<span class="accounts-actions">
					<span v-if="account.active" class="accounts-active">Активный</span>
					<button v-else :disabled="busy" @click="emit('activate', account)">
						Сделать активным
					</button>
					<button v-if="account.kind === 'microsoft'" @click="emit('skins', account)">Скины</button>
					<button @click="emit('statistics', account)">Статистика</button>
					<button
						v-tooltip="'Профиль и управление'"
						class="icon"
						:aria-label="`Управление аккаунтом ${account.nickname}`"
						@click="emit('open', account)"
					>
						<AppIcon name="settings" :size="15" />
					</button>
				</span>
			</li>
		</TransitionGroup>
		<div v-else class="accounts-empty">
			<AppIcon name="accounts" :size="26" />
			<h2>Аккаунтов пока нет</h2>
			<p>Войдите через Microsoft или создайте офлайн аккаунт: для него нужен только никнейм.</p>
		</div>

		<h2 class="accounts-subtitle">Добавить аккаунт</h2>
		<div class="accounts-providers">
			<button :disabled="authenticating || busy || !online" @click="emit('microsoft')">
				<span class="microsoft-mark" aria-hidden="true"><i /><i /><i /><i /></span>
				<span><strong>Microsoft</strong><small>Лицензионный Minecraft, скины и плащи</small></span>
				<AppIcon name="arrow" :size="16" />
			</button>
			<button :disabled="authenticating || busy || !online" @click="emit('ely')">
				<AppIcon name="shield" :size="20" />
				<span><strong>Ely.by</strong><small>Профиль и скины системы Ely.by</small></span>
				<AppIcon name="arrow" :size="16" />
			</button>
		</div>
		<p class="accounts-note">
			{{
				online
					? 'Аккаунты хранятся на этом устройстве. Офлайн профиль не подтверждает владение Minecraft.'
					: 'Нет подключения к интернету: вход через Microsoft и Ely.by недоступен.'
			}}
		</p>
	</section>
</template>

<style scoped>
.accounts-view {
	padding: 31px 35px 36px 38px;
}
header {
	display: flex;
	align-items: center;
	justify-content: space-between;
	margin-bottom: 22px;
}
h1 {
	margin: 0;
	font-size: calc(20px * var(--ui-text, 1));
	font-weight: 500;
	line-height: 26px;
}
h1 small {
	margin-left: 9px;
	color: var(--figma-muted);
	font-size: calc(13px * var(--ui-text, 1));
	font-weight: 400;
}
.accounts-add {
	display: flex;
	align-items: center;
	gap: 8px;
	height: 28px;
	padding: 0 14px;
	border: 0;
	border-radius: calc(10px * var(--ui-round, 1));
	background: var(--figma-accent);
	color: #fff;
	font-size: calc(11px * var(--ui-text, 1));
	cursor: pointer;
	transition: background-color var(--motion-base);
}
.accounts-add:hover:not(:disabled) {
	background: var(--tone-accent-hover);
}
button:disabled {
	cursor: not-allowed;
	opacity: 0.55;
}
.accounts-list {
	position: relative;
	display: grid;
	gap: 10px;
	margin: 0;
	padding: 0;
	list-style: none;
}
.accounts-list li {
	position: relative;
	display: flex;
	align-items: center;
	gap: 14px;
	min-height: 70px;
	padding: 11px 14px;
	border: 1.5px solid transparent;
	border-radius: calc(16px * var(--ui-round, 1));
	background: var(--figma-control);
	transition:
		border-color var(--motion-base),
		background-color var(--motion-base);
}
.accounts-list li:hover {
	background: var(--tone-raised);
}
.accounts-list li.active {
	border-color: color-mix(in srgb, var(--figma-accent) 70%, transparent);
}
.accounts-open {
	position: absolute;
	inset: 0;
	border: 0;
	border-radius: calc(15px * var(--ui-round, 1));
	background: transparent;
	cursor: pointer;
}
.accounts-head {
	display: grid;
	place-items: center;
	flex: 0 0 44px;
	height: 44px;
	border-radius: calc(11px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-muted);
	overflow: hidden;
	pointer-events: none;
}
.accounts-head.loading {
	animation: skeleton-pulse 2.7s ease-in-out infinite;
}
.accounts-head img {
	width: 100%;
	height: 100%;
	image-rendering: pixelated;
}
.accounts-copy {
	flex: 1;
	min-width: 0;
	pointer-events: none;
}
.accounts-copy :is(strong, small) {
	display: block;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}
.accounts-copy strong {
	font-size: calc(15px * var(--ui-text, 1));
	font-weight: 500;
}
.accounts-list li.active .accounts-copy strong {
	color: var(--figma-accent);
}
.accounts-copy small {
	margin-top: 3px;
	color: var(--figma-muted);
	font-size: calc(11px * var(--ui-text, 1));
}
.accounts-actions {
	position: relative;
	display: flex;
	align-items: center;
	gap: 7px;
}
.accounts-actions button,
.accounts-progress button {
	height: 28px;
	padding: 0 12px;
	border: 0;
	border-radius: calc(9px * var(--ui-round, 1));
	background: var(--figma-border);
	color: var(--figma-text-soft);
	font-size: calc(11px * var(--ui-text, 1));
	cursor: pointer;
	transition:
		background-color var(--motion-base),
		transform var(--motion-base);
}
.accounts-actions button:hover:not(:disabled),
.accounts-progress button:hover:not(:disabled) {
	background: var(--tone-hover);
}
.accounts-actions button:active:not(:disabled) {
	transform: scale(0.97);
}
.accounts-actions button.icon {
	display: grid;
	place-items: center;
	width: 28px;
	padding: 0;
}
.accounts-active {
	padding: 4px 10px;
	border-radius: calc(8px * var(--ui-round, 1));
	background: color-mix(in srgb, var(--figma-accent) 22%, transparent);
	color: var(--tone-danger);
	font-size: calc(10px * var(--ui-text, 1));
}
.accounts-subtitle {
	margin: 28px 0 12px;
	font-size: calc(15px * var(--ui-text, 1));
	font-weight: 500;
}
.accounts-providers {
	display: grid;
	grid-template-columns: repeat(2, minmax(0, 1fr));
	gap: 10px;
}
.accounts-providers > button {
	display: flex;
	align-items: center;
	gap: 14px;
	min-height: 64px;
	padding: 10px 16px;
	border: calc(1.5px * var(--ui-line, 1)) solid var(--figma-border);
	border-radius: calc(16px * var(--ui-round, 1));
	background: transparent;
	color: var(--figma-text);
	text-align: left;
	cursor: pointer;
	transition:
		border-color var(--motion-base),
		background-color var(--motion-base);
}
.accounts-providers > button:hover:not(:disabled) {
	border-color: var(--figma-accent);
	background: var(--figma-control);
}
.accounts-providers > button > span:not(.microsoft-mark) {
	flex: 1;
	min-width: 0;
}
.accounts-providers strong {
	display: block;
	font-size: calc(14px * var(--ui-text, 1));
	font-weight: 500;
}
.accounts-providers small {
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
}
.accounts-note {
	margin: 18px 0 0;
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
}
.accounts-progress {
	display: flex;
	align-items: center;
	gap: 14px;
	margin-bottom: 14px;
	padding: 13px 16px;
	border-radius: calc(16px * var(--ui-round, 1));
	background: color-mix(in srgb, var(--figma-accent) 14%, var(--figma-control));
	font-size: calc(12px * var(--ui-text, 1));
}
.accounts-progress > div {
	flex: 1;
}
.accounts-progress p {
	margin: 3px 0 0;
	color: var(--figma-muted);
	font-size: calc(10px * var(--ui-text, 1));
}
.accounts-empty {
	display: flex;
	flex-direction: column;
	align-items: center;
	padding: 44px 20px;
	border-radius: calc(20px * var(--ui-round, 1));
	background: var(--figma-control);
	color: var(--figma-muted);
	text-align: center;
}
.accounts-empty h2 {
	margin: 12px 0 6px;
	color: var(--figma-text);
	font-size: calc(16px * var(--ui-text, 1));
	font-weight: 500;
}
.accounts-empty p {
	max-width: 330px;
	margin: 0;
	font-size: calc(11px * var(--ui-text, 1));
	line-height: 1.5;
}
.accounts-auth-enter-active,
.accounts-auth-leave-active,
.accounts-row-enter-active,
.accounts-row-leave-active,
.accounts-row-move {
	transition:
		opacity var(--motion-base),
		transform var(--motion-slow) var(--ease-out-expo);
}
.accounts-auth-enter-from,
.accounts-auth-leave-to,
.accounts-row-enter-from,
.accounts-row-leave-to {
	opacity: 0;
	transform: translateY(-8px);
}
.accounts-row-leave-active {
	position: absolute;
	width: 100%;
}
@media (max-width: 1000px) {
	.accounts-list li {
		flex-wrap: wrap;
	}
	.accounts-actions {
		width: 100%;
		flex-wrap: wrap;
	}
}
@media (max-width: 700px) {
	.accounts-providers {
		grid-template-columns: 1fr;
	}
}
</style>
