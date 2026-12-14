import assert from 'node:assert/strict'
import { fields, hash } from '../history/model.mjs'

const eligible = r => r.events.some(e => !['gap','merge','structure'].includes(e.kind))
const row = () => ({sessions:0, minutes:0, revisions:0, kinds:{}})
function add(target, source) {
  for (const k of ['sessions','minutes','revisions']) target[k] += source[k]
  for (const [kind, counts] of Object.entries(source.kinds)) {
    const t = target.kinds[kind] ??= {added:0n, removed:0n}
    t.added += counts.added
    t.removed += counts.removed
  }
}

// Requires a validated H1 graph. This computes the client-reported section only.
export function report(activity, historyBytes, receiptDay) {
  fields(activity, 'version history_hash sessions')
  assert.equal(activity.version, 'omp-activity/1')
  assert.equal(activity.history_hash, hash(historyBytes), 'history digest')
  assert.ok(Array.isArray(activity.sessions))
  const {revisions} = JSON.parse(historyBytes)
  const byId = new Map(revisions.map(r => [r.id, r]))
  const assigned = new Set()
  const days = {}, months = {}, total = row()
  let last = ''
  for (const s of activity.sessions) {
    fields(s, 'day minutes revisions')
    const {day, minutes, revisions:ids} = s
    assert.match(day, /^(?!0000)\d{4}-\d\d-\d\d$/)
    const date = new Date(day+'T00:00:00Z')
    assert.ok(Number.isFinite(+date) && date.toISOString().slice(0,10) === day, 'calendar')
    assert.ok(Number.isInteger(minutes) && minutes >= 1 && minutes <= 1440, 'minutes')
    assert.ok(Array.isArray(ids) && ids.length)
    const session = {...row(), sessions:1, minutes, revisions:ids.length}
    let prev
    for (const id of ids) {
      const r = byId.get(id)
      assert.ok(r && eligible(r), 'ineligible')
      assert.ok(!assigned.has(id), 'duplicate')
      assigned.add(id)
      if (prev) {
        let p = byId.get(r.parents[0])
        while (p.events.length && p.events.every(e => e.kind === 'structure')) {
          p = byId.get(p.parents[0])
        }
        assert.equal(p.id, prev, 'path')
      }
      prev = id
      for (const {kind, added, removed} of r.events) {
        if (kind === 'structure') continue
        const t = session.kinds[kind] ??= {added:0n, removed:0n}
        t.added += BigInt(added)
        t.removed += BigInt(removed)
      }
    }
    assert.ok(day + ids[0] > last, 'order')
    last = day + ids[0]
    add(days[day] ??= row(), session)
  }
  const dates = Object.keys(days)
  for (const day of dates) {
    add(months[day.slice(0,7)] ??= row(), days[day])
    add(total, days[day])
  }
  const count = revisions.filter(eligible).length
  return {eligible:count, assigned:assigned.size, unassigned:count-assigned.size,
    dates:dates.length, first:dates[0] ?? null, last:dates.at(-1) ?? null,
    clockWarnings:dates.filter(d => d > receiptDay), days, months,
    total:dates.length ? total : null}
}
