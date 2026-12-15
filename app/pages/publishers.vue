<script setup lang="ts">
useSeoMeta({
  title: 'For publishers',
  description: 'How to review an OMP submission, understand evidence levels and interpret gaps.',
})
const levels = [
  [
    'E1',
    'Witnessed export',
    'The exact file matches a signed commitment. The verifier checked the chain against your witness policy.',
  ],
  [
    'E2',
    'Independently timed export',
    'E1, plus an independent timestamp establishes that the signed export receipt existed by a particular time.',
  ],
  [
    'E3',
    'Timed export and history',
    'E2, plus a verified history snapshot with its own direct timestamp. Individual revisions can still have unverified dates.',
  ],
]
</script>
<template>
  <article class="wrap copy guide">
    <p class="eyebrow">For publishers</p>
    <h1>Review a submission</h1>
    <p class="lead">
      Start with the exact manuscript file. A screenshot or an exported report alone can’t establish a
      match.
    </p>
    <h2>What to request</h2>
    <ol>
      <li>
        Choose the witnesses, timestamp authorities and evidence requirements your publication accepts
        before reviewing a submission.
      </li>
      <li>
        Ask for the original export and its evidence package. Request the history or earlier snapshots
        only when your policy needs them.
      </li>
      <li>
        Run the <NuxtLink to="/developers">offline verifier</NuxtLink> with your own trust settings.
        Review missing evidence and warning messages alongside the result.
      </li>
    </ol>
    <h2>Read the evidence level</h2>
    <div v-for="[level, title, detail] in levels" :key="level" class="level">
      <b>{{ level }}</b>
      <div>
        <h3>{{ title }}</h3>
        <p>{{ detail }}</p>
      </div>
    </div>
    <p>
      A file without a verified match receives no level. Missing evidence can have many explanations,
      including a writer’s choice to keep earlier drafts private.
    </p>
    <h2>Compare earlier snapshots</h2>
    <p>
      The <NuxtLink to="/specification/l1">L1 profile</NuxtLink> checks whether earlier records connect
      to the final submission and whether their timestamps are independently separated. It is assessed
      separately from E1–E3.
    </p>
    <blockquote>
      Even a complete set of receipts cannot prove human authorship, originality, or the absence of AI.
      Discuss writing practices directly with the author.
    </blockquote>
    <NuxtLink class="more" to="/specification/p1"
      >Read the publisher reporting profile <UIcon name="i-lucide-arrow-right"
    /></NuxtLink>
  </article>
</template>
