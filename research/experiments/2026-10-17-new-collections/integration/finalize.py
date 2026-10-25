#!/usr/bin/env python3
"""Freeze the reviewed API delta after the qualified snapshot was applied."""
from pathlib import Path
import difflib
import hashlib
import json
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
SHADOW = HERE / "merge-shadow"
qualified = json.loads((HERE / "combined-qualified-manifest.json").read_text())


def sha(data):
    return hashlib.sha256(data).hexdigest()


def old(commit, name):
    result = subprocess.run(["git", "show", f"{commit}:{name}"], cwd=REPO, capture_output=True)
    return None if result.returncode else result.stdout


def delta(name, before, after):
    return "".join(difflib.unified_diff(
        (before or b"").decode().splitlines(keepends=True), after.decode().splitlines(keepends=True),
        fromfile=f"a/{name}" if before is not None else "/dev/null", tofile=f"b/{name}"))


sources = {str(p.relative_to(HERE / "overlay")): p
           for p in (HERE / "overlay").rglob("*") if p.is_file()}
for owner in ["hash", "radix", "bloom"]:
    root = HERE.parent / owner
    for folder in ["src", "tests"]:
        for path in (root / folder).rglob("*"):
            if path.is_file():
                sources[f"ver1/crates/cdk-rsx-collections/{path.relative_to(root)}"] = path
assert set(sources) == set(qualified["inputs"])
changes = {}
for name, source in sorted(sources.items()):
    native = HERE / "native" / str(Path(name).relative_to("ver1"))
    assert sha(native.read_bytes()) == qualified["inputs"][name]["source_sha256"]
    if native.read_bytes() != source.read_bytes():
        changes[name] = (native.read_bytes(), source.read_bytes())
followup = "".join(delta(name, before, after) for name, (before, after) in changes.items())
followup_path = HERE / "api-followup.patch"
followup_path.write_text(followup)
subprocess.run(["git", "apply", "--check", str(followup_path)], cwd=REPO, check=True)

# Reconstruct the selected base and initial qualified patch only in the shadow.
if SHADOW.exists():
    shutil.rmtree(SHADOW)
SHADOW.mkdir()
for name in sources:
    data = old(qualified["apply_base"], name)
    if data is not None:
        path = SHADOW / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
for patch in [HERE / "combined-qualified.patch", followup_path]:
    subprocess.run(["git", "apply", "--directory=" + str(SHADOW.relative_to(REPO)), str(patch)], cwd=REPO, check=True)
combined = "".join(delta(name, old(qualified["apply_base"], name), (SHADOW / name).read_bytes())
                   for name in sorted(sources))
(HERE / "combined.patch").write_text(combined)
manifest = {
    "author_base": qualified["author_base"], "apply_base": qualified["apply_base"],
    "patch_sha256": sha(combined.encode()), "qualified_patch_sha256": qualified["patch_sha256"],
    "followup_patch_sha256": sha(followup.encode()), "followup_files": list(changes),
    "inputs": {name: {"source": str(source.relative_to(REPO)), "source_sha256": sha(source.read_bytes()),
                      "merged_sha256": sha((SHADOW / name).read_bytes())}
               for name, source in sorted(sources.items())},
    "qualification": "Native receipt covers qualified snapshot. Canonical tests must cover the scoped Hash API followup and accepted optimization composition.",
}
(HERE / "combined-manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
print(f"Followup: {len(changes)} files, SHA256 {manifest['followup_patch_sha256']}")
print(f"Combined: {len(sources)} files, SHA256 {manifest['patch_sha256']}")
