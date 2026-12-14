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

A writer can submit simulated activity or replace a draft with unrelated text. No OMP result certifies human authorship or rules out AI assistance.

## Try the example

Run `node examples/check.mjs` with Node.js 22 or later. No network or packages are required. The example uses a fictional witness and a public test key. It is a fixture check, not a general verifier.

## Governance

The same maintainer runs this project, Wordmill and Manuscript Witness. The format does not require either product. Publishers choose their own trust anchors. The specification and example are under review. Licensing and governance are open decisions.
