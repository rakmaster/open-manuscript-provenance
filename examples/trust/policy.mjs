// Decision examples only. Inputs stand for already validated evidence.
// All instants and offsets are exact integer microseconds.
export function time(t) {
  if (!t) return {status:'missing'}
  if (!t.valid) return {status:'invalid'}
  if (t.denied) return {status:'rejected'}
  if (!t.trusted || t.independent == null || t.accuracy == null) return {status:'unresolved'}
  if (!t.independent) return {status:'non-independent'}
  if (t.accuracy < 0n || t.accuracy > t.max || t.gen - t.accuracy > t.now)
    return {status:'rejected'}
  return {status:'bounded', upper:t.gen + t.accuracy}
}

export function witness(key, received, now, {upper}, strictRetirement = false) {
  if (!key) return 'unresolved'
  const {state, start, end, cutoff} = key
  if (state === 'denied' || (state === 'compromised' && cutoff == null)) return 'rejected'
  if (!key.current || !['active','retired','compromised'].includes(state)) return 'unresolved'
  if (received < start || received > now || (end != null && received >= end) ||
      (upper != null && received > upper)) return 'rejected'
  if (state === 'compromised') {
    if (received >= cutoff) return 'rejected'
    if (upper == null || upper >= cutoff || (end != null && upper >= end)) return 'unresolved'
  }
  if (state === 'retired') {
    if (end == null || (strictRetirement && (upper == null || upper >= end))) return 'unresolved'
    if (!strictRetirement) return 'accepted-on-witness-clock'
  }
  return 'accepted'
}
