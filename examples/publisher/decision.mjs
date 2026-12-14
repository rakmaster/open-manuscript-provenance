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

function editorial(e, policy) {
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
  if (!policy) return {...result,bounds:[],outcome:'Not evaluated'}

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
  const bounds = []
  const seen = new Set()
  for (const b of policy.bounds ?? []) {
    const {role,deadline} = b
    assert.ok(Object.hasOwn(b,'seq') !== Object.hasOwn(b,'role'))
    const target = role ?? `receipt ${b.seq}`
    assert.ok(!seen.has(target))
    seen.add(target)
    let seq = b.seq
    const binding = [...base]
    if (Object.hasOwn(b,'role')) {
      assert.ok(['export','history','activity'].includes(role))
      if (role !== 'export') binding.push(history)
      if (role === 'activity') binding.push(activity)
      seq = n - ['export','history','activity'].indexOf(role)
      if (combine(binding) !== 'Met' || seq < 1) seq = null
    } else assert.ok(Number.isSafeInteger(seq) && seq > 0)
    const t = seq === null ? null : nth(seq)
    const states = t ? [t.state] : combine(binding) === 'Met' ? ['unavailable'] : binding
    if (deadline != null) {
      assert.equal(typeof deadline,'bigint')
      if (t?.state === 'pass') states.push(t.upper <= deadline ? 'pass':'fail')
    }
    requireCheck('direct bound '+target,states)
    bounds.push({target,seq,deadline:deadline ?? null,upper:t?.upper ?? null,outcome:combine(states)})
  }
  result.bounds = bounds
  return {...result,details,outcome:combine(required)}
}

// Inputs are trusted verifier outputs. Missing operational context never qualifies.
export function decide(e, policy, context = {}) {
  const result = editorial(e, policy)
  const blockers = []
  if (context.simulation !== false) blockers.push(context.simulation === true ? 'simulation' : 'trust_mode_unspecified')
  if (result.level === 'none') blockers.push('no_evidence_level')
  if (result.outcome !== 'Met') blockers.push('editorial_'+result.outcome.toLowerCase().replaceAll(' ','_'))
  if (context.current !== true) blockers.push('trust_not_current')
  if (context.trustedChain !== true) blockers.push('chain_not_trusted')
  if (context.requiredBoundsMet !== true) blockers.push('trust_bound_unmet')
  if (e.times.some(t => !['pass','unavailable'].includes(t.state))) blockers.push('timestamp_not_validated')
  for (const name of ['history','activity']) {
    if (e[name] !== 'pass' && (e[name] !== 'unavailable' || context[name+'Supplied'])) blockers.push(name+'_not_validated')
  }
  return {...result,production_eligible:blockers.length===0,blockers}
}
