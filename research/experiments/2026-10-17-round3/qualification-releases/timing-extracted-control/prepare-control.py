#!/usr/bin/env python3
"""Freeze the baseline Store/collections with the selected IC fixture unchanged."""
import hashlib
import io
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tarfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = Path(os.environ.get("RSX_ROUND3_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round3/qualification")).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts")
CONTROL = OUT / "control"
SOURCE = OUT / "control-source"
FIXTURE = HERE / "pooling-canister"
BASELINE = "1f0076f4e40a2863da31446490a54646f12af445"
# Preserve all declared members: inherited workspace metadata must resolve
# without rewriting the baseline manifest or leaving missing path dependencies.
PATHS = ["ver1/crates", "ver1/canisters", "ver1/examples/custom-collections", "ver1/tests",
         "ver1/Cargo.toml", "ver1/Cargo.lock",
         "ver1/.cargo/config.toml", "ver1/rust-toolchain.toml"]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def dump(path, value):
    with path.open("x") as stream:
        json.dump(value, stream, indent=2, sort_keys=True)
        stream.write("\n")


def verify_selected():
    subprocess.run([sys.executable, str(HERE / "freeze.py"), "verify"], check=True)
    manifest = json.loads((OUT / "sources.json").read_text())
    # Control compilation follows a completed selected build, never its scratch Wasm.
    artifacts = json.loads((OUT / "artifacts.json").read_text())
    for relative, expected in artifacts.items():
        assert digest(ROOT / relative) == expected, f"selected artifact changed: {relative}"
    for placement in ["retained", "stable"]:
        assert str((OUT / "wasm" / f"pooling-{placement}.wasm").relative_to(ROOT)) in artifacts
    return manifest


def fixture_files():
    result = {}
    for path in sorted(FIXTURE.rglob("*")):
        if {"target", ".git", "tmp"}.intersection(path.relative_to(FIXTURE).parts):
            continue
        assert not path.is_symlink(), f"fixture symlink: {path}"
        if path.is_file():
            result[str(path.relative_to(ROOT))] = digest(path)
    assert result
    return result


def prepare():
    selected = verify_selected()
    fixture = fixture_files()
    for relative, expected in fixture.items():
        assert selected.get(relative) == expected, f"fixture not selected/frozen: {relative}"
    assert subprocess.check_output(["git", "rev-parse", BASELINE], cwd=ROOT, text=True).strip() == BASELINE
    CONTROL.mkdir(exist_ok=False)
    SOURCE.mkdir(exist_ok=False)
    archive = subprocess.check_output(["git", "archive", BASELINE, "--", *PATHS], cwd=ROOT)
    baseline = {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as stream:
        for member in stream:
            if member.isdir():
                continue
            assert member.isfile(), f"unsupported baseline input: {member.name}"
            target = SOURCE / member.name
            assert target.resolve().is_relative_to(SOURCE)
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as output:
                output.write(stream.extractfile(member).read())
            target.chmod(member.mode & 0o777)
            baseline[member.name] = digest(target)
    for relative in ["ver1/.cargo/config.toml", "ver1/rust-toolchain.toml"]:
        assert baseline[relative] == selected[relative], f"control build profile differs: {relative}"
    for relative, expected in fixture.items():
        target = SOURCE / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as output:
            output.write((ROOT / relative).read_bytes())
        assert digest(target) == expected
    sources = {str(path.relative_to(ROOT)): digest(path)
               for path in sorted(SOURCE.rglob("*")) if path.is_file()}
    dump(CONTROL / "sources.json", sources)
    dump(CONTROL / "preparation.json", {
        "baseline_commit": BASELINE,
        "baseline_inputs": baseline,
        "fixture_inputs": fixture,
        "fixture_matches_selected_sources": True,
        "selected_sources_sha256": digest(OUT / "sources.json"),
        "selected_artifacts_sha256": digest(OUT / "artifacts.json"),
        "control_sources_sha256": digest(CONTROL / "sources.json"),
        "source_root": str(SOURCE.relative_to(ROOT)),
    })
    verify()


def verify():
    selected = verify_selected()
    preparation = json.loads((CONTROL / "preparation.json").read_text())
    assert preparation["baseline_commit"] == BASELINE
    for name in ["sources", "artifacts"]:
        assert digest(OUT / f"{name}.json") == preparation[f"selected_{name}_sha256"]
    assert digest(CONTROL / "sources.json") == preparation["control_sources_sha256"]
    sources = json.loads((CONTROL / "sources.json").read_text())
    actual = {str(path.relative_to(ROOT)): digest(path)
              for path in sorted(SOURCE.rglob("*")) if path.is_file()}
    assert actual == sources, "control source closure changed"
    assert fixture_files() == preparation["fixture_inputs"], "current fixture changed"
    for relative, expected in preparation["fixture_inputs"].items():
        assert selected.get(relative) == expected
        assert digest(SOURCE / relative) == expected
    for relative, expected in preparation["baseline_inputs"].items():
        assert digest(SOURCE / relative) == expected
    return sources


def artifacts():
    sources = verify()
    dependencies = {}
    for info in sorted((CONTROL / "wasm").glob("*.d")):
        words = shlex.split(info.read_text().replace("\\\n", "").splitlines()[0].split(": ", 1)[1])
        local = []
        for word in words:
            path = Path(word).resolve()
            if not path.is_relative_to(ROOT) or "target" in path.relative_to(ROOT).parts:
                continue
            relative = str(path.relative_to(ROOT))
            assert relative in sources, f"control compiler input not frozen: {relative}"
            assert digest(path) == sources[relative]
            local.append(relative)
        assert local, f"empty control compiler closure: {info}"
        dependencies[info.name] = sorted(set(local))
    assert set(dependencies) == {f"pooling-{placement}.d" for placement in ["retained", "stable"]}
    files = list((CONTROL / "wasm").iterdir())
    for placement in ["retained", "stable"]:
        for suffix in ["wasm", "did", "d", "inspect.json", "memory.json"]:
            assert (CONTROL / "wasm" / f"pooling-{placement}.{suffix}").is_file()
    files += [CONTROL / "cdk-rsx-wasm.bin", CONTROL / "toolchain.txt", CONTROL / "preparation.json"]
    assert (CONTROL / "toolchain.txt").read_bytes() == (OUT / "toolchain.txt").read_bytes()
    dump(CONTROL / "artifacts.json", {str(path.relative_to(ROOT)): digest(path)
                                    for path in sorted(files) if path.is_file()})
    dump(CONTROL / "compiler-inputs.json", dependencies)


if __name__ == "__main__":
    commands = {"prepare": prepare, "verify": verify, "artifacts": artifacts}
    if len(sys.argv) != 2 or sys.argv[1] not in commands:
        raise SystemExit("expected prepare, verify or artifacts")
    commands[sys.argv[1]]()
