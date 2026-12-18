<template>
	<div class="instance-grid" role="status" aria-label="Загружаем библиотеку">
		<div v-for="index in 5" :key="index" class="instance-card skeleton-card" aria-hidden="true">
			<span class="instance-cover" /><i /><i />
		</div>
	</div>
</template>
