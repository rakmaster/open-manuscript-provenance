export const repo = 'https://github.com/rakmaster/open-manuscript-provenance'

export const drafts = [
  {
    file: 'SPEC',
    path: '/specification',
    code: '0.1',
    name: 'Core specification',
    detail: 'The evidence package, receipt chain and verification rules.',
  },
  {
    file: 'HISTORY',
    path: '/specification/h1',
    code: 'H1',
    name: 'Revision history',
    detail: 'Writing events, branches, merges and gaps in the record.',
  },
  {
    file: 'ACTIVITY',
    path: '/specification/s1',
    code: 'S1',
    name: 'Writing sessions',
    detail: 'Session summaries and the activity an author chooses to disclose.',
  },
  {
    file: 'TRUST',
    path: '/specification/t1',
    code: 'T1',
    name: 'Time and trust',
    detail: 'Independent timestamps and the policies used to trust a witness.',
  },
  {
    file: 'REPORT',
    path: '/specification/p1',
    code: 'P1',
    name: 'Publisher reports',
    detail: 'Evidence levels and requirements for reviewing a submission.',
  },
  {
    file: 'LONGITUDINAL',
    path: '/specification/l1',
    code: 'L1',
    name: 'Longitudinal provenance',
    detail: 'How to compare snapshots observed at different points in time.',
  },
  {
    file: 'APPLICATION',
    path: '/specification/a1',
    code: 'A1',
    name: 'Application identity',
    detail: 'Which application submitted a checkpoint and how to verify that claim.',
  },
]
export const policies = [
  { file: 'IMPLEMENTATION-POLICY', path: '/about/implementation', name: 'Implementation policy' },
  { file: 'PATENT-POLICY', path: '/about/patents', name: 'Patent policy' },
  { file: 'CONTRIBUTING', path: '/about/contributing', name: 'Contributing' },
]
export function documentLink(href: string) {
  if (/^(https?:|#|\/)/.test(href)) return href
  const page = [...drafts, ...policies].find((d) => d.file === href.replace(/\.md$/, ''))
  return page?.path ?? repo + (href.endsWith('/') ? '/tree/main/' : '/blob/main/') + href
}
