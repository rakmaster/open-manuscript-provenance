import assert from 'node:assert/strict'
import { createPublicKey } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { canonical, hash } from '../history/model.mjs'
import { decide } from './decision.mjs'

const path = name => fileURLToPath(new URL('../activity/'+name,import.meta.url))
const output = execFileSync(process.execPath,[path('check.mjs')],{encoding:'utf8'})
const summary = JSON.parse(output.trim().split('\n').at(-1))
const evidence = JSON.parse(readFileSync(path('evidence.json')))
const jwk = createPublicKey(readFileSync(path('test-key.pem'))).export({format:'jwk'})
assert.equal(evidence.timestamps.length,0)
// Prior child process validates the fixed S1 example. Trust is simulated.
const missing = {state:'unavailable'}
const fixture = {base:['pass','pass','pass'], history:'pass', activity:'pass',
  eligible:summary.eligible,assigned:summary.assigned,times:evidence.receipts.map(() => missing)}
const policy = {minimum:'E2',history:true,bounds:[{role:'export',deadline:100n}]}
const sample = decide(fixture,policy)
assert.equal(sample.level,'E1')
assert.equal(sample.outcome,'Not demonstrated')
console.log('SIMULATION ONLY',sample.level,sample.outcome)
console.log('Package',hash(canonical(evidence)),'Key',hash(Buffer.from(jwk.x,'base64url')))

// Synthetic T1 bounds use integer microseconds relative to a shared origin.
const bounded = upper => ({state:'pass',upper})
const timed = {times:[missing,missing,bounded(100n)]}
const both = {times:[missing,bounded(99n),bounded(100n)]}
function test(change,level,outcome,p=policy) {
  const r = decide({...fixture,...change},p)
  assert.deepEqual([r.level,r.outcome],[level,outcome])
  return r
}
test(timed,'E2','Met')
test(both,'E3','Met')
test({...both,activity:'unavailable'},'E3','Met')
test({...both,base:['pass','fail']},'none','Not demonstrated')
test({...both,base:['unresolved']},'none','Undetermined')
test({...both,base:['unresolved','fail']},'none','Not demonstrated')
test({...both,history:'fail'},'E2','Not demonstrated')
test({times:[missing,bounded(80n),missing]},'E1','Not demonstrated')
test({times:[missing,missing,bounded(101n)]},'E2','Not demonstrated')
test({times:[missing,missing,{state:'unresolved'}]},'E1','Undetermined')
test({times:[missing,missing,{state:'fail'}]},'E1','Not demonstrated')
test({...both,assigned:1},'E3','Not demonstrated',{minimum:'E1',sessions:'all'})
test({...both,assigned:1},'E3','Met',{minimum:'E1',sessions:'nonempty'})
test({...both,eligible:0,assigned:0},'E3','Not demonstrated',{minimum:'E1',sessions:'all'})
test({...both,activity:'unavailable'},'E3','Not demonstrated',{minimum:'E1',sessions:'file'})
test(both,'E3','Not demonstrated',{minimum:'E3',bounds:[{seq:1}]})
test(timed,'E2','Not evaluated',null)
const warning = test({...both,activity:'fail'},'E3','Met')
assert.deepEqual(warning.exceptions[0],['S1','fail'])


const context = {simulation:false,current:true,trustedChain:true,requiredBoundsMet:true}
const byRole = {minimum:'E2',bounds:[{role:'export',deadline:100n}]}
const ready = decide({...fixture,...timed},byRole,context)
assert.equal(ready.bounds[0].seq,3)
assert.equal(ready.production_eligible,true)
assert.equal(decide({...fixture,...timed},null,context).production_eligible,false)
assert.equal(decide({...fixture,...timed},byRole,{...context,simulation:true}).production_eligible,false)
const unmet = decide({...fixture,...timed},byRole,{...context,requiredBoundsMet:false})
assert.equal(unmet.outcome,'Met')
assert.deepEqual(unmet.blockers,['trust_bound_unmet'])
assert.equal(unmet.production_eligible,false)
assert.equal(warning.production_eligible,false)
assert.equal(decide({...fixture,...both}, {minimum:'E3',bounds:[{role:'history',deadline:99n}]}, context).bounds[0].seq,2)
assert.equal(decide({...fixture,...both,history:'unavailable'}, {minimum:'E2',bounds:[{role:'history'}]}, context).outcome,'Not demonstrated')
console.log('Publisher decision checks passed. No real certification issued.')
