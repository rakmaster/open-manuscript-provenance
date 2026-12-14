// Decision layer only. Operates on completed verifier checks, never author input.
import assert from 'node:assert/strict'

const checks = ['pass','fail','unavailable','unresolved']
const codes = ['none','E1','E2','E3']
function combine(states) {
  assert.ok(states.every(s => checks.includes(s)))
  if (states.some(s => s === 'fail' || s === 'unavailable')) return 'Not demonstrated'
  if (states.includes('unresolved')) return 'Undetermined'
  return 'Met'
}

export function decide(e, policy) {
  const {base, history, activity, times} = e
  assert.ok(Array.isArray(base) && base.length > 0)
  assert.ok(Array.isArray(times) && times.length > 0)
  combine([...base,history,activity])
  for (const t of times) {
    assert.ok(checks.includes(t.state))
    if (t.state === 'pass') assert.equal(typeof t.upper,'bigint')
    else assert.equal(t.upper,undefined)
  }
  const nth = n => times[n-1] ?? {state:'unavailable'}
  const n = times.length
  const requirements = [
    base,
    [...base,nth(n).state],
    [...base,nth(n).state,history,nth(n-1).state]
  ]
  const levels = requirements.map(combine)
  const level = codes[levels.lastIndexOf('Met')+1]
  const result = {level, levels, exceptions:[]}
  const flag = (name,state) => {
    if (state !== 'pass') result.exceptions.push([name,state])
  }
  base.forEach((s,i) => flag('base '+i,s))
  flag('H1',history)
  flag('S1',activity)
  times.forEach((t,i) => flag('time '+(i+1),t.state))
  if (!policy) return {...result,outcome:'Not evaluated'}

  const index = codes.indexOf(policy.minimum)-1
  assert.ok(index >= 0)
  const required = [...requirements[index]]
  const details = [['minimum '+policy.minimum,levels[index]]]
  function requireCheck(name,states) {
    required.push(...states)
    details.push([name,combine(states)])
  }
  if (policy.history) requireCheck('history',[...base,history])
  if (policy.sessions) {
    assert.ok(['file','nonempty','all'].includes(policy.sessions))
    const states = [...base,history,activity]
    if (combine(states) === 'Met' && policy.sessions !== 'file') {
      const {eligible,assigned} = e
      assert.ok(Number.isSafeInteger(eligible) && Number.isSafeInteger(assigned))
      assert.ok(eligible >= assigned && assigned >= 0)
      states.push(assigned > 0 && (policy.sessions !== 'all' || assigned === eligible) ? 'pass':'fail')
    }
    requireCheck('sessions '+policy.sessions,states)
  }
  for (const {seq,deadline} of policy.bounds ?? []) {
    assert.ok(Number.isSafeInteger(seq) && seq > 0)
    const t = nth(seq)
    const states = [t.state]
    if (deadline !== undefined) {
      assert.equal(typeof deadline,'bigint')
      if (t.state === 'pass') states.push(t.upper <= deadline ? 'pass':'fail')
    }
    requireCheck('direct time '+seq,states)
  }
  return {...result,details,outcome:combine(required)}
}
