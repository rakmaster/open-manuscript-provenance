<script setup lang="ts">
const nav = [
  ['Overview', '/'],
  ['Specification', '/specification'],
  ['For publishers', '/publishers'],
  ['Developers', '/developers'],
  ['About', '/about'],
] as const
const route = useRoute()
const open = ref(false)
watch(
  () => route.fullPath,
  () => (open.value = false),
)
useHead({ titleTemplate: (title) => (title ? title + ' · OMP' : 'Open Manuscript Provenance') })
</script>

<template>
  <UApp>
    <a href="#main" class="skip">Skip to content</a>
    <header class="top" @keydown.esc="open = false">
      <div class="wrap bar">
        <NuxtLink to="/" class="brand" aria-label="OMP home"><img src="/mark.svg" alt="" />OMP</NuxtLink>
        <nav id="navigation" :class="{ open }" aria-label="Main">
          <NuxtLink
            v-for="[label, path] in nav"
            :key="path"
            :to="path"
            :class="{ current: route.path === path || route.path.startsWith(path + '/') }"
            @click="open = false"
            >{{ label }}</NuxtLink
          >
        </nav>
        <a :href="repo" class="github"
          ><UIcon name="i-simple-icons-github" /> GitHub <UIcon name="i-lucide-arrow-up-right"
        /></a>
        <UButton
          class="menu"
          variant="ghost"
          color="neutral"
          :aria-expanded="open"
          aria-controls="navigation"
          aria-label="Toggle navigation"
          :icon="open ? 'i-lucide-x' : 'i-lucide-menu'"
          @click="open = !open"
        />
      </div>
    </header>
    <main id="main"><NuxtPage /></main>
    <footer>
      <div class="wrap">
        <div>
          <NuxtLink to="/" class="brand"><img src="/mark.svg" alt="" />OMP</NuxtLink>
          <p>Open Manuscript Provenance</p>
        </div>
        <div>
          <b>Standard</b><NuxtLink to="/specification">Discussion draft 0.1</NuxtLink
          ><NuxtLink to="/publishers">Publisher guide</NuxtLink
          ><NuxtLink to="/developers">Developer guide</NuxtLink>
        </div>
        <div>
          <b>Project</b><NuxtLink to="/about">About OMP</NuxtLink
          ><NuxtLink v-for="p in policies" :key="p.path" :to="p.path">{{ p.name }}</NuxtLink>
        </div>
        <div>
          <b>Licenses</b><a :href="repo + '/blob/main/LICENSE-CC-BY-4.0'">Specification · CC BY 4.0</a
          ><a :href="repo + '/blob/main/LICENSE-APACHE-2.0'">Code · Apache 2.0</a>
        </div>
      </div>
    </footer>
  </UApp>
</template>
