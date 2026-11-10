#!/usr/bin/env python3
"""Record a just-built portable native GC/LOS reference and its source inputs.

Run in the same compiler environment as the build. This records the supplied
binary and current sources; it does not reconstruct or attest an earlier build.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess


ROOT = Path(__file__).resolve().parents[2]
SOURCES = {
    "equality8": ("garbled-circuit", "garbled-circuit"),
    "private-los": ("private-los", "private-los"),
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", choices=SOURCES, required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    flags = os.environ.get("RUSTFLAGS", "")
    tokens = shlex.split(flags)
    if not any(tokens[i:i + 2] == ["--cfg", "aes_force_soft"]
               or tokens[i] == "--cfg=aes_force_soft" for i in range(len(tokens))):
        parser.error("run after building with RUSTFLAGS containing --cfg aes_force_soft")
    binary = args.binary.resolve(strict=True)
    reference = args.reference.resolve(strict=True)
    json.loads(reference.read_text())
    algorithm, bench = SOURCES[args.suite]
    directories = {
        "cdk-rsx/ver1/crates/crypto/garbled-circuit", "cdk-rsx/ver1/crates/crypto/prg", "cdk-rsx/ver1/crates/crypto/aes",
        "cdk-rsx/ver1/crates/crypto/vendor/blake3", f"cdk-rsx/ver1/crates/crypto/{algorithm}",
        f"benches/crypto/{bench}",
    }
    paths = {ROOT / "cdk-rsx/ver1/Cargo.toml", ROOT / "cdk-rsx/ver1/Cargo.lock",
             ROOT / "benches/crypto/Cargo.toml", ROOT / "benches/crypto/Cargo.lock", Path(__file__).resolve()}
    for directory in directories:
        paths.update(p for p in (ROOT / directory).rglob("*")
                     if p.is_file() and not {".generated", "__pycache__"}.intersection(p.parts)
                     and p.suffix != ".pyc")
    receipt = {
        "portable_aes": True,
        "rustflags": flags,
        "rustc": command("rustc", "-vV"),
        "factory_commit": command("git", "-C", str(ROOT), "rev-parse", "HEAD"),
        "sdk_commit": command("git", "-C", str(ROOT / "cdk-rsx"), "rev-parse", "HEAD"),
        "binary": str(binary), "binary_sha256": sha(binary),
        "reference_sha256": sha(reference),
        "source_sha256": {str(p.relative_to(ROOT)): sha(p) for p in sorted(paths)},
        "source_scope": "Current local algorithm/fixture files, compiler and Cargo lock; registry dependencies are pinned by Cargo.lock, SDK by sdk_commit. Generate immediately after the build.",
        "scope": "Native semantic circuit checks and native/Wasm differential reference; not native timing, actual IC OT or full-protocol evidence.",
    }
    with args.out.open("x") as output:
        output.write(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
