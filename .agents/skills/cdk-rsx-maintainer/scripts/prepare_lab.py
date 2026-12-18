#!/usr/bin/env python3
"""Prepare independent consumer directories from a trusted local --cli --all-packages run."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
from shlex import quote
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[4]
# Reuse the gate's package roster and checksum checks without running or approving an upgrade.
gate = runpy.run_path(str(ROOT / "tests/tools/rehearse-sdk-upgrade-chain.py"))
read_json, record, require = gate["read_json"], gate["record"], gate["require"]


def check_stage(stage, revision):
    commit = gate["git"]("rev-parse", "--verify", "--end-of-options", revision + "^{commit}")
    cli = stage / "installed/bin/cdk-rsx"
    result = read_json(stage / "result.json")
    require(result["status"] == "PASS" and Path(result["cli"]) == cli, "Expected a passing CLI run at its original path")
    config = stage / "consumer-home/config.toml"
    sources = tomllib.loads(config.read_text())["source"]
    require(sources["crates-io"]["replace-with"] == "release-archives"
            and Path(sources["release-archives"]["directory"]) == stage / "vendor", "Wrong Cargo source")
    receipt = stage / "release-inputs.json"
    inputs = read_json(receipt)
    require(inputs["source_commit"] == commit, f"Expected {commit}, staged {inputs['source_commit']}")
    bundle = inputs["bundle"]
    require(record(stage / bundle["file"])["sha256"] == bundle["sha256"], "Tools bundle changed")
    version = next((p["version"] for p in inputs["sdk_packages"] if p["name"] == "cdk-rsx"), None)
    require(version, "Missing cdk-rsx in the staged package roster")
    release = gate["read_release"](stage, {
        "version": version, "inputs": record(receipt), "archives": "package-target/package",
        "builders": [record(cli)],
    }, commit)
    for package in release["packages"].values():
        archive = package["archive"]
        vendor = stage / "vendor" / Path(archive["path"]).stem
        hashes = read_json(vendor / ".cargo-checksum.json")
        require(hashes["package"] == archive["sha256"], f"Wrong vendored package {vendor.name}")
        for path, digest in hashes["files"].items():
            require(record(vendor / path)["sha256"] == digest, f"Changed file {vendor.name}/{path}")
    return release


def prepare(args):
    names = args.projects
    require(len(names) == len(set(names)) and all(re.fullmatch("[a-z][a-z0-9-]*", s) for s in names),
            "Give each project a unique lowercase slug")
    stage = args.stage.resolve(strict=True)
    release = check_stage(stage, args.revision)
    server = args.pocket_ic.resolve(strict=True)
    require(os.access(server, os.X_OK), "Select an executable PocketIC")
    release["pocket_ic"] = record(server)
    # A host loader override can mix incompatible libraries with the pinned Nix build.
    probe = subprocess.run([server, "--version"], capture_output=True, text=True)
    loader = ""
    if probe.returncode and "LD_LIBRARY_PATH" in os.environ:
        clean = os.environ.copy()
        del clean["LD_LIBRARY_PATH"]
        probe = subprocess.run([server, "--version"], capture_output=True, text=True, env=clean)
        loader = "unset LD_LIBRARY_PATH\n"
    require(probe.returncode == 0, f"PocketIC failed to start: {probe.stderr.strip()}")
    version = probe.stdout.strip()
    require(re.fullmatch(r"pocket-ic-server \d+\.\d+\.\d+\S*", version),
            f"Unexpected PocketIC version output from {server}")
    release["pocket_ic"]["version"] = version
    playground = ROOT / "playground"
    require(not playground.is_symlink(), "Expected the repository's own playground directory")
    playground.mkdir(exist_ok=True)
    lab = Path(tempfile.mkdtemp(prefix=f"rsx-{release['version']}-", dir=playground))
    (lab / "inputs.json").write_text(json.dumps(release, indent=2) + "\n")
    for name in names:
        project = lab / name
        project.mkdir()
        cache = lab / ".cache" / name
        for subdir in ("cargo", "target", "temp", "npm"):
            (cache / subdir).mkdir(parents=True)
        shutil.copyfile(stage / "consumer-home/config.toml", cache / "cargo/config.toml")
        (project / "env.sh").write_text(f"""# Source in a fresh Bash shell for this project.
{loader}export L={quote(str(project))} STAGE={quote(str(stage))} POCKET_IC_BIN={quote(str(server))}
export ARCHIVES="$STAGE/package-target/package"
export CARGO_HOME={quote(str(cache / 'cargo'))} CARGO_TARGET_DIR={quote(str(cache / 'target'))}
export TMPDIR={quote(str(cache / 'temp'))} npm_config_cache={quote(str(cache / 'npm'))}
export RUSTUP_AUTO_INSTALL=0 CARGO_NET_OFFLINE=true
unset RUSTUP_TOOLCHAIN RUSTFLAGS RUSTC RUSTDOC
source {quote(str(ROOT / 'tools/env.sh'))} || return 1
unset CARGO_BUILD_TARGET
export PATH="$STAGE/installed/bin:$PATH"
test "$(command -v cdk-rsx)" = "$STAGE/installed/bin/cdk-rsx" || return 1
test "$(cdk-rsx --version)" = {quote('cdk-rsx-cli ' + release['version'])} || return 1
cd "$L" || return 1
""")
        (project / "NOTES.md").write_text(f"""# {name} on SDK {release['version']}

Staged commit `{release['source_commit']}`. See [lab inputs](../inputs.json).

## Brief, phase and contracts

Who can act? Which owner enforces each invariant? Which state is
replayable, private or workflow progress? Record the tested boundary.

## Attempts in UTC

| Time | Command or user action | Expected and observed | Error, guide used, workaround or help |
| --- | --- | --- | --- |

## First build and first installed pass

## Scenarios, refusals, recovery and gaps

| Claim | Design or native bounds and witness | Installed observation | Remaining assumptions |
| --- | --- | --- | --- |

## Deliberate fault and first divergence

Keep the original expectation fixed. Record the mutation, the check that
caught it or missed it, and the result after restoring the behavior.

## Replay command, manifests, clients and reports

## Improvements for the next agent

| First obstacle | Guide or skill and heading | Suggested edit | Retest and help needed |
| --- | --- | --- | --- |
""")
    print(lab)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", type=Path, required=True)
    parser.add_argument("--pocket-ic", type=Path, required=True)
    parser.add_argument("--revision", default="HEAD", help="expected packaging commit, defaults to HEAD")
    parser.add_argument("projects", nargs="+")
    try:
        prepare(parser.parse_args())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Could not prepare rehearsal: {error}\n")
