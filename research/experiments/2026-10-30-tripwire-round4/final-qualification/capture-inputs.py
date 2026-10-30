#!/usr/bin/env python3
"""Read-only source/fixture/runtime guard for the final actual IC fixtures."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args]).decode().strip()


def record(root, path):
    assert not path.is_symlink(), path
    data = path.read_bytes()
    return {"path": str(path.relative_to(root)), "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest()}


def tracked(root):
    files = subprocess.check_output(["git", "-C", str(root), "ls-files", "-z"])
    return [record(root, root / name.decode()) for name in files.split(b"\0")
            if name and (root / name.decode()).is_file()]


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
root = args.source.absolute()
sdk = root / "cdk-rsx"
assert root.resolve() == root
assert git(root, "rev-parse", "--show-toplevel") == str(root)
assert git(sdk, "rev-parse", "--show-toplevel") == str(sdk)
assert not git(root, "status", "--porcelain")
assert not git(sdk, "status", "--porcelain")
assert not args.output.exists(), args.output
factory, sdk_files = tracked(root), tracked(sdk)
generated = sorted((root / "tests/pocketic/.generated").glob("wire-*"))
assert {p.name for p in generated} >= {"wire-codec.mjs", "wire-runtime.mjs"}
fixtures = [root / name for name in (
    "rrt/tools/fourcans-lifecycle.mjs", "rrt/tools/callback-safety.mjs",
    "rrt/tools/callback-safety-logs.mjs", "tests/pocketic/session.mjs",
    "tests/pocketic/verify-build.mjs", "tests/pocketic/wire-client.mjs")]
fixtures.extend(p for p in (root / "rrt/tests/callback-probe").rglob("*")
                if p.is_file() and "target" not in p.parts)
source = {"factory": factory, "sdk": sdk_files}
guard = {
    "format": "tripwire-r4-final-qualification-inputs-v1",
    "recorded_at": datetime.now(timezone.utc).isoformat(),
    "source_root": str(root), "sdk_root": str(sdk),
    "factory": git(root, "rev-parse", "HEAD"),
    "sdk": git(sdk, "rev-parse", "HEAD"),
    "sdk_gitlink": git(root, "ls-tree", "HEAD", "cdk-rsx"),
    "source_counts": {"factory": len(factory), "sdk": len(sdk_files)},
    "source_sha256": hashlib.sha256(json.dumps(source, sort_keys=True,
                                              separators=(",", ":")).encode()).hexdigest(),
    "source": source,
    "generated_host_runtime": [record(root, p) for p in generated if p.is_file()],
    "fixtures": [record(root, p) for p in sorted(set(fixtures))],
}
args.output.write_text(json.dumps(guard, indent=2) + "\n")
print(json.dumps({key: guard[key] for key in (
    "factory", "sdk", "source_counts", "source_sha256")}))
