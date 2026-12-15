<script setup lang="ts">
useSeoMeta({
  title: 'Developers',
  description: 'Run the OMP test vectors and the offline Rust reference verifier.',
})
</script>
<template>
  <article class="wrap copy guide">
    <p class="eyebrow">Developers</p>
    <h1>Implement OMP</h1>
    <p class="lead">
      Build a writing client, witness service, or independent verifier. Commercial and open-source
      implementations are welcome.
    </p>
    <h2>Check the example</h2>
    <p>
      Use Node.js 22 or later to verify the fictional test package. The example needs no npm
      dependencies.
    </p>
    <pre><code>git clone https://github.com/rakmaster/open-manuscript-provenance.git
cd open-manuscript-provenance
node examples/check.mjs</code></pre>
    <h2>Run the Rust verifier</h2>
    <p>
      From the same checkout, use a current stable Rust toolchain and Cargo. This command checks the
      supplied export against the example witness keys.
    </p>
    <pre><code>cd reference
cargo build --locked
target/debug/omp-verify ../examples/evidence.json ../examples/export.txt --pins example-keys.json</code></pre>
    <blockquote>
      Use the bundled keys for testing only. Publishers must select their own trusted keys independently
      of the submitter.
    </blockquote>
    <p>
      For timestamp validation, install OpenSSL and follow the
      <a :href="repo + '/blob/main/reference/T1.md'">T1 setup guide</a>. See the
      <a :href="repo + '/tree/main/reference'">Rust reference implementation</a> for CLI options and
      reporting examples.
    </p>
    <h2>Choose your profiles</h2>
    <NuxtLink v-for="d in drafts" :key="d.path" :to="d.path" class="row"
      ><span>{{ d.code }}</span>
      <div>
        {{ d.name }}
        <p>{{ d.detail }}</p>
      </div>
      <UIcon name="i-lucide-arrow-up-right"
    /></NuxtLink>
    <NuxtLink class="more" to="/about/implementation"
      >Read the implementation policy <UIcon name="i-lucide-arrow-right"
    /></NuxtLink>
  </article>
</template>
