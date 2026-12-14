import { createHash, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const read = name => readFileSync(new URL(name, import.meta.url))
const digest = bytes => createHash('sha256').update(bytes).digest('base64url')
const canonical = object => JSON.stringify(object, (_, value) =>
  value && typeof value === 'object' && !Array.isArray(value)
    ? Object.fromEntries(Object.keys(value).sort().map(key => [key, value[key]]))
    : value)
const input = (tag, value) => Buffer.from('omp/0.1/' + tag + '\0' + canonical(value))
const key = "-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEAkbNx/mgG38hWnCIwrerBG+k7ErmJYQ4wfnXXHNPl7v0=\n-----END PUBLIC KEY-----\n"

function check({version, receipts, openings, timestamps}, file) {
  assert.equal(version, '0.1')
  assert.equal(receipts.length, 2)
  assert.equal(openings.length, 1)
  assert.deepEqual(timestamps, [])
  let previous = null
  for (const [index, receipt] of receipts.entries()) {
    const {body, sig} = receipt
    assert.equal(body.version, version)
    assert.equal(body.issuer, 'https://witness.example')
    assert.equal(body.kid, 'demo')
    assert.equal(body.project, openings[0].project)
    assert.equal(body.seq, index + 1)
    assert.equal(body.previous, previous)
    assert.ok(verify(null, input('body', body), key, Buffer.from(sig, 'base64url')), 'signature')
    previous = digest(input('receipt', receipt))
  }
  const [opening] = openings
  assert.equal(opening.kind, 'export')
  assert.equal(opening.seq, 2)
  assert.equal(digest(input('checkpoint', opening)), receipts[1].body.commitment, 'opening')
  assert.equal(digest(file), opening.file_hash, 'file')
}

const evidence = JSON.parse(read('evidence.json'))
const file = read('export.txt')
check(evidence, file)
assert.throws(() => check(evidence, file.subarray(1)), /file/)
const forged = structuredClone(evidence)
forged.receipts[0].body.received = '2020-01-01T00:00:00Z'
assert.throws(() => check(forged, file), /signature/)
const edited = structuredClone(evidence)
edited.openings[0].stats = {typed: 100, pasted: 0, imported: 0, deleted: 0}
assert.throws(() => check(edited, file), /opening/)
assert.throws(() => check({...evidence, receipts: evidence.receipts.slice(1)}, file), assert.AssertionError)
console.log('Export matches. Two signed receipts. No independent timestamps. Four mutations rejected.')
