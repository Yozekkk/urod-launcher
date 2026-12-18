<!--
	Adapted from Modrinth App: packages/ui/src/components/nav/NotificationPanel.vue
	https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
	Copyright Rinth, Inc. and contributors. SPDX-License-Identifier: GPL-3.0-only
	Modified for UrodLauncher in December 2026: local queue, own styles, polite/assertive roles.
-->
<script setup lang="ts">
import AppIcon from '../AppIcon.vue'
import { notifications } from '../../notifications'
</script>
<template>
	<TransitionGroup name="toasts" tag="div" class="toast-stack" aria-label="Уведомления">
		<div
			v-for="item in notifications.items"
			:key="item.id"
			class="toast-card"
			:class="item.type"
			:role="item.type === 'error' ? 'alert' : 'status'"
			@pointerenter="notifications.pause(item.id)"
			@pointerleave="notifications.resume(item.id)"
		>
			<span class="toast-icon"
				><AppIcon :name="item.type === 'success' ? 'check' : 'info'" :size="17"
			/></span>
			<div>
				<strong v-if="item.title">{{ item.title }}</strong>
				<p v-if="item.text">{{ item.text }}</p>
			</div>
			<small v-if="item.count > 1">×{{ item.count }}</small>
			<button
				class="icon-button"
				aria-label="Закрыть уведомление"
				@click="notifications.dismiss(item.id)"
			>
				<AppIcon name="close" :size="15" />
			</button>
		</div>
	</TransitionGroup>
</template>
