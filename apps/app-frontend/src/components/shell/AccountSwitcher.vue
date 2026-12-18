<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue'
import AppIcon from '../AppIcon.vue'
import type { Account, Skin } from '../../models'

const props = defineProps<{
	accounts: Account[]
	activeAccount: Account | null | undefined
	skins: Record<string, Skin | undefined>
}>()
const emit = defineEmits<{ activate: [account: Account]; manage: [] }>()
const open = ref(false)
const root = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const kinds: Record<string, string> = {
	microsoft: 'Аккаунт Microsoft',
	ely_by: 'Аккаунт Ely.by',
	offline: 'Офлайн аккаунт',
}
async function toggle() {
	open.value = !open.value
	if (!open.value) return
	await nextTick()
	root.value?.querySelector<HTMLElement>('.account-menu button')?.focus({ preventScroll: true })
}
function close(restore = false) {
	open.value = false
	if (restore) trigger.value?.focus({ preventScroll: true })
}
function choose(account: Account) {
	close(true)
	if (account.uuid !== props.activeAccount?.uuid) emit('activate', account)
}
function outside(event: Event) {
	if (open.value && !root.value?.contains(event.target as Node)) close()
}
onMounted(() => document.addEventListener('pointerdown', outside, true))
onUnmounted(() => document.removeEventListener('pointerdown', outside, true))
</script>

<template>
	<div ref="root" class="account-switch" @keydown.esc.stop="close(true)">
		<button
			ref="trigger"
			class="header-account"
			aria-label="Переключить аккаунт"
			aria-haspopup="true"
			:aria-expanded="open"
			@click="toggle"
		>
			<span class="account-avatar">
				<img
					v-if="activeAccount && skins[activeAccount.uuid]?.head"
					:src="skins[activeAccount.uuid]?.head || ''"
					alt=""
				/>
				<AppIcon v-else name="accounts" :size="22" />
			</span>
			<span class="header-account-copy">
				<strong>{{ activeAccount?.nickname || 'Войти' }}</strong>
				<small>{{ activeAccount ? kinds[activeAccount.kind] : 'Добавьте аккаунт' }}</small>
			</span>
		</button>
		<Transition name="floating">
			<div v-if="open" class="floating-panel account-menu" role="group" aria-label="Аккаунты">
				<button
					v-for="account in accounts"
					:key="account.uuid"
					class="account-option"
					:class="{ active: account.active }"
					:aria-pressed="account.active"
					@click="choose(account)"
				>
					<span class="account-avatar small">
						<img v-if="skins[account.uuid]?.head" :src="skins[account.uuid]?.head || ''" alt="" />
						<AppIcon v-else name="accounts" :size="16" />
					</span>
					<span
						><strong>{{ account.nickname }}</strong
						><small>{{ kinds[account.kind] }}</small></span
					>
					<AppIcon v-if="account.active" name="check" :size="16" />
				</button>
				<p v-if="!accounts.length">Добавьте профиль, чтобы начать играть.</p>
				<hr />
				<button
					class="account-manage"
					@click="
						() => {
							close()
							emit('manage')
						}
					"
				>
					<AppIcon name="settings" :size="16" />Управление аккаунтами
				</button>
			</div>
		</Transition>
	</div>
</template>
