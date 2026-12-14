import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { bind, canonical, validate } from './model.mjs'

const read = name => readFileSync(new URL(name, import.meta.url))
const bytes = read('history.json')
const h = JSON.parse(bytes)
const file = read('export.txt')
const pair = JSON.parse(read('openings.json'))
const result = bind(bytes, file, pair)
assert.equal(result.totals.get('deleted').removed, 2n)
assert.equal(result.totals.get('merge').removed, 2n)
assert.equal(result.gaps, 0)
function change(fn) {
  const copy = structuredClone(h)
  fn(...copy.revisions)
  return copy
}
const gap = change((_, a) => { a.events = [{kind:'gap', added:null, removed:null}] })
assert.equal(validate(gap).gaps, 1)
assert.equal(validate(change((_, a) => { a.events[0].kind = 'unknown' })).gaps, 0)
const replacement = change((_, a) => {
  a.events = [{kind:'typed', added:4, removed:1}, {kind:'moved', added:3, removed:3},
    {kind:'restored', added:2, removed:2}]
})
assert.equal(validate(replacement).totals.get('typed').removed, 1n)
assert.throws(() => validate(change((root,a) => { a.id = root.id })), /duplicate revision/)
assert.throws(() => validate(change((_,a,b) => { a.parents = [b.id] })), /later parent/)
assert.throws(() => validate({...h, head:h.revisions[1].id}), /unrelated branch/)
assert.throws(() => validate(change((_,a) => { a.events[0].removed = 11 })), /underflow/)
assert.throws(() => validate(change((_,a) => { a.length++ })), /length mismatch/)
assert.throws(() => validate(change((a,b,c,d) => { d.events[0].kind = 'deleted' })), /merge arity/)
assert.throws(() => bind(Buffer.from(canonical(gap)), file, pair), /draft digest/)
assert.throws(() => bind(bytes, file.subarray(1), pair), /export digest/)
assert.throws(() => bind(bytes, file, [pair[0], {...pair[1], seq:3}]), /intervening receipt/)
assert.throws(() => bind(Buffer.concat([bytes, Buffer.from('\n')]), file, pair), /noncanonical/)
console.log('H1 local checks passed. Four valid histories and ten rejected mutations. No signature verification.')
