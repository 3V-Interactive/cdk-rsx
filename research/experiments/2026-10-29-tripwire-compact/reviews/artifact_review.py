#!/usr/bin/env python3
"""Read-only review of a published canonical Fourcans artifact.

Writes only the explicitly requested reviewer JSON. No build, Cargo, server or
canister action is performed. Embedded source policies are not wire schemas.
"""

import argparse
import base64
import gzip
import hashlib
import json
from pathlib import Path
import subprocess


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    return json.loads(path.read_text())


def check_file(path, receipt):
    data = path.read_bytes()
    assert len(data) == receipt["bytes"], path
    assert sha(data) == receipt["sha256"], path
    return data


def command(args):
    result = subprocess.run([str(x) for x in args], capture_output=True, text=True)
    assert result.returncode == 0, (args, result.returncode, result.stderr, result.stdout)
    return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--factory", required=True)
    parser.add_argument("--sdk", required=True)
    parser.add_argument("--stage", required=True)
    args = parser.parse_args()
    root = args.artifacts
    manifest = read(root / "manifest.json")
    build = read(root / "reactor_cell.build.json")
    before = read(root / "reactor_cell.source-before.json")
    archive = json.loads(gzip.decompress((root / "reactor_cell.source-archive.json.gz").read_bytes()))
    assert manifest["commit"] == archive["commit"] == args.factory
    assert manifest["sourceUnchangedDuringBuild"] is True
    assert build["source_unchanged_during_build"] is True
    assert build["target"] == "wasm64-unknown-unknown"
    assert manifest["canonicalBuild"] == build
    for receipt in manifest["outputs"]:
        check_file(Path(receipt["path"]), receipt)
    sums = (root / "reactor_cell.SHA256SUMS").read_text().splitlines()
    for line in sums:
        expected, name = line.split(maxsplit=1)
        assert sha((root / name).read_bytes()) == expected, name
    assert sha((root / "reactor_cell.wasm").read_bytes()) == manifest["wasmSha256"]
    source_root = Path(archive["recorded_build_root"])
    source_receipts = {x["path"]: x for x in manifest["sources"]}
    assert source_receipts == {x["path"]: x for x in before}
    assert len(source_receipts) == len(archive["files"]) == build["source_files"]
    sdk_files = 0
    for item in archive["files"]:
        path = source_root / item["path"]
        recorded = source_receipts[str(path)]
        data = base64.b64decode(item["contents_base64"], validate=True)
        assert item["bytes"] == recorded["bytes"] == len(data), path
        assert item["sha256"] == recorded["sha256"] == sha(data), path
        assert path.read_bytes() == data, path
        sdk_files += item["path"].startswith("cdk-rsx/")
    gitlink = command(["git", "-C", source_root, "ls-tree", args.factory, "cdk-rsx"]).split()
    assert gitlink[0:2] == ["160000", "commit"], gitlink
    assert gitlink[2] == args.sdk, gitlink
    aliases = build["compatibility"]["aliases"]["entries"]
    assert aliases == []
    policies = read(root / "reactor_cell.policies.json")
    assert policies == read(root / "reactor_cell.raw.policies.json")
    assert all(x["identity"] == x["raw"] for x in policies["entries"])
    tool = root / "cdk-rsx-wasm"
    wasm = root / "reactor_cell.wasm"
    assert json.loads(command([tool, "inspect", wasm])) == read(root / "reactor_cell.inspect.json")
    assert json.loads(command([tool, "compatibility", wasm])) == policies
    wire_check = command([tool, "check-wire", wasm, root / "reactor_cell.wire.json"])
    memory = read(root / "reactor_cell.memory.json")
    assert memory["memory64"] is True
    assert memory["initial_memory_bytes"] == 16842752
    assert memory["address_limit"] == 6442450944
    assert memory["upgrade_option"] == "wasm_memory_persistence=keep"
    report = {
        "status": "PASS",
        "stage": args.stage,
        "scope": "Read-only actual canonical artifact/source/policy audit. No Cargo, build, server or canister run by reviewer.",
        "artifact_directory": str(root),
        "factory_commit": args.factory,
        "sdk_commit": args.sdk,
        "wasm_sha256": manifest["wasmSha256"],
        "wasm_bytes": (root / "reactor_cell.wasm").stat().st_size,
        "features": manifest["features"],
        "target": build["target"],
        "source_unchanged_during_build": True,
        "verified_manifest_outputs": len(manifest["outputs"]),
        "verified_canonical_hashes": len(sums),
        "verified_archived_source_before_manifest_live_files": len(source_receipts),
        "sdk_archived_files": sdk_files,
        "factory_gitlink_matches_sdk_commit": True,
        "source_alias_count": len(aliases),
        "embedded_policy_count": len(policies["entries"]),
        "all_policy_ids_equal_raw": True,
        "canonical_inspect_and_policy_extraction_match_saved": True,
        "canonical_check_wire": wire_check.strip(),
        "memory": memory,
        "artifact_receipts": {name: sha((root / name).read_bytes()) for name in [
            "manifest.json", "reactor_cell.build.json", "reactor_cell.source-archive.json.gz",
            "reactor_cell.memory.json", "reactor_cell.policies.json",
        ]},
        "frozen_measured_server_sha256": manifest["server"]["sha256"],
        "root_graph_evidence_limit": "Emitted metadata reports memory geometry/lifecycle and embedded source policies, not serialized physical graph nodes.",
        "pending": ["Complete workload trace and cycle-event audit"],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ["status", "stage", "wasm_sha256", "verified_manifest_outputs", "verified_canonical_hashes", "verified_archived_source_before_manifest_live_files", "source_alias_count", "embedded_policy_count"]}))


if __name__ == "__main__":
    main()
