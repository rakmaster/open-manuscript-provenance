import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'

const read = name => readFileSync(new URL(name, import.meta.url))
const hash = bytes => createHash('sha256').update(bytes).digest('base64url')
// H1 uses fixed ASCII keys, ASCII string values and safe integers only.
const canonical = obj => JSON.stringify(obj, (_, v) =>
  v && typeof v === 'object' && !Array.isArray(v)
    ? Object.fromEntries(Object.keys(v).sort().map(k => [k, v[k]])) : v)
function fields(obj, names) {
  assert.deepEqual(Object.keys(obj).sort(), names.split(' ').sort())
}
function binary(s, n) {
  assert.equal(typeof s, 'string')
  const b = Buffer.from(s, 'base64url')
  assert.equal(b.length, n)
  assert.equal(b.toString('base64url'), s)
}
const count = n => assert.ok(Number.isSafeInteger(n) && n >= 0, 'invalid count')
const insertion = 'typed pasted imported dictated correction generated copied unknown'.split(' ')

function validate(h) {
  fields(h, 'version project history export_hash head revisions')
  assert.equal(h.version, 'omp-history/1')
  binary(h.project, 16)
  binary(h.history, 16)
  binary(h.export_hash, 32)
  assert.ok(Array.isArray(h.revisions))
  const seen = new Map()
  const totals = new Map()
  let gaps = 0
  for (const r of h.revisions) {
    fields(r, 'id parents events length')
    binary(r.id, 16)
    count(r.length)
    assert.ok(!seen.has(r.id), 'duplicate revision')
    const {parents, events} = r
    assert.ok(Array.isArray(parents) && Array.isArray(events))
    assert.ok(parents.length <= 2 && new Set(parents).size === parents.length)
    for (const p of parents) assert.ok(seen.has(p), 'missing or later parent')
    assert.equal(parents.length === 0, seen.size === 0, 'root')
    assert.equal(events.length === 0, parents.length === 0)
    let length = parents.length ? seen.get(parents[0]).length : r.length
    for (const e of events) {
      fields(e, 'kind added removed')
      const {kind, added, removed} = e
      assert.equal(kind === 'merge', parents.length === 2, 'merge arity')
      if (kind === 'gap' || kind === 'merge') assert.equal(events.length, 1)
      if (kind === 'gap') {
        assert.equal(added, null)
        assert.equal(removed, null)
        gaps++
        length = r.length
        continue
      }
      count(added)
      count(removed)
      if (insertion.includes(kind)) assert.ok(added > 0)
      else if (kind === 'deleted') assert.ok(!added && removed > 0)
      else if (kind === 'moved') assert.ok(added > 0 && added === removed)
      else if (kind === 'restored') assert.ok(added || removed)
      else if (kind === 'structure') assert.ok(!added && !removed)
      else assert.equal(kind, 'merge')
      assert.ok(removed <= length, 'underflow')
      length = length - removed + added
      count(length)
      const t = totals.get(kind) ?? {added: 0n, removed: 0n}
      t.added += BigInt(added)
      t.removed += BigInt(removed)
      totals.set(kind, t)
    }
    assert.equal(length, r.length, 'length mismatch')
    seen.set(r.id, r)
  }
  assert.ok(seen.has(h.head))
  const reachable = new Set([h.head])
  for (const id of reachable) for (const p of seen.get(id).parents) reachable.add(p)
  assert.equal(reachable.size, seen.size, 'unrelated branch')
  return {gaps, totals}
}

// Precondition in a real verifier: both openings passed SPEC §5.
function bind(bytes, file, [draft, exp]) {
  const h = JSON.parse(bytes)
  assert.ok(bytes.equals(Buffer.from(canonical(h))), 'noncanonical')
  assert.equal(draft.kind, 'draft')
  assert.equal(exp.kind, 'export')
  assert.equal(draft.seq + 1, exp.seq, 'intervening receipt')
  for (const o of [draft, exp]) {
    assert.equal(o.project, h.project)
    assert.equal(o.stats, null)
  }
  assert.equal(hash(bytes), draft.file_hash, 'draft digest')
  assert.equal(hash(file), exp.file_hash, 'export digest')
  assert.equal(h.export_hash, exp.file_hash, 'wrong export')
  return validate(h)
}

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
