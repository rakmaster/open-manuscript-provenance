<script setup lang="ts">
defineProps<{ href: string }>()
</script>
<template>
  <NuxtLink :to="documentLink(href)"><slot /></NuxtLink>
</template>
