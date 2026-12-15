"""Offline interoperability checks. Temporary test keys never leave this process tree."""
import base64
import datetime as dt
import hashlib
import html
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

BASE = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get("OMP_BIN", BASE / "target/debug")).resolve()
EXAMPLES = BASE.parent / "examples"
PACKAGE = EXAMPLES / "activity/evidence.json"
OID = "1.3.6.1.4.1.32473.1"
TS = BIN / "omp-timestamp"


def run(*args, ok=True):
    result = subprocess.run(args, capture_output=True)
    if (result.returncode == 0) != ok:
        raise RuntimeError((args, result.stderr.decode(), result.stdout[:3000]))
    return result.stdout


def encode(raw):
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


def test():
    def openssl(*args):
        return run("openssl", *args)

    def save(name, value):
        Path(name).write_text(json.dumps(value))

    def verify(ok=True):
        save("policy.json", policy)
        return json.loads(run(BIN / "omp-verify", "sealed.json", EXAMPLES / "history/export.txt",
                              "--policy", "policy.json", "--history", EXAMPLES / "history/history.json",
                              "--activity", EXAMPLES / "activity/activity.json", ok=ok))["trust"]

    Path("ca.cnf").write_text(f"""
[ca]
default_ca = local
[local]
database = index
crlnumber = crlnum
new_certs_dir = .
certificate = root.pem
private_key = root.key
serial = serial
default_md = sha256
default_days = 3
default_crl_days = 1
policy = names
[names]
commonName = supplied
[leaf]
basicConstraints = critical,CA:FALSE
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,timeStamping
[tsa]
default_tsa = clock
[clock]
serial = counter
signer_cert = signer.pem
signer_key = signer.key
signer_digest = sha256
default_policy = {OID}
digests = sha256
accuracy = millisecs:1
clock_precision_digits = 6
ordering = no
tsa_name = yes
ess_cert_id_chain = no
ess_cert_id_alg = sha256
""")
    Path("index").touch()
    for path in ["serial", "counter", "crlnum"]:
        Path(path).write_text("01\n")
    key = ["-newkey", "rsa:2048", "-nodes", "-sha256"]
    openssl("req", "-new", "-x509", *key, "-days", "4", "-subj", "/CN=Test root",
            "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign,cRLSign",
            "-keyout", "root.key", "-out", "root.pem")
    openssl("req", "-new", *key, "-subj", "/CN=Test TSA", "-keyout", "signer.key", "-out", "signer.csr")
    ca = ["ca", "-config", "ca.cnf", "-batch"]
    openssl(*ca, "-extensions", "leaf", "-in", "signer.csr", "-out", "signer.pem")
    def crl():
        openssl(*ca, "-gencrl", "-out", "list.pem")
        return encode(openssl("crl", "-in", "list.pem", "-outform", "DER"))
    signer = openssl("x509", "-in", "signer.pem", "-outform", "DER")
    tsa = dict(operator="Simulated publisher TSA", signer_sha256=encode(hashlib.sha256(signer).digest()),
               policy_oid=OID, root_der=encode(openssl("x509", "-in", "root.pem", "-outform", "DER")),
               crls=[crl()], max_accuracy_us=1000, status="active", independent=True, fallback_us=None)
    now = dt.datetime.now(dt.timezone.utc)
    def utc(delta):
        return (now + dt.timedelta(seconds=delta)).strftime("%Y-%m-%dT%H:%M:%SZ")
    policy = json.loads((BASE / "example-keys.json").read_text())
    for k in policy["keys"]:
        k.update(status="active", start="2020-01-01T00:00:00Z", end=None, cutoff=None)
    policy.update(id="simulation", revision=1, source="local lab", issued=utc(-3600),
                  expires=utc(3600), status_as_of=utc(0), max_age_seconds=7200,
                  operator="Test witness", authorities=[tsa], strict_retirement=True,
                  required=[dict(seq=3, deadline=utc(3600))])
    save("policy.json", policy)
    time.sleep(1.1)  # Keep the signed uncertainty interval inside certificate and CRL validity.
    for name in ["query", "retry"]:
        run(TS, PACKAGE, "3", name, "request", OID)
    openssl("ts", "-reply", "-config", "ca.cnf", "-queryfile", "query", "-out", "response")
    run(TS, PACKAGE, "3", "bad", "attach", "retry", "response", "policy.json", ok=False)
    run(TS, PACKAGE, "3", "sealed.json", "attach", "query", "response", "policy.json")
    report = verify()
    row = report["receipts"][-1]
    assert report["trusted_chain"] and report["required_bounds_met"]
    assert row["timestamp"]["accuracy_us"] == 1000 and row["timestamp"]["status"] == "bounded"
    upper = row["timestamp"]["upper"]
    # P1 must derive each level from the signed files, not from a submitted verdict.
    run(TS, "sealed.json", "2", "q2", "request", OID)
    openssl("ts", "-reply", "-config", "ca.cnf", "-queryfile", "q2", "-out", "reply2")
    run(TS, "sealed.json", "2", "both.json", "attach", "q2", "reply2", "policy.json")
    # Stamp each selected export under the temporary TSA. The signed fixture
    # has no tokens, so every change of package needs a new disclosure index.
    folder = EXAMPLES / "longitudinal"
    pins = json.loads((folder / "pins.json").read_text())
    witness = dict(policy["keys"][0], **pins["keys"][0])
    lab = dict(policy, keys=[witness], required=[], simulation=True)
    save("lab.json", lab)
    save("editor.json", dict(id="Lab", revision=1, minimum="E2", history=True,
                             sessions=None, bounds=[]))

    def longitudinal(package, *extra, selection=(2, 4, 6), render=False):
        data = json.loads(Path(package).read_text())
        canonical = json.dumps(data, sort_keys=True, separators=(",", ":")).encode()
        index = dict(version="omp-longitudinal/1", exports=selection,
                     package_hash=encode(hashlib.sha256(canonical).digest()))
        Path("selection.json").write_text(json.dumps(index, sort_keys=True, separators=(",", ":")))
        options = ["--report", "html"] if render else []
        output = run(BIN / "omp-verify", package, folder / "6.txt", "--policy",
                     "lab.json", "--criteria", "editor.json", "--longitudinal",
                     "selection.json", "--history", folder / "6.h1.json",
                     "--snapshot-history", f"2={folder}/2.h1.json",
                     "--snapshot-file", f"2={folder}/2.txt", "--plain-text", *extra, *options, ok=False)
        return output.decode() if render else json.loads(output)

    middle = ["--snapshot-history", f"4={folder}/4.h1.json"]
    source = folder / "evidence.json"
    initial = longitudinal(source, *middle)
    assert initial["outcome"] == "Not demonstrated" and initial["p1"]["level"] == "E1"
    assert initial["points"][0]["comparison"]["common"] == 1
    assert initial["points"][1]["file"] == "digest only"
    assert initial["points"][2]["newly_disclosed_revisions"] == 1
    for seq in ("2", "4", "6"):
        run(TS, source, seq, "lq"+seq, "request", OID)
        openssl("ts", "-reply", "-config", "ca.cnf", "-queryfile", "lq"+seq, "-out", "lr"+seq)
        dest = "step"+seq+".json"
        run(TS, source, seq, dest, "attach", "lq"+seq, "lr"+seq, "lab.json")
        source = dest
    result = longitudinal(source, *middle)
    assert result["outcome"] == "Demonstrated", result["reasons"]
    assert result["minimum_issuance_separation_ns"] > 0
    assert result["p1"]["level"] == "E2" and result["p1"]["outcome"] == "Met"
    assert not result["intake_eligible"] and result["gate_blockers"] == ["P1 ineligible"]
    page = longitudinal(source, *middle, render=True)
    assert "L1 evidence · <b>Demonstrated" in page and "Combined intake · <b>Not eligible" in page
    assert page.count("Issuance window") == 3 and "utf8-lines/1" in page
    record = json.loads(html.unescape(page.split("<pre>")[1].split("</pre>")[0]))
    for field in ["points", "minimum_issuance_separation_ns", "outcome", "gate_blockers"]:
        assert record[field] == result[field]
    assert record["p1"]["level"] == "E2" and not record["intake_eligible"]
    assert longitudinal(source)["outcome"] == "Not demonstrated"
    altered = longitudinal(source, *middle, "--snapshot-file", f"4={folder}/6.txt")
    assert altered["outcome"] == "Inconsistent" and altered["p1"]["level"] == "E2"
    partial = longitudinal(source, "--require-files", "--minimum-points", "3", selection=(2, 6))
    assert partial["unselected_ranges"] == [[3, 4]] and partial["outcome"] == "Demonstrated"
    assert "insufficient checkpoints" in partial["gate_blockers"]
    assert longitudinal(source, *middle, selection=(4, 2, 6))["outcome"] == "Inconsistent"
    # Saved L1 applies even without an index or explicit report format.
    editor = json.loads(Path("editor.json").read_text())
    saved = dict(minimum_points=4, minimum_seconds=604800, require_files=True,
                 plain_text=True, delay_tolerance_seconds=10)
    save("editor.json", dict(editor, revision=2, longitudinal=saved))
    required = [BIN / "omp-verify", source, folder / "6.txt", "--policy", "lab.json",
                "--criteria", "editor.json", "--history", folder / "6.h1.json"]
    absent = json.loads(run(*required, ok=False))
    assert absent["p1"]["outcome"] == "Met" and absent["outcome"] == "Not demonstrated"
    assert "requested index missing" in absent["reasons"] and not absent["intake_eligible"]
    assert "L1 required by saved publisher criteria" in run(*required, "--report", "html", ok=False).decode()
    strict = longitudinal(source, *middle, "--minimum-points", "2", "--minimum-seconds", "0",
                          "--delay-tolerance-seconds", "60")
    assert strict["requirements"] == saved and strict["outcome"] == "Demonstrated"
    assert strict["p1"]["criteria_digest"] == absent["p1"]["criteria_digest"]
    assert set(strict["gate_blockers"]) == {"P1 ineligible", "insufficient checkpoints",
                                           "insufficient issuance separation", "incomplete file disclosure"}
    save("editor.json", editor)
    save("lab.json", dict(lab, expires=utc(-1)))
    assert longitudinal(source, *middle)["outcome"] == "Undetermined"

    def publisher(package, level, deadline, history=True, ok=False):
        save("criteria.json", dict(id="Lab", revision=1, minimum=level, history=False,
                                    sessions=None, bounds=[dict(role="export", deadline=deadline)]))
        extra = ["--history", EXAMPLES / "history/history.json"] if history else []
        return json.loads(run(BIN / "omp-verify", package, EXAMPLES / "history/export.txt",
                             "--policy", "policy.json", "--report", "json", "--criteria",
                             "criteria.json", *extra, ok=ok))
    assert publisher("sealed.json", "E2", upper)["level"] == "E2"
    full = publisher("both.json", "E3", upper)
    assert full["level"] == "E3" and full["outcome"] == "Met"
    assert full["blockers"] == ["simulation"] and not full["production_eligible"]
    assert full["bounds"][0]["upper"] == upper and full["bounds"][0]["seq"] == 3
    assert full["activity"] is None and full["directly_bounded"] == 2
    assert publisher("both.json", "E2", upper, history=False)["level"] == "E2"
    late = publisher("sealed.json", "E2", utc(-60), ok=False)
    assert late["level"] == "E2" and late["outcome"] == "Not demonstrated"
    history_only = json.loads(Path("both.json").read_text())
    history_only["timestamps"] = [t for t in history_only["timestamps"] if t["seq"] == 2]
    save("history-only.json", history_only)
    assert publisher("history-only.json", "E2", upper, ok=False)["level"] == "E1"
    policy["required"][0]["deadline"] = upper
    assert verify()["required_bounds_met"]
    policy["required"][0]["deadline"] = utc(-60)
    assert not verify(False)["required_bounds_met"]
    policy["required"][0]["deadline"] = None
    for field, value, status in [
        ("independent", False, "non-independent"), ("independent", None, "unresolved"),
        ("crls", [], "unresolved"), ("status", "compromised", "rejected"),
        ("max_accuracy_us", 999, "rejected"), ("policy_oid", "1.2.3", "rejected")
    ]:
        old, tsa[field] = tsa[field], value
        assert verify(False)["receipts"][-1]["timestamp"]["status"] == status
        tsa[field] = old
    policy["expires"] = utc(-1)
    assert not verify(False)["trusted_chain"]
    policy["expires"] = utc(3600)
    policy["keys"][1].update(status="compromised", cutoff=upper)
    assert verify(False)["receipts"][-1]["witness"] == "unresolved"
    policy["keys"][1].update(status="active", cutoff=None)
    sealed = json.loads(Path("sealed.json").read_text())
    entry = sealed["timestamps"][0]
    original = entry["token"]
    entry["seq"] = 2
    save("sealed.json", sealed)
    assert verify(False)["receipts"][1]["timestamp"]["status"] == "invalid"
    entry["seq"] = 3
    der = base64.urlsafe_b64decode(original + "===")
    for bad in [der + b"x", der[:-1] + bytes([der[-1] ^ 1])]:
        entry["token"] = encode(bad)
        save("sealed.json", sealed)
        assert verify(False)["receipts"][-1]["timestamp"]["status"] == "invalid"
    entry["token"] = original
    save("sealed.json", sealed)
    openssl(*ca, "-revoke", "signer.pem")
    tsa["crls"].append(crl())
    assert verify(False)["receipts"][-1]["timestamp"]["status"] == "rejected"
    print("T1 simulated RFC 3161 issuance, S1, L1, lifecycle, CRL and mutation checks passed.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        previous = Path.cwd()
        try:
            os.chdir(work)
            test()
        finally:
            os.chdir(previous)
