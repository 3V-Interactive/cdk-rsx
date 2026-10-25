#!/usr/bin/env python3
"""Verify compact evidence offline; optionally reconstruct changed files from Git."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("packet", nargs="?", type=Path, default=Path(__file__).resolve().parent,
                    help="extracted compact directory or lean-evidence.tar.xz")
parser.add_argument("--repo", type=Path, help="local Git repository containing the pinned base")
args = parser.parse_args()
archive = tarfile.open(args.packet, "r:xz") if args.packet.is_file() else None

def read(path):
    if archive:
        return archive.extractfile("compact/" + path).read()
    return (args.packet / path).read_bytes()

def digest(data):
    return hashlib.sha256(data).hexdigest()

manifest = json.loads(read("lean-evidence-manifest.json"))
listed = {row["path"]: row for row in manifest["files"]}
if archive:
    assert set(archive.getnames()) == {"compact/" + path for path in listed} | {
        "compact/lean-evidence-manifest.json"}, "unexpected or missing archive members"
for path, row in listed.items():
    data = read(path)
    assert len(data) == row["bytes"], path
    assert digest(data) == row["sha256"], path

selected = manifest["selected"]
prepared = digest(read(selected["preparedWasm"]))
assert prepared == selected["wasmSha256"]
build = json.loads(read(selected["buildManifest"]))
result = json.loads(read(selected["result"]))
assert build["sourceUnchangedDuringBuild"] is True
assert build["wasmSha256"] == result["wasmSha256"] == prepared
assert result["status"] == "PASS"
assert len(result["cases"]) == 11 and all(case["calls"] == 32 for case in result["cases"])
receipt = json.loads(read(selected["sourceReceipt"]))
for source in selected["sources"]:
    assert digest(read(source["snapshot"])) == source["sha256"]
    matched = [row for row in receipt if row["path"].endswith("/" + source["repositoryPath"])]
    assert len(matched) == 1 and matched[0]["sha256"] == source["sha256"]

reconstructed = 0
if args.repo:
    repo = args.repo.resolve()
    base = manifest["baseGit"]["commit"]
    tree = subprocess.check_output(["git", "-C", str(repo), "rev-parse", base + "^{tree}"],
                                   text=True).strip()
    assert tree == manifest["baseGit"]["tree"]
    with tempfile.TemporaryDirectory(prefix="compact-evidence-") as temporary:
        target = Path(temporary)
        for source in selected["sources"]:
            relative = source["repositoryPath"]
            data = subprocess.check_output(["git", "-C", str(repo), "show", base + ":" + relative])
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
      f"{reconstructed} source files reconstructed from pinned Git base.")
print("This verifies evidence integrity and source reconstruction; it runs no builds or behavior tests.")
