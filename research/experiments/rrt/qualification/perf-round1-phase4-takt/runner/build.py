#!/usr/bin/env python3
"""Build four identical-source lifecycle fixtures with an auditable receipt."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
INPUTS = [ROOT / "rrt/examples/takt-probe", ROOT / "rrt/crates/cdk-rsx-takt",
          ROOT / "rrt/crates/cdk-rsx-reactor", ROOT / "ver1/crates"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--out-dir", type=Path, default=ROOT / "rrt/tmp/takt-native")
output = parser.parse_args().out_dir.resolve()
output.mkdir(parents=True, exist_ok=True)

def fingerprint():
    rows = {}
    for folder in INPUTS:
        for path in sorted(folder.rglob("*")):
            if path.is_file() and (path.suffix == ".rs" or path.name == "Cargo.toml"):
                rows[str(path.relative_to(ROOT))] = hashlib.sha256(path.read_bytes()).hexdigest()
    for name in ["rrt/Cargo.toml", "rrt/Cargo.lock", "ver1/Cargo.toml", "ver1/Cargo.lock",
                 "ver1/rust-toolchain.toml", "ver1/.cargo/config.toml",
                 "ver1/tools/build-app.py",
                 "rrt/tests/takt-ic/build.py"]:
        rows[name] = hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
    packed = json.dumps(rows, sort_keys=True, separators=(",", ":")).encode()
    return hashlib.sha256(packed).hexdigest(), rows

# Resolve the whole workspace before recording the source receipt. New independent
# examples can legitimately cause Cargo to refresh its lockfile on first use.
subprocess.run(["cargo", "metadata", "--manifest-path", "rrt/Cargo.toml", "--no-deps", "--format-version", "1"], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
before, files = fingerprint()
(output / "source-before.json").write_text(json.dumps(files, indent=2)+"\n")
artifacts = []
for name, features in [("v1", None), ("v2", "revision-two"), ("bad", "incompatible"), ("changed", "changed-definition")]:
    destination = output / name
    command = [sys.executable, "ver1/tools/build-app.py", "--manifest-path", "rrt/examples/takt-probe/Cargo.toml", "--package", "rrt-takt-probe", "--out-dir", str(destination), "--locked"]
    if features:
        command += ["--features", features]
    with (output / f"build-{name}.log").open("w") as log:
        subprocess.run(command, cwd=ROOT, check=True, stdout=log, stderr=subprocess.STDOUT)
    after, after_files = fingerprint()
    if after != before:
        delta = {path: {"before": files.get(path), "after": after_files.get(path)}
                 for path in files.keys() | after_files.keys()
                 if files.get(path) != after_files.get(path)}
        (output / "source-after.json").write_text(json.dumps(after_files, indent=2)+"\n")
        (output / "source-delta.json").write_text(json.dumps(delta, indent=2)+"\n")
        raise RuntimeError(f"Inputs changed during {name}: {list(delta)}; exact hashes saved in {output / 'source-delta.json'}")
    wasm = destination / "rrt-takt-probe.wasm"
    artifacts.append({"fixture": name, "features": features, "path": str(wasm.relative_to(ROOT)), "bytes": wasm.stat().st_size, "sha256": hashlib.sha256(wasm.read_bytes()).hexdigest()})
    print(f"built {name}: {artifacts[-1]['bytes']} bytes", flush=True)
receipt = {"source_sha256": before, "source_file_count": len(files), "source_files": files,
           "source_unchanged_during_build": True, "artifacts": artifacts}
(output / "build-receipt.json").write_text(json.dumps(receipt, indent=2)+"\n")
print("All four canonical fixtures share the same source receipt.", flush=True)
