#!/usr/bin/env python3
"""Compose author diffs onto the accepted optimization commit, without live edits."""
from pathlib import Path
import difflib
import hashlib
import json
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
ORIGINAL = "d8635bf"
ACCEPTED = "3c6aacb"
SHADOW = HERE / "merge-shadow"
QUALIFIED = "--qualified" in sys.argv
PREFIX = "combined-qualified" if QUALIFIED else "combined"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(*args, check=True):
    result = subprocess.run(["git", *args], cwd=REPO, capture_output=True, check=check)
    return result.stdout


def original(commit, path):
    result = subprocess.run(["git", "show", f"{commit}:{path}"], cwd=REPO, capture_output=True)
    if result.returncode:
        return None
    return result.stdout


def delta(path, before, after):
    return "".join(difflib.unified_diff(
        (before or b"").decode().splitlines(keepends=True),
        after.decode().splitlines(keepends=True),
        fromfile=f"a/{path}" if before is not None else "/dev/null",
        tofile=f"b/{path}",
    ))


sources = {
    str(path.relative_to(HERE / "overlay")): path
    for path in (HERE / "overlay").rglob("*") if path.is_file()
}
for owner in ["hash", "radix", "bloom"]:
    root = HERE.parent / owner
    for folder in ["src", "tests"]:
        for path in (root / folder).rglob("*"):
            if path.is_file():
                name = f"ver1/crates/cdk-rsx-collections/{path.relative_to(root)}"
                if name in sources:
                    raise RuntimeError(f"duplicate owner: {name}")
                sources[name] = path

if QUALIFIED:
    sources = {name: HERE / "native" / str(Path(name).relative_to("ver1"))
               for name in sources}

baseline = "".join(delta(path, original(ORIGINAL, path), source.read_bytes())
                   for path, source in sorted(sources.items()))
baseline_path = HERE / f"{PREFIX}-original.patch"
baseline_path.write_text(baseline)
# A read-only live check catches accidental overlapping production changes.
git("apply", "--check", str(baseline_path))

if SHADOW.exists():
    shutil.rmtree(SHADOW)
SHADOW.mkdir()
for path in sources:
    data = original(ACCEPTED, path)
    if data is not None:
        target = SHADOW / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
git("apply", "--directory=" + str(SHADOW.relative_to(REPO)), str(baseline_path))

combined = "".join(delta(path, original(ACCEPTED, path), (SHADOW / path).read_bytes())
                   for path in sorted(sources))
patch_path = HERE / f"{PREFIX}.patch"
patch_path.write_text(combined)
git("apply", "--check", str(patch_path))
manifest = {
    "author_base": git("rev-parse", ORIGINAL).decode().strip(),
    "apply_base": git("rev-parse", ACCEPTED).decode().strip(),
    "patch_sha256": sha(combined.encode()),
    "original_patch_sha256": sha(baseline.encode()),
    "inputs": {
        path: {"source": str(source.relative_to(REPO)),
               "source_sha256": sha(source.read_bytes()),
               "accepted_base_sha256": (sha(data) if (data := original(ACCEPTED, path)) is not None else None),
               "merged_sha256": sha((SHADOW / path).read_bytes())}
        for path, source in sorted(sources.items())
    },
    "note": "Apply combined.patch only. Full author overlay files are against an older base; the composed patch preserves accepted optimization changes.",
}
(HERE / f"{PREFIX}-manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
print(f"Frozen {len(sources)} files onto {ACCEPTED}; both patch applicability checks passed")
print(f"{PREFIX}.patch SHA256 {manifest['patch_sha256']}")
