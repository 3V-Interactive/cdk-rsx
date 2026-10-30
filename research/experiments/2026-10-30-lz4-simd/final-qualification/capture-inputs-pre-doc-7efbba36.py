#!/usr/bin/env python3
"""Read-only selected LZ4 source, SDK, fixture and host-runtime guard."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess


FACTORY = "7efbba3656565791ce11c20fe54a7d0ef33ec49f"
SDK = "d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b"


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args]).decode().strip()


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True,
                                    separators=(",", ":")).encode()).hexdigest()


def record(root, path):
    assert not path.is_symlink(), path
    data = path.read_bytes()
    return {"path": str(path.relative_to(root)), "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest()}


def tracked(root):
    raw = subprocess.check_output(["git", "-C", str(root), "ls-files", "-s", "-z"])
    inventory, files = [], []
    for entry in raw.split(b"\0"):
        if not entry:
            continue
        header, name = entry.decode().split("\t", 1)
        mode, object_id, stage = header.split()
        path = root / name
        assert stage == "0", (name, stage)
        materialized = path.is_file()
        inventory.append({"path": name, "mode": mode, "object": object_id,
                          "materialized": materialized})
        if materialized:
            files.append(record(root, path))
    return inventory, files


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--allow-missing-runtime", action="store_true",
                    help="preparation snapshot only; never a qualification guard")
args = parser.parse_args()
root = args.source.absolute()
sdk = root / "cdk-rsx"
assert root.resolve() == root
assert git(root, "rev-parse", "--show-toplevel") == str(root)
assert git(sdk, "rev-parse", "--show-toplevel") == str(sdk)
assert git(root, "rev-parse", "HEAD") == FACTORY
assert git(sdk, "rev-parse", "HEAD") == SDK
assert not git(root, "status", "--porcelain")
assert not git(sdk, "status", "--porcelain")
gitlink = git(root, "ls-tree", "HEAD", "cdk-rsx")
index_gitlink = git(root, "ls-files", "-s", "cdk-rsx")
assert gitlink == f"160000 commit {SDK}\tcdk-rsx", gitlink
assert index_gitlink == f"160000 {SDK} 0\tcdk-rsx", index_gitlink
assert not args.output.exists(), args.output
factory_inventory, factory = tracked(root)
sdk_inventory, sdk_files = tracked(sdk)
generated = sorted(p for p in (root / "tests/pocketic/.generated").glob("wire-*")
                   if p.is_file())
runtime_present = {p.name for p in generated} >= {"wire-codec.mjs", "wire-runtime.mjs"}
assert args.allow_missing_runtime or runtime_present, "generated host runtime absent"
fixtures = [root / name for name in (
    "rrt/tools/fourcans-lifecycle.mjs", "rrt/tools/callback-safety.mjs",
    "rrt/tools/callback-safety-logs.mjs", "tests/pocketic/session.mjs",
    "tests/pocketic/strict-tick.mjs", "tests/pocketic/verify-build.mjs",
    "tests/pocketic/wire-client.mjs", "tests/pocketic/wire-runtime.mjs",
    "tests/pocketic/package-lock.json", "rrt/bench/fourcans-rsx/package-lock.json")]
fixtures.extend(p for p in (root / "rrt/tests/callback-probe").rglob("*")
                if p.is_file() and "target" not in p.parts)
source = {"factory": factory, "sdk": sdk_files}
inventory = {"factory": factory_inventory, "sdk": sdk_inventory}
guard = {
    "format": "lz4-simd-final-qualification-inputs-v1",
    "recorded_at": datetime.now(timezone.utc).isoformat(),
    "qualification_guard": not args.allow_missing_runtime,
    "source_root": str(root), "sdk_root": str(sdk),
    "factory": FACTORY, "sdk": SDK,
    "factory_status": git(root, "status", "--porcelain"),
    "sdk_status": git(sdk, "status", "--porcelain"),
    "sdk_gitlink": gitlink, "sdk_index_gitlink": index_gitlink,
    "source_counts": {"factory": len(factory), "sdk": len(sdk_files)},
    "tracked_counts": {"factory": len(factory_inventory), "sdk": len(sdk_inventory)},
    "source_sha256": digest(source), "inventory_sha256": digest(inventory),
    "source": source, "tracked_inventory": inventory,
    "generated_host_runtime_present": runtime_present,
    "generated_host_runtime": [record(root, p) for p in generated],
    "fixtures": [record(root, p) for p in sorted(set(fixtures))],
}
args.output.write_text(json.dumps(guard, indent=2) + "\n")
print(json.dumps({key: guard[key] for key in (
    "factory", "sdk", "qualification_guard", "source_counts", "source_sha256",
    "inventory_sha256", "generated_host_runtime_present")}))
