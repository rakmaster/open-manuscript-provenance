import assert from 'node:assert/strict'
import { verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { bind, hash, canonical } from '../history/model.mjs'
import { report } from './report.mjs'

const read = name => readFileSync(new URL(name, import.meta.url))
const history = read('../history/history.json')
const file = read('../history/export.txt')
const raw = read('activity.json')
const pkg = JSON.parse(read('evidence.json'))
const key = read('test-key.pem')
const input = (tag,x) => Buffer.from('omp/0.1/' + tag + '\0' + canonical(x))

// Fixed example only. The key is a test trust anchor, never accepted from a submitter.
function check({version, receipts, openings, timestamps}, bytes) {
  assert.equal(version, '0.1')
  assert.equal(receipts.length, 3)
  assert.equal(openings.length, 3)
  assert.deepEqual(timestamps, [])
  let previous = null
  for (const [i, receipt] of receipts.entries()) {
    const {body, sig} = receipt
    const o = openings[i]
    assert.equal(body.version, version)
    assert.equal(body.issuer, 'https://witness.example')
    assert.equal(body.kid, 's1-test')
    assert.equal(body.project, openings[0].project)
    assert.equal(o.project, body.project)
    assert.equal(o.seq, i+1)
    assert.equal(body.seq, i+1)
    assert.equal(body.previous, previous)
    assert.ok(verify(null, input('body',body), key, Buffer.from(sig,'base64url')), 'signature')
    assert.equal(body.commitment, hash(input('checkpoint',o)), 'commitment')
    previous = hash(input('receipt',receipt))
  }
  const h1 = bind(history, file, openings.slice(1))
  assert.equal(openings[0].kind, 'draft')
  assert.equal(openings[0].stats, null)
  assert.equal(openings[0].file_hash, hash(bytes), 'activity digest')
  const activity = JSON.parse(bytes)
  assert.ok(bytes.equals(Buffer.from(canonical(activity))))
  return {h1, s1:report(activity, history, receipts[0].body.received.slice(0,10))}
}

const {h1,s1} = check(pkg,raw)
assert.equal(h1.gaps,0)
assert.equal(h1.totals.get('merge').removed,2n)
assert.equal(s1.dates,2)
assert.equal(s1.assigned,2)
assert.equal(s1.months['2026-03'].minutes,2)
assert.equal(s1.total.kinds.typed.added,3n)
assert.equal(s1.total.kinds.deleted.removed,2n)
assert.ok(!s1.total.kinds.merge)
const forged = structuredClone(pkg)
forged.receipts[0].body.received = '2025-01-01T00:00:00Z'
assert.throws(() => check(forged,raw), /signature/)
assert.throws(() => check(pkg,raw.subarray(1)), /activity digest/)

// Exercise the calculation separately from signature and digest verification.
const a = JSON.parse(raw)
const [x,y] = a.sessions
const calculate = (...sessions) => report({...a,sessions},history,'2026-06-01')
assert.equal(calculate(x).unassigned,1)
assert.equal(calculate().total,null)
assert.equal(calculate(x,{...y,day:x.day}).dates,1)
assert.equal(calculate({...x,minutes:800},{...y,day:x.day,minutes:800}).total.minutes,1600)
assert.deepEqual(calculate({...x,day:'2026-07-01'}).clockWarnings,['2026-07-01'])
assert.throws(() => calculate({...x,day:'2026-02-29'}), /calendar/)
assert.throws(() => calculate({...x,minutes:0}), /minutes/)
assert.throws(() => calculate({...x,minutes:1441}), /minutes/)
assert.throws(() => calculate(x,x), /duplicate/)
assert.throws(() => calculate(y,x), /order/)
assert.throws(() => calculate({...x,revisions:x.revisions.concat(y.revisions)}), /path/)
assert.throws(() => calculate({...x,revisions:[JSON.parse(history).head]}), /ineligible/)
assert.throws(() => report({...a,history_hash:'wrong'},history,'2026-06-01'), /history digest/)
console.log('Three fixture signatures verified. No independent timestamps. Activity checks passed.')
console.log(JSON.stringify(s1, (_,v) => typeof v === 'bigint' ? String(v) : v))
