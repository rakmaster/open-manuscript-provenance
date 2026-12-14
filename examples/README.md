# Two linked receipts

The fictional witness accepts a draft and then an export. Only the export opening is shared. The file contains one line ending in LF. The verifier has no evidence of the earlier draft's contents, writing activity or independent time.

- [export.txt](export.txt) contains the submitted bytes.
- [evidence.json](evidence.json) contains the evidence in JSON.
- [check.mjs](check.mjs) pins the test public key separately, checks the evidence and exercises mutations.

Run `node check.mjs` here. The script intentionally supports only this fixed example. It assumes parsed JSON with ASCII keys and safe integers. It does not validate arbitrary JSON, timestamps or key lifecycles.
