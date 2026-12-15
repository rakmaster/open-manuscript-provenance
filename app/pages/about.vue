<script setup lang="ts">
useSeoMeta({
  title: 'About',
  description: 'Learn about the goals, governance and licensing of Open Manuscript Provenance.',
})
</script>
<template>
  <article class="wrap copy guide">
    <p class="eyebrow">About the project</p>
    <h1>Why provenance?</h1>
    <p class="lead">
      Authors often have years of drafts. Sharing them all can expose private notes, discarded ideas and
      unfinished work.
    </p>
    <p>
      Open Manuscript Provenance proposes a way to keep a portable record of a manuscript as it develops.
      A writer can share selected evidence, and a publisher can check it locally without sending the
      manuscript to a verification service.
    </p>
    <h2>What OMP can establish</h2>
    <p>
      OMP checks evidence about files, signed receipts and disclosed histories. An author can prepare
      multiple drafts in advance or simulate writing events. No evidence level certifies that a human
      wrote a manuscript.
    </p>
    <h2>Who maintains OMP?</h2>
    <p>
      The creator of OMP also created Wordmill and currently maintains the specification.
      Anyone can implement OMP, and publishers decide which witnesses to trust.
    </p>
    <p>
      The long-term goal is to transfer responsibility for maintaining the specification and
      approving future revisions to an independent consortium.
    </p>
    <h2>Participate in the draft</h2>
    <p>
      Version 0.1 is a discussion draft. The project welcomes independent review, interoperability
      examples and questions. Read the
      <NuxtLink to="/about/contributing">contribution guidelines</NuxtLink> before
      <a :href="repo + '/issues'">opening an issue</a>. Keep real manuscripts and private records out of
      public discussions.
    </p>
    <h2>Licensing</h2>
    <p>
      The specification uses CC BY 4.0. Code and test fixtures use Apache 2.0. Anyone can implement OMP
      without membership or registration.
    </p>
    <NuxtLink class="more" to="/about/implementation"
      >Review the licensing terms <UIcon name="i-lucide-arrow-right"
    /></NuxtLink>
  </article>
</template>
