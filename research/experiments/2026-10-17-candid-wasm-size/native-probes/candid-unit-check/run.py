#!/usr/bin/env python3
"""Run upstream library unit tests in a frozen, private Candid workspace."""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


def hashes(root):
    result = {}
    for crate in ("candid", "candid_derive"):
        base = root / crate
        paths = list((base / "src").rglob("*.rs"))
        paths.extend(base / name for name in (
            "Cargo.toml", "Cargo.toml.orig", "LICENSE", ".cargo_vcs_info.json"
        ))
        for path in sorted(paths):
            if path.is_file():
                result[str(path.relative_to(root))] = hashlib.sha256(path.read_bytes()).hexdigest()
    return result


def run_logged(command, path, env):
    print("Running:", " ".join(command), flush=True)
    with path.open("w") as log:
        process = subprocess.Popen(command, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True, env=env)
        for line in process.stdout:
            log.write(line)
            print(line, end="", flush=True)
        return process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch", action="store_true",
                        help="fetch the pinned dependency closure before offline tests")
    parser.add_argument("--keep-target", action="store_true",
                        help="retain the private build target after testing")
    args = parser.parse_args()
    probe = Path(__file__).resolve().parent
    experiment = probe.parent.parent
    timestamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")
    output = experiment / "artifacts-candid-unit" / timestamp
    output.mkdir(parents=True)
    source = experiment / "vendor"
    initial_hashes = hashes(source)
    for crate in ("candid", "candid_derive"):
        shutil.copytree(source / crate, output / crate,
                        ignore=shutil.ignore_patterns("target"))
    if hashes(output) != initial_hashes or hashes(source) != initial_hashes:
        raise RuntimeError("active source changed while the frozen copy was created")
    shutil.copy2(probe / "workspace.toml", output / "Cargo.toml")
    shutil.copy2(probe / "Cargo.lock", output / "Cargo.lock")

    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(output / "target")
    env["CARGO_BUILD_JOBS"] = "2"
    manifest = str(output / "Cargo.toml")
    target = env["CARGO_BUILD_TARGET"]
    receipt = {
        "recorded_utc": timestamp,
        "compiler": subprocess.check_output(["rustc", "-Vv"], text=True),
        "cargo": subprocess.check_output(["cargo", "-V"], text=True).strip(),
        "target": target,
        "source_root": str(source),
        "frozen_root": str(output),
        "source_sha256": initial_hashes,
        "workspace_manifest_sha256": hashlib.sha256((output / "Cargo.toml").read_bytes()).hexdigest(),
        "lock_sha256": hashlib.sha256((output / "Cargo.lock").read_bytes()).hexdigest(),
        "probe_sha256": {name: hashlib.sha256((probe / name).read_bytes()).hexdigest()
                         for name in ("run.sh", "run.py", "workspace.toml", "Cargo.lock")},
        "cargo_home": env.get("CARGO_HOME"),
        "upstream_vcs": {crate: json.loads((output / crate / ".cargo_vcs_info.json").read_text())
                         for crate in ("candid", "candid_derive")},
        "scope": "Native upstream library unit tests only; no doctests, integration/protocol suite, Wasm or IC measurement.",
        "runs": [],
    }
    exit_code = 0
    try:
        if args.fetch:
            fetch_command = ["cargo", "fetch", "--locked", "--manifest-path", manifest,
                             "--target", target]
            code = run_logged(fetch_command, output / "fetch.log", env)
            receipt["fetch"] = {"command": fetch_command, "exit_code": code}
            if code:
                return code
        for label, features in (("default", []), ("default-value", ["--features", "value"])):
            command = ["cargo", "test", "--offline", "--locked", "--manifest-path", manifest,
                       "-p", "candid", "--lib", "-j", "2", *features]
            log = output / f"{label}.log"
            code = run_logged(command, log, env)
            text = log.read_text()
            match = re.search(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;", text)
            result = {"features": ["default"] + (["value"] if features else []),
                      "command": command, "exit_code": code, "log": log.name}
            if match:
                result.update(status=match[1], passed=int(match[2]),
                              failed=int(match[3]), ignored=int(match[4]))
            receipt["runs"].append(result)
            exit_code = exit_code or code
        metadata_command = [
            "cargo", "metadata", "--offline", "--locked", "--format-version", "1",
            "--filter-platform", target, "--manifest-path", manifest, "--features", "value"
        ]
        receipt["metadata_command"] = metadata_command
        metadata = json.loads(subprocess.check_output(metadata_command, text=True, env=env))
        nodes = {node["id"]: node["features"] for node in metadata["resolve"]["nodes"]}
        receipt["packages"] = [
            {key: package[key] for key in ("name", "version", "source", "manifest_path")}
            | {"features": nodes[package["id"]]}
            for package in metadata["packages"]
            if package["name"] in ("candid", "candid_derive", "serde", "serde_core",
                                   "bincode", "rand", "serde_cbor", "serde_json")
        ]
        if hashes(output) != initial_hashes:
            raise RuntimeError("frozen source changed during tests")
    finally:
        receipt["private_target_removed"] = not args.keep_target
        if not args.keep_target:
            shutil.rmtree(output / "target", ignore_errors=True)
        (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
        print(f"Receipt: {output / 'receipt.json'}", flush=True)
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
