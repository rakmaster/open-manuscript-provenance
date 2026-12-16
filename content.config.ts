import { defineCollection, defineContentConfig } from '@nuxt/content'
import { fileURLToPath } from 'node:url'

export default defineContentConfig({
  collections: {
    drafts: defineCollection({
      type: 'page',
      source: {
        cwd: fileURLToPath(new URL('.', import.meta.url)),
        include:
          '{SPEC,HISTORY,ACTIVITY,TRUST,REPORT,LONGITUDINAL,APPLICATION,IMPLEMENTATION-POLICY,PATENT-POLICY,CONTRIBUTING}.md',
        prefix: '/',
      },
    }),
  },
})
