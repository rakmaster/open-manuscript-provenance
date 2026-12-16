// A1 signature fixture only. Public test seeds, never use for production.
import assert from "node:assert/strict";
import {
  createHash,
  createPrivateKey,
  createPublicKey,
  sign,
  verify,
} from "node:crypto";
import { readFileSync } from "node:fs";

function key(byte) {
  const prefix = Buffer.from("302e020100300506032b657004220420", "hex");
  return createPrivateKey({
    key: Buffer.concat([prefix, Buffer.alloc(32, byte)]),
    format: "der",
    type: "pkcs8",
  });
}
const witness = key(1);
const app = key(2);
// Fixed ASCII field names and safe integers only.
function canonical(x) {
  if (!x || typeof x !== "object") return JSON.stringify(x);
  return (
    "{" +
    Object.keys(x)
      .sort()
      .map((k) => JSON.stringify(k) + ":" + canonical(x[k]))
      .join(",") +
    "}"
  );
}
const bytes = (tag, x) => Buffer.from(tag + "\0" + canonical(x));
const signature = (key, tag, x) =>
  sign(null, bytes(tag, x), key).toString("base64url");
const check = (key, tag, x, sig) =>
  verify(
    null,
    bytes(tag, x),
    createPublicKey(key),
    Buffer.from(sig, "base64url"),
  );
const digest = (r) =>
  createHash("sha256").update(bytes("omp/0.1/receipt", r)).digest("base64url");
const bodyTag = "omp/0.1/body";
const inner = "omp-application/1/submission";
const outer = "omp-application/1/record";
const { receipts } = JSON.parse(
  readFileSync(new URL("../evidence.json", import.meta.url)),
);
// Re-sign the two example commitments under a fictional witness. Only the export has A1.
const chain = [];
for (const original of receipts) {
  const body = {
    ...original.body,
    kid: "fixture",
    previous: chain.length ? digest(chain.at(-1)) : null,
  };
  chain.push({ body, sig: signature(witness, bodyTag, body) });
}
const target = chain[1];
const { issuer, project, seq, previous, commitment } = target.body;
const claim = {
  issuer,
  project,
  seq,
  previous,
  commitment,
  app: "org.example.editor",
  release: null,
};
const kid = "test";
const proof = { kid, sig: signature(app, inner, { claim, kid }) };
function wrap(body) {
  return { body, sig: signature(witness, outer, body) };
}
const record = wrap({ seq, receipt: digest(target), claim, proof });
function matches(r, t) {
  const b = r.body;
  return (
    check(witness, bodyTag, t.body, t.sig) &&
    b.receipt === digest(t) &&
    b.seq === t.body.seq &&
    ["issuer", "project", "seq", "previous", "commitment"].every(
      (k) => b.claim[k] === t.body[k],
    ) &&
    check(witness, outer, b, r.sig) &&
    b.proof?.kid === kid &&
    b.claim.app === "org.example.editor" &&
    check(app, inner, { claim: b.claim, kid: b.proof.kid }, b.proof.sig)
  );
}
assert.equal(matches(record, target), true);
assert.equal(
  matches(wrap({ ...record.body, claim: { ...claim, release: "2" } }), target),
  false,
);
assert.equal(
  matches({ ...record, body: { ...record.body, proof: null } }, target),
  false,
);
const changed = { ...target.body, received: "2026-12-10T00:00:00Z" };
assert.equal(
  matches(record, { body: changed, sig: signature(witness, bodyTag, changed) }),
  false,
);
process.stdout.write(
  JSON.stringify({ records: [record], version: "omp-application/1" }, (_, x) =>
    x && typeof x === "object" && !Array.isArray(x)
      ? Object.fromEntries(
          Object.entries(x).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)),
        )
      : x,
  ),
);
