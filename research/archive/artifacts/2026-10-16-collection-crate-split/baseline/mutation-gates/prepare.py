#!/usr/bin/env python3
"""Copy identical fixture sources and bind dependencies to a frozen source tree."""
import argparse, hashlib, json, shutil
from pathlib import Path
parser = argparse.ArgumentParser()
parser.add_argument("label")
parser.add_argument("source", type=Path)
a = parser.parse_args()
root = Path(__file__).resolve().parent
source = a.source.resolve()
repo = root.parents[4]
assert source.is_relative_to(repo), "source must be inside icrustmem"
assert a.label and all(c.isalnum() or c in "-_" for c in a.label), "invalid build label"
out = root / "builds" / a.label
if out.exists():
    raise SystemExit(f"Refusing to overwrite existing prepared source: {out}")
shutil.copytree(root / "fixture", out)
manifest = out / "canister/Cargo.toml"
manifest.write_text(manifest.read_text().replace("@SOURCE@", str(source)))
def hashes(directory):
    return {str(p.relative_to(directory)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(directory.rglob("*")) if p.is_file()}
record = {"label": a.label, "source": str(source), "fixture": hashes(root / "fixture"), "prepared": hashes(out)}
(out / "prepared.json").write_text(json.dumps(record, indent=2) + "\n")
print(out)
