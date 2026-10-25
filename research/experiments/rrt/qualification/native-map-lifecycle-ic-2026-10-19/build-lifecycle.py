#!/usr/bin/env python3
"""Canonical full builds of the three focused NativeMap lifecycle binaries."""
import argparse
import datetime
import gzip
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SDK = ROOT / "ver1"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sources():
    files = {Path(__file__).resolve()}
    for folder in (SDK / "crates", SDK / "tools", HERE.parent):
        files.update(p for p in folder.rglob("*") if p.is_file()
                     and p.suffix in {".rs", ".toml", ".lock", ".py", ".sh"}
                     and not {"target", "__pycache__"}.intersection(p.relative_to(folder).parts))
    files.update(SDK / name for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"))
    return {str(p.relative_to(ROOT)): p.read_text() for p in sorted(files)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--target", type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    before = sources()
    blob = gzip.compress(json.dumps(before, sort_keys=True).encode(), mtime=0)
    (out / "source.json.gz").write_bytes(blob)
    receipt = {"scope": "Full canonical native descriptor + wasm64 builds; reviewed e757 NativeMap on phase4 Store and focused lifecycle fixture sources",
               "base": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
               "captured_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
               "snapshot_sha256": sha(blob), "source_files": len(before),
               "sources": {name: sha(data.encode()) for name, data in before.items()},
               "status": "building", "artifacts": []}
    env = dict(os.environ, CARGO_TARGET_DIR=str(args.target.resolve()), CARGO_BUILD_JOBS="16", CARGO_INCREMENTAL="0")
    try:
        for name, features in (("v1", []), ("replacement", ["replacement-binary"]), ("incompatible", ["incompatible"])):
            artifact = out / name
            command = [sys.executable, str(SDK / "tools/build-app.py"), "--manifest-path",
                       str(HERE.parent / "Cargo.toml"), "--package", "native-map-screen-canister", "--name", "native-map-lifecycle",
                       "--locked", "--offline", "--out-dir", str(artifact)]
            if features:
                command += ["--features", ",".join(features)]
            start = time.monotonic()
            with (out / f"{name}.log").open("w") as log:
                subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
            after = sources()
            changed = [key for key in before.keys() | after.keys() if before.get(key) != after.get(key)]
            if changed:
                raise RuntimeError(f"source changed during canonical builds: {changed}")
            wasm = artifact / "native-map-lifecycle.wasm"
            did = artifact / "native-map-lifecycle.did"
            bindings = subprocess.check_output(["didc", "bind", str(did), "--target", "js"])
            (artifact / "bindings.mjs").write_bytes(bindings)
            row = {"revision": name, "features": features, "command": command,
                   "wall_seconds": time.monotonic() - start,
                   "wasm_sha256": sha(wasm.read_bytes()), "wasm_bytes": wasm.stat().st_size,
                   "did_sha256": sha(did.read_bytes())}
            receipt["artifacts"].append(row)
            print(json.dumps(row), flush=True)
        assert len({row["wasm_sha256"] for row in receipt["artifacts"]}) == 3
        assert len({row["did_sha256"] for row in receipt["artifacts"]}) == 1
        receipt.update(status="built_with_unchanged_sources", source_unchanged=True)
    except BaseException as error:
        receipt.update(status="failed", error=str(error))
        raise
    finally:
        (out / "build-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
