<script setup lang="ts">
import { ref } from 'vue'

type Question = { title: string; text: string; action: string; danger?: boolean }
const dialog = ref<HTMLDialogElement | null>(null)
const question = ref<Question | null>(null)
const id = `confirm-${Math.random().toString(36).slice(2, 9)}`
let answer: ((confirmed: boolean) => void) | undefined

/** Resolves to true only when the player presses the named action. */
function ask(next: Question): Promise<boolean> {
	finish(false)
	question.value = next
	dialog.value?.showModal()
	return new Promise((resolve) => (answer = resolve))
}
function finish(confirmed: boolean) {
	answer?.(confirmed)
	answer = undefined
	if (dialog.value?.open) dialog.value.close()
}
defineExpose({ ask })
</script>

<template>
	<dialog ref="dialog" class="modal" :aria-labelledby="id" @close="finish(false)">
		<template v-if="question">
			<h2 :id="id">{{ question.title }}</h2>
			<p class="modal-intro">{{ question.text }}</p>
			<div class="dialog-actions">
				<button class="button subtle" @click="finish(false)">Отмена</button
				><button
					class="button"
					:class="question.danger ? 'danger' : 'primary'"
					@click="finish(true)"
				>
					{{ question.action }}
				</button>
			</div>
		</template>
	</dialog>
</template>
