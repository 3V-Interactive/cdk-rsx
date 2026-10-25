#!/usr/bin/env python3
"""Verify V3 evidence offline; optionally reconstruct the change from pinned Git."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("packet", nargs="?", type=Path, default=Path(__file__).resolve().parent,
                    help="extracted class-facts directory or lean-evidence.tar.xz")
parser.add_argument("--repo", type=Path, help="local Git repository containing the pinned base")
args = parser.parse_args()
archive = tarfile.open(args.packet, "r:xz") if args.packet.is_file() else None

def read(path):
    if archive:
        return archive.extractfile("class-facts/" + path).read()
    return (args.packet / path).read_bytes()

def digest(data):
    return hashlib.sha256(data).hexdigest()

def document(path):
    return json.loads(read(path))

manifest = document("lean-evidence-manifest.json")
listed = {row["path"]: row for row in manifest["files"]}
if archive:
    assert set(archive.getnames()) == {"class-facts/" + path for path in listed} | {
        "class-facts/lean-evidence-manifest.json"}, "unexpected or missing archive members"
for path, row in listed.items():
    data = read(path)
    assert len(data) == row["bytes"], path
    assert digest(data) == row["sha256"], path

selected = manifest["selected"]
prepared = digest(read(selected["preparedWasm"]))
build = document(selected["buildManifest"])
result = document(selected["result"])
baseline = document("baseline/ic/result.json")
assert build["sourceUnchangedDuringBuild"] is True
assert build["wasmSha256"] == result["wasmSha256"] == selected["wasmSha256"] == prepared
baseline_build = document("baseline/artifacts/transient-probe.manifest.json")
assert baseline_build["sourceUnchangedDuringBuild"] is True
assert digest(read("baseline/artifacts/transient-probe.wasm")) == baseline["wasmSha256"]
assert baseline_build["wasmSha256"] == baseline["wasmSha256"]
assert result["status"] == baseline["status"] == "PASS"
assert result["runnerSha256"] == baseline["runnerSha256"]
assert digest(read("standalone-fixture/final-runner.mjs")) == result["runnerSha256"]
assert len(result["cases"]) == 11 and all(case["calls"] == 32 for case in result["cases"])
assert result["capacity"] == baseline["capacity"]
receipt = document(selected["sourceReceipt"])
for source in selected["sources"]:
    assert digest(read(source["snapshot"])) == source["sha256"]
    matched = [row for row in receipt if row["path"].endswith("/" + source["repositoryPath"])]
    assert len(matched) == 1 and matched[0]["sha256"] == source["sha256"]

compared = 0
for case, control in zip(result["cases"], baseline["cases"]):
    assert case["label"] == control["label"] and case["result"] == control["result"]
    label = case["label"]
    candidate_trace = json.loads(gzip.decompress(read(f"ic-v3/traces/{label}/trace.json.gz")))
    baseline_trace = json.loads(gzip.decompress(read(f"baseline/ic/traces/{label}/trace.json.gz")))
    for trace in [candidate_trace, baseline_trace]:
        assert not trace["truncated"] and int(trace["dropped_executions"]) == 0
        assert len(trace["executions"]) == 32
    for candidate, control in zip(candidate_trace["executions"], baseline_trace["executions"]):
        for field in ["accessed_pages", "dirty_pages", "wasm_memory_size", "page_access_instructions"]:
            assert candidate[field] == control[field], (label, field)
        compared += 1
queries = []
for prefix in ["ic-v3", "baseline/ic"]:
    trace = json.loads(gzip.decompress(read(prefix + "/traces/query-fence/trace.json.gz")))
    assert not trace["truncated"] and int(trace["dropped_executions"]) == 0
    assert len(trace["executions"]) == 32
    queries.append(trace["executions"])
for candidate, control in zip(*queries):
    for field in ["accessed_pages", "dirty_pages", "wasm_memory_size", "page_access_instructions"]:
        assert candidate[field] == control[field], ("query", field)

proof = document("proof/summary.json")
assert proof["status"] == "PASS" and proof["remainingOwnedRuns"] == 0
assert digest(read("proof/equality-trace.jsonl")) == proof["traceSha256"]
placement = document("placement.json")
regions = []
for symbol, size in [("CLASS_FACTS", placement["tableBytes"]),
                     ("RUNTIME_HEAP", placement["runtimeHeapBytes"])]:
    start = placement["symbols"][symbol]["address"]
    assert start // 65536 == (start + size - 1) // 65536
    regions.append(start // 65536)
assert regions[0] == regions[1]

reconstructed = 0
if args.repo:
    repo = args.repo.resolve()
    base = manifest["baseGit"]["commit"]
    tree = subprocess.check_output(["git", "-C", str(repo), "rev-parse", base + "^{tree}"],
                                   text=True).strip()
    assert tree == manifest["baseGit"]["tree"]
    with tempfile.TemporaryDirectory(prefix="class-facts-evidence-") as temporary:
        target = Path(temporary)
        for source in selected["sources"]:
            relative = source["repositoryPath"]
            data = subprocess.check_output(["git", "-C", str(repo), "show", base + ":" + relative])
            assert data == read("proof/baseline/transient.rs")
            path = target / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        patch = target / "candidate.patch"
        patch.write_bytes(read(selected["patch"]))
        subprocess.run(["git", "apply", "--check", str(patch)], cwd=target, check=True)
        subprocess.run(["git", "apply", str(patch)], cwd=target, check=True)
        for source in selected["sources"]:
            assert digest((target / source["repositoryPath"]).read_bytes()) == source["sha256"]
            reconstructed += 1
if archive:
    archive.close()
print(f"PASS: {len(listed)} file hashes; prepared Wasm/build/source/result receipts agree; "
      f"{compared} update and 32 query page sets match; "
      f"{reconstructed} source files reconstructed from pinned Git base.")
print("This verifies recorded evidence integrity; it runs no builds or behavior tests.")
