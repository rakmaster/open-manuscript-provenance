import assert from 'node:assert/strict'
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join, dirname } from 'node:path'

// Check the exact Build Output API package consumed by Vercel.
const output = '.vercel/output'
const config = JSON.parse(readFileSync(join(output, 'config.json'), 'utf8'))
assert.equal(config.version, 3, 'expected Vercel Build Output API v3')
const root = join(output, 'static')
for (const file of ['index.html', '404.html', 'mark.svg', '_nuxt']) {
  assert.ok(existsSync(join(root, file)), 'missing deployment artifact ' + file)
}
const pages = readdirSync(root, { recursive: true }).filter((path) => path.endsWith('index.html'))
const required = [
  '.',
  'specification',
  'publishers',
  'developers',
  'about',
  ...['h1', 's1', 't1', 'l1', 'p1', 'a1'].map((code) => 'specification/' + code),
  ...['implementation', 'contributing', 'patents'].map((name) => 'about/' + name),
]
const html = new Map(pages.map((path) => [dirname(path), readFileSync(join(root, path), 'utf8')]))
for (const page of required) assert.ok(html.has(page), 'missing page ' + page)
let checked = 0
for (const [path, source] of html) {
  assert.equal(source.match(/<h1[ >]/g)?.length, 1, path + ' should have a single heading')
  assert.match(source, /<title>[^<]+<\/title>/)
  for (const [, href] of source.matchAll(/<a\s[^>]*?href="([^"]+)"/g)) {
    if (href.startsWith('https://')) {
      const local = href.match(
        /^https:\/\/github.com\/rakmaster\/open-manuscript-provenance\/(?:tree|blob)\/main\/(.*)$/,
      )
      if (local) assert.ok(existsSync(local[1]), 'missing repository target ' + href)
      continue
    }
    const [base, anchor] = href.split('#')
    const target = base ? dirname(join('.', base, 'index.html')) : path
    assert.ok(html.has(target), path + ' links to missing ' + href)
    if (anchor)
      assert.ok(html.get(target).includes('id="' + anchor + '"'), path + ' links to missing ' + href)
    checked++
  }
}
console.log(html.size + ' pages and ' + checked + ' internal links checked')
