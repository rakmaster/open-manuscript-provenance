import assert from 'node:assert/strict'
import { time, witness } from './policy.mjs'

const now = 5000000n
const token = {valid:true,trusted:true,independent:true,gen:2000000n,accuracy:500000n,max:1000000n,now}
const bound = time(token)
assert.deepEqual(bound,{status:'bounded',upper:2500000n})
assert.equal(time().status,'missing')
for (const [change, expected] of [
  [{valid:false},'invalid'], [{trusted:false},'unresolved'], [{denied:true},'rejected'],
  [{independent:false},'non-independent'], [{independent:null},'unresolved'],
  [{accuracy:null},'unresolved'], [{accuracy:1000001n},'rejected'],
  [{gen:5500001n},'rejected']
]) assert.deepEqual(time({...token,...change}),{status:expected})

const active = {state:'active',current:true,start:1000000n}
const retired = {...active,state:'retired',end:2500000n}
const incident = {...active,state:'compromised',cutoff:2500000n}
const decide = (k,t=bound,strict=false) => witness(k,1000000n,now,t,strict)
assert.equal(decide(null),'unresolved')
assert.equal(decide({...active,current:false}),'unresolved')
assert.equal(decide(active,time()),'accepted')
assert.equal(decide(retired),'accepted-on-witness-clock')
assert.equal(decide(retired,bound,true),'unresolved')
assert.equal(decide({...retired,end:2500001n},bound,true),'accepted')
assert.equal(decide({...incident,cutoff:null}),'rejected')
assert.equal(decide(incident),'unresolved')
assert.equal(decide({...incident,cutoff:2500001n}),'accepted')
assert.equal(decide(incident,time()),'unresolved')
assert.equal(decide({...incident,cutoff:1000000n}),'rejected')
assert.equal(witness(active,2500001n,now,bound),'rejected')
assert.equal(witness(retired,retired.end,now,time()),'rejected')
assert.equal(witness(active,active.start-1n,now,bound),'rejected')
console.log('T1 policy examples passed, including strict cutoff and uncertainty boundaries.')
