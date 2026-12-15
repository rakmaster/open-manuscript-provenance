# Open Manuscript Provenance (OMP)

Can a publisher check that the file in their inbox matches an export recorded by a witness? OMP proposes a way to do that without giving the witness a copy of the manuscript.

Read the [0.1 discussion draft](SPEC.md) and [worked example](examples/). The format is experimental. Please open an issue with interoperability problems or counterexamples before relying on it.

## Who vouches for what?

| Evidence | What it supports |
|---|---|
| File digest and disclosed opening | The supplied bytes match the recorded export |
| Witness signature and chain | The witness signed these commitments in this order |
| Independent timestamp | A signed receipt existed by the authority's stated time |
| Writing statistics | A client reported these values. Their accuracy remains unknown |
| [A1 application evidence](APPLICATION.md) | Which application was declared or verified for a particular submission |

A writer can submit simulated activity or replace a draft with unrelated text. No OMP result certifies human authorship or rules out AI assistance.

## Try the example

Run `node examples/check.mjs` with Node.js 22 or later. No network or packages are required. The example uses a fictional witness and a public test key. It is a fixture check, not a general verifier.

## Governance

The creator of OMP currently maintains the draft. The long-term goal is to transfer responsibility for the specification to an independent consortium. No application or service provider has a privileged role in verification.

## Licensing and implementation

Commercial and proprietary implementations are welcome. The [specification](SPEC.md) uses [CC BY 4.0](LICENSE-CC-BY-4.0). Code and test fixtures use [Apache 2.0](LICENSE-APACHE-2.0).

See the [license map](LICENSE), [implementation policy](IMPLEMENTATION-POLICY.md), [contributor patent policy](PATENT-POLICY.md) and [contribution guidelines](CONTRIBUTING.md).

## Writing history

The optional [H1 draft](HISTORY.md) defines editing events, offline branches and merges. Run `node examples/history/check.mjs` to exercise the [history example](examples/history/).

## Writing sessions

The optional [S1 draft](ACTIVITY.md) defines editing sessions, disclosure coverage and publisher reports. Run `node examples/activity/check.mjs` for a [worked report](examples/activity/).

## Timestamping and witness trust

The [T1 discussion draft](TRUST.md) separates witness identity, independent time evidence and publisher acceptance. The [local exercises](examples/trust/) use a temporary test authority and synthetic policy decisions.

## Publisher reports

The [P1 discussion draft](REPORT.md) defines three evidence levels and a separate publisher policy result. Run `node examples/publisher/check.mjs` for the [decision examples](examples/publisher/). No level certifies human authorship.

## Rust reference implementation

The experimental [omp-verify library and command-line tool](reference/) checks OMP 0.1 export integrity against separately supplied public keys and optionally validates H1 histories and S1 activity reports. The [T1 implementation](reference/T1.md) supports offline timestamp requests, response import and publisher-controlled witness trust with OpenSSL. [Publisher reports](reference/P1.md) are available as JSON and printable HTML.

## Longitudinal provenance

The optional [L1 draft](LONGITUDINAL.md) connects independently timed snapshots to the submitted export. Run `node examples/longitudinal/check.mjs` for the [signed example and simulated timing cases](examples/longitudinal/). The [Rust L1 verifier](reference/L1.md) evaluates source evidence and reports L1 alongside P1.

## Website

The public site uses Nuxt 4, Vue 3, Nuxt Content, Nuxt UI and Tailwind CSS. Use Node.js 24 and run the following commands from this repository's root.

```sh
npm ci
npm run dev
```

Edit the original specification and policy files in the root directory. Nuxt Content reads the allowlist in `content.config.ts` directly. Routes and profile names live in `app/utils/standard.ts`. Add new pages to the checks in `scripts/check-site.mjs`.

Run `npm run typecheck` and `npm run generate` before publishing. Generation checks the static pages, section anchors, internal links and local GitHub targets. Run `npm run preview` to inspect the generated site. The dependency overrides keep the build on patched versions of tar, minimatch and Zod. Recheck these when updating Nuxt Content or Nitro.

For Vercel, import this repository at its root and select Node.js 24. The checked-in `vercel.json` selects the static build, runs `npm ci` and `npm run build`, and uses Nitro’s `vercel-static` preset. Leave the Output Directory override off. Keep source assets in `static/`. The build checks the generated Vercel Build Output API v3 manifest in `.vercel/output/config.json` and pages in `.vercel/output/static/` before deployment. No database, credentials, witness service or Rust build is required. Review the preview deployment before adding a production domain.

Run `node examples/application/check.mjs` to generate a simulated A1 disclosure covering only the export and check signature tampering and receipt substitution. The fixture re-signs the example chain with public test seeds. It is not a general verifier.
