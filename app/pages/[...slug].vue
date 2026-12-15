<script setup lang="ts">
const route = useRoute()
const page = [...drafts, ...policies].find((d) => d.path === route.path.replace(/\/$/, ''))
if (!page) throw createError({ statusCode: 404, statusMessage: 'Page not found' })
const { data: doc } = await useAsyncData(page.file, () =>
  queryCollection('drafts').where('stem', '=', page.file).first(),
)
if (!doc.value) throw createError({ statusCode: 404, statusMessage: 'Document not found' })
useSeoMeta({ title: page.name, description: doc.value.description })
</script>

<template>
  <div v-if="doc" class="wrap docs">
    <aside>
      <p class="eyebrow">Draft 0.1</p>
      <NuxtLink v-for="d in drafts" :key="d.path" :to="d.path"
        ><b>{{ d.code }}</b
        >{{ d.name }}</NuxtLink
      >
      <p class="eyebrow">Project</p>
      <NuxtLink v-for="d in policies" :key="d.path" :to="d.path">{{ d.name }}</NuxtLink>
    </aside>
    <article class="copy">
      <p class="eyebrow">{{ page.name }}</p>
      <ContentRenderer :value="doc" />
      <a class="more" :href="repo + '/blob/main/' + page.file + '.md'"
        >View source on GitHub <UIcon name="i-lucide-arrow-up-right"
      /></a>
    </article>
  </div>
</template>
