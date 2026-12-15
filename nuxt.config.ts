export default defineNuxtConfig({
  compatibilityDate: '2026-12-01',
  modules: ['@nuxt/ui', '@nuxt/content'],
  devtools: { enabled: false },
  ui: { fonts: false, colorMode: false, prose: false },
  content: { experimental: { sqliteConnector: 'native' } },
  css: ['~/assets/site.css'],
  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      link: [{ rel: 'icon', href: '/mark.svg' }],
      meta: [{ name: 'theme-color', content: '#faf9f5' }],
    },
  },
  dir: { public: 'static' },
  nitro: {
    preset: 'static',
    output: { publicDir: '{{ rootDir }}/public' },
    prerender: { crawlLinks: true, failOnError: true },
  },
})
