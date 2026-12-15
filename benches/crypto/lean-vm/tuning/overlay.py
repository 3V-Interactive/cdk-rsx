#!/usr/bin/env python3
"""Stage private native prover experiments without patching Cargo's checkout or the IC workspace."""

import argparse
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tomllib

BENCH = Path(__file__).resolve().parents[1]
REV = "05d8a464e96ee79132fdfc3ca9323ea6b427f76f"
URL = "https://github.com/leanEthereum/leanVM.git"
SOURCE = f"git+{URL}?rev={REV}#{REV}"
PIN = f'git = "{URL}", rev = "{REV}"'
EXPERIMENTS = "crates/experimental_prover"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def stage(checkout, out, patches):
    # Extract the five experimental packages only. Both verification paths and
    # every shared upstream type still resolve to their original source IDs.
    out.mkdir(parents=True, exist_ok=False)
    upstream = out / "upstream"
    upstream.mkdir()
    data = subprocess.check_output(
        ["git", "-C", checkout, "archive", REV, "Cargo.toml", EXPERIMENTS]
    )
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        archive.extractall(upstream, filter="data")
    env = dict(os.environ, GIT_CEILING_DIRECTORIES=str(out.resolve()))
    for patch in patches:
        # Keep each delta confined to Rust sources under the experimental tree.
        cmd = ["git", "apply", "--whitespace=error", "-p1"]
        files = subprocess.check_output(cmd + ["--numstat", patch.resolve()],
                                        cwd=upstream, env=env, text=True)
        if not files or any(not re.fullmatch(
                rf"\d+\t\d+\t{EXPERIMENTS}/\w+/src/[\w/]+\.rs", row)
                for row in files.splitlines()):
            raise ValueError(f"unexpected prover patch paths in {patch}")
        subprocess.run(cmd + [patch.resolve()], cwd=upstream, env=env, check=True)

    manifest = upstream / "Cargo.toml"
    text = manifest.read_text()
    text = '[workspace]\nmembers = ["crates/experimental_prover/*"]\n' + text[text.index("resolver ="):]
    manifest.write_text(re.sub(r'path = "crates/\w+"', PIN, text))
    for path in (upstream / EXPERIMENTS).glob("*/Cargo.toml"):
        path.write_text(path.read_text().replace('path = "../../fiat_shamir_prover"', PIN))

    root = out / "worker"
    root.mkdir()
    for package in ("fixture", "execution", "verifier"):
        shutil.copytree(BENCH / package, root / package, ignore=shutil.ignore_patterns("__pycache__"))
    # The fixture's native rejection tests include one SDK test vector.
    vector = Path("cases/src/lean_sphincs/distinct.bin")
    (out / vector).parent.mkdir(parents=True)
    shutil.copyfile(BENCH.parent / vector, out / vector)
    manifest = root / "Cargo.toml"
    manifest.write_text((BENCH / "Cargo.toml").read_text().replace(', "canister"', '') +
                        f'\n[patch."{URL}"]\nexperimental_lean_vm_core = '
                        f'{{ path = "../upstream/{EXPERIMENTS}/lean_vm_core" }}\n')
    lock = root / "Cargo.lock"
    shutil.copyfile(BENCH / "Cargo.lock", lock)
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                    "--manifest-path", manifest], check=True, stdout=subprocess.DEVNULL)
    original = tomllib.loads((BENCH / "Cargo.lock").read_text())["package"]
    staged = tomllib.loads(lock.read_text())["package"]
    experiments = {p["name"] for p in original if p.get("source") == SOURCE
                   and p["name"].startswith("experimental_")}
    if len(experiments) != 5 or {p["name"] for p in staged if not p.get("source")} != (
            experiments | {"lean-vm-fixture", "lean-vm-execution", "lean-vm-verifier"}):
        raise ValueError("unexpected local packages")
    allowed = {(p["name"], p["version"], None if p["name"] in experiments else p.get("source"),
                p.get("checksum")) for p in original}
    for p in staged:
        if (p["name"], p["version"], p.get("source"), p.get("checksum")) not in allowed:
            raise ValueError(f"unexpected package {p['name']}")
    identity = {"upstream": REV, "patches": [digest(p) for p in patches],
                "lock": digest(lock), "manifest": digest(manifest)}
    (out / "overlay.json").write_text(json.dumps(identity, indent=2) + "\n")
    print(manifest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="local git checkout containing the pinned leanVM revision")
    parser.add_argument("out", type=Path, help="new directory under ignored scratch")
    parser.add_argument("patch", nargs="*", type=Path, help="ordered local unified diffs")
    args = parser.parse_args()
    stage(args.checkout, args.out, args.patch)
