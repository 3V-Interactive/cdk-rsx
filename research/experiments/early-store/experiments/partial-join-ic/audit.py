#!/usr/bin/env python3
"""Replay the compact archive's hashes and recorded lifecycle assertions."""
from pathlib import Path
import gzip
import hashlib
import io
import json
import tarfile

HERE = Path(__file__).resolve().parent
sha = lambda b: hashlib.sha256(b).hexdigest()
r = json.loads((HERE / "receipt.json").read_text())
blob = (HERE / r["archive"]["path"]).read_bytes()
assert sha(blob) == r["archive"]["sha256"]
with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as archive:
    files = {m.name: archive.extractfile(m).read() for m in archive.getmembers()}
assert set(files) == set(r["archive"]["members"])
for name, data in files.items():
    assert sha(data) == r["archive"]["members"][name]["sha256"]
actual = json.loads(files["actual-ic-receipt.json"])
build = json.loads(files["build-receipt.json"])
post = json.loads(files["source-after-run.json"])
sources = json.loads(gzip.decompress(files["source.json.gz"]))
assert r["status"] == "PASS" and actual["passed"] and len(actual["checks"]) == 10
assert post["unchanged_after_build_and_actual_ic"] and len(sources) == r["source_files"] == 443
assert build["runtime_candidate_revision"] == post["runtime_exact_git_revision"] == r["runtime_revision"]
assert build["environment"]["CARGO_BUILD_FINGERPRINT"] == "content"
assert build["environment"]["CARGO_UNSTABLE_CHECKSUM_FRESHNESS"] == "true"
for name, text in sources.items():
    assert sha(text.encode()) == build["sources"][name] == post["source_sha256"][name]
for name, digest in r["canonical_artifacts"].items():
    assert sha(files[name]) == digest
assert len(r["canonical_artifacts"]) == 12
assert len({a["wasm_sha256"] for a in build["artifacts"]}) == 2
assert len({a["did_sha256"] for a in build["artifacts"]}) == 1
expected = sha(bytes(i % 251 for i in range(60000)))
for s in actual["snapshots"]:
    assert s["input_bytes_sha256"] == expected
    assert len(s["input_fixed"]) == 128
    if s["status"]:
        assert s["nodes"] == 0 and s["result_bytes_sha256"] == expected
        assert int(s["result_fixed"]["0"]) == (22 if s["status"] == 2 else 112233)
    else:
        assert s["nodes"] == 2 and s["remaining"] == [1]
        assert s["deadline"] == [s["input_fixed"]["1"]]
for check in actual["checks"]:
    if "cleanup" in check:
        assert int(check["cleanup"]["units"]) == check["cleanup"]["turns"] == 14
print(f"PASS: {len(files)} members, 443 inputs, 12 canonical markers, 10 lifecycle checks")
