<script setup lang="ts">
useSeoMeta({
  description:
    'A proposed open standard for checking manuscript history while keeping private drafts with the writer.',
})
const steps = [
  [
    'i-lucide-pen-line',
    'Record a draft',
    'A writing app creates a digital fingerprint of a draft. The manuscript stays with the writer.',
  ],
  [
    'i-lucide-stamp',
    'Witness a checkpoint',
    'A witness signs a receipt for that fingerprint. An independent timestamp shows the receipt existed by a certain time.',
  ],
  [
    'i-lucide-file-check-2',
    'Verify a submission',
    'The publisher checks the submitted file against signed receipts and reviews the history the writer chose to share.',
  ],
]
</script>

<template>
  <div>
    <section class="wrap hero">
      <div>
        <p class="eyebrow"><span class="dot" /> Discussion draft 0.1</p>
        <h1>Open Manuscript<br /><em>Provenance</em></h1>
        <p class="lead">
          A proposed open standard for verifying the history of a manuscript while keeping private drafts in the
          hands of the author.
        </p>
        <div class="actions">
          <UButton to="/specification" class="primary" trailing-icon="i-lucide-arrow-right"
            >Read the specification</UButton
          >
          <a class="how" href="#how">How it works <UIcon name="i-lucide-arrow-down" /></a>
        </div>
      </div>
      <Manuscript />
    </section>
    <section id="how" class="tint">
      <div class="wrap block-pad">
        <h2>How it works</h2>
        <div class="steps">
          <div v-for="([icon, title, text], i) in steps" :key="title">
            <div class="step-head">
              <UIcon :name="icon!" /><span>0{{ i + 1 }}</span>
            </div>
            <h3>{{ title }}</h3>
            <p>{{ text }}</p>
          </div>
        </div>
      </div>
    </section>
    <section class="wrap block-pad split">
      <div>
        <p class="eyebrow">Scope of the evidence</p>
        <h2>What can a publisher learn?</h2>
      </div>
      <div>
        <p>
          Receipts can link a submission to earlier records. They cannot establish who wrote the words,
          how long the writing took, or whether the author used AI.
        </p>
        <NuxtLink class="more" to="/publishers"
          >Explore the publisher guide <UIcon name="i-lucide-arrow-right"
        /></NuxtLink>
      </div>
    </section>
    <section class="wrap block-pad split ruled">
      <div>
        <p class="eyebrow">Discussion draft 0.1</p>
        <h2>The standard</h2>
        <p>
          Start with the core format. Five optional profiles cover the evidence a publisher can request.
        </p>
      </div>
      <div>
        <NuxtLink v-for="d in drafts" :key="d.path" :to="d.path" class="row"
          ><span>{{ d.code }}</span
          >{{ d.name }}<UIcon name="i-lucide-arrow-up-right"
        /></NuxtLink>
      </div>
    </section>
  </div>
</template>
