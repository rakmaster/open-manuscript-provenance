// Fixed test vector only. No author-supplied trust decisions or network access.
import assert from 'node:assert/strict'
import { verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { bind, canonical, fields, hash, validate } from '../history/model.mjs'

const read = name => readFileSync(new URL(name, import.meta.url))
const pkg = JSON.parse(read('evidence.json'))
const pins = JSON.parse(read('pins.json'))
const key = {format:'jwk', key:{kty:'OKP', crv:'Ed25519', x:pins.keys[0].key}}
const input = (tag, v) => Buffer.from('omp/0.1/' + tag + '\0' + canonical(v))
assert.equal(pkg.version, '0.1')
assert.deepEqual(pkg.timestamps, [])
assert.equal(pkg.receipts.length, 6)
assert.equal(pkg.openings.length, 6)
let previous = null
for (const [i, receipt] of pkg.receipts.entries()) {
  const {body, sig} = receipt
  const opening = pkg.openings[i]
  assert.equal(body.version, pkg.version)
  assert.equal(body.issuer, pins.issuer)
  assert.equal(body.kid, pins.keys[0].kid)
  assert.equal(body.seq, i + 1)
  assert.equal(opening.seq, body.seq)
  assert.equal(body.project, pkg.openings[0].project)
  assert.equal(opening.project, body.project)
  assert.equal(body.previous, previous)
  assert.equal(body.commitment, hash(input('checkpoint', opening)))
  assert.ok(verify(null, input('body', body), key, Buffer.from(sig, 'base64url')))
  previous = hash(input('receipt', receipt))
}

function select(index) {
  fields(index, 'version package_hash exports')
  assert.equal(index.version, 'omp-longitudinal/1')
  assert.equal(index.package_hash, hash(canonical(pkg)))
  const qs = index.exports
  assert.ok(Array.isArray(qs) && qs.length >= 2)
  assert.equal(qs.at(-1), pkg.receipts.length)
  qs.forEach((q,i) => assert.ok(Number.isSafeInteger(q) && q >= (qs[i-1] ?? 0) + 2))
  return qs
}

function point(q, file) {
  const bytes = read(q + '.h1.json')
  const h = JSON.parse(bytes)
  const [draft, exp] = pkg.openings.slice(q-2, q)
  if (file !== undefined) bind(bytes, file, [draft, exp])
  else {
    assert.ok(q < pkg.receipts.length)
    assert.equal(bytes.toString(), canonical(h))
    assert.equal(draft.kind, 'draft')
    assert.equal(exp.kind, 'export')
    assert.equal(h.project, draft.project)
    assert.equal(draft.stats, null)
    assert.equal(exp.stats, null)
    assert.equal(hash(bytes), draft.file_hash)
    assert.equal(h.export_hash, exp.file_hash)
    validate(h)
  }
  return h
}

// H1 validation guarantees every record is reachable from the head.
function transition(a,b) {
  validate(a)
  validate(b)
  assert.equal(a.project, b.project)
  assert.equal(a.history, b.history)
  const records = new Map(b.revisions.map(r => [r.id, canonical(r)]))
  for (const r of a.revisions) assert.equal(records.get(r.id), canonical(r), 'lineage conflict')
  return b.revisions.length - a.revisions.length
}

// Synthetic inputs stand for verifier-local decisions, in integer time units.
function outcome(points, windows) {
  assert.equal(points.length, windows.length)
  let insufficient = new Set(points.map(h => h.export_hash)).size !== points.length
  for (let i = 1; i < points.length; i++) {
    if (!transition(points[i-1], points[i])) insufficient = true
    const a = windows[i-1], b = windows[i]
    if (Array.isArray(a) && Array.isArray(b) && a[1] >= b[0]) insufficient = true
  }
  if (insufficient || windows.includes(null)) return 'Not demonstrated'
  if (windows.includes('unresolved')) return 'Undetermined'
  assert.ok(windows.every(w => Array.isArray(w) && w[0] <= w[1]))
  return ['Demonstrated', windows.at(-1)[0] - windows[0][1]]
}

function compare(a,b) {
  const lines = bytes => new TextDecoder('utf-8', {fatal:true, ignoreBOM:true})
    .decode(bytes).match(/[^\n]*\n|[^\n]+$/g) ?? []
  try {
    const left = lines(a), right = lines(b), counts = new Map()
    for (const x of left) counts.set(x, (counts.get(x) ?? 0) + 1)
    let common = 0
    for (const x of right) if (counts.get(x)) {
      common++
      counts.set(x, counts.get(x) - 1)
    }
    return [left.length, right.length, common]
  } catch (e) {
    if (e instanceof TypeError) return 'not compared'
    throw e
  }
}

const index = JSON.parse(read('index.json'))
assert.equal(canonical(index), read('index.json').toString())
const files = new Map([[2,read('2.txt')],[6,read('6.txt')]])
const points = select(index).map(q => point(q, files.get(q)))
const [a,b,c] = points
assert.deepEqual([transition(a,b),transition(b,c)], [1,1])
assert.equal(outcome(points, [null,null,null]), 'Not demonstrated')
assert.deepEqual(compare(files.get(2),files.get(6)), [1,3,1])
assert.deepEqual(compare(Buffer.from('x\nx\nz'),Buffer.from('x\nz')), [3,2,2])
assert.deepEqual(compare(Buffer.from('\ufeffx\n'),Buffer.from('x\n')), [1,1,0])
assert.equal(compare(Buffer.of(255), Buffer.alloc(0)), 'not compared')
assert.throws(() => point(2, files.get(6)), /export digest/)
assert.throws(() => point(6))
assert.throws(() => select({...index,package_hash:hash('wrong')}))
for (const qs of [[6],[2,4],[4,2,6],[2,2,6],[2,5,6]])
  assert.throws(() => select({...index,exports:qs}))

const separated = [[1,3],[5,7],[9,11]]
assert.deepEqual(outcome(points,separated), ['Demonstrated',6])
for (const middle of [[3,5],[2,4],[0,0],[8,10],null])
  assert.equal(outcome(points,[[1,3],middle,[9,11]]), 'Not demonstrated')
assert.equal(outcome(points,[[1,3],'unresolved',[9,11]]), 'Undetermined')
assert.equal(outcome([a,a,c],separated), 'Not demonstrated')
assert.equal(outcome([a,b,{...c,export_hash:a.export_hash}],separated), 'Not demonstrated')
const changed = structuredClone(b)
changed.revisions[1].events[0].kind = 'pasted'
assert.throws(() => transition(a,changed), /lineage conflict/)
const gap = structuredClone(c)
gap.revisions.at(-1).events = [{kind:'gap',added:null,removed:null}]
assert.equal(transition(b,gap), 1)
assert.equal(validate(gap).gaps, 1)
const merge = JSON.parse(read('../history/history.json'))
const branch = i => ({...merge, head:merge.revisions[i].id,
  revisions:[merge.revisions[0], merge.revisions[i]]})
assert.throws(() => transition(branch(1),branch(2)), /lineage conflict/)
for (const i of [1,2]) assert.equal(transition(branch(i),merge), 2)
console.log('Simulation only. Signed fixture: Not demonstrated (no T1 tokens). L1 checks passed.')
