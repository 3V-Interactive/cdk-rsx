#!/usr/bin/env python3
"""Qualify a canonical-path baseline build, then preserve it across source restore."""
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = Path(os.environ.get("RSX_ACCESS_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round4/access-qualification")).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts/2026-10-17-round4")
CONTROL = (OUT / "control").resolve()
SNAPSHOT = CONTROL / "source-snapshot"
FIXTURE = HERE / "access-canister"
BASELINE = "c2ae4faafac5f7b7628dd02a4d23709540953718"
PATHS = ["ver1/crates", "ver1/Cargo.toml", "ver1/Cargo.lock",
         "ver1/.cargo/config.toml", "ver1/rust-toolchain.toml",
         "ver1/tools/env.sh", "ver1/tools/wasm-retain/env.sh",
         "bench/tools/run-api-shards.py"]


def sha(content):
    return hashlib.sha256(content).hexdigest()


def digest(path):
    return sha(path.read_bytes())


def load(path):
    return json.loads(path.read_text())


def dump(path, value):
    with path.open("x") as stream:
        json.dump(value, stream, indent=2, sort_keys=True)
        stream.write("\n")


def fixture_files():
    files = {}
    for path in sorted(FIXTURE.rglob("*")):
        if {"target", ".git", "tmp"}.intersection(path.relative_to(FIXTURE).parts):
            continue
        assert not path.is_symlink(), f"fixture symlink: {path}"
        if path.is_file():
            files[str(path.relative_to(ROOT))] = digest(path)
    assert files
    return files


def baseline_files():
    archive = subprocess.check_output(["git", "archive", BASELINE, "--", *PATHS], cwd=ROOT)
    files = {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as stream:
        for member in stream:
            if member.isdir():
                continue
            assert member.isfile(), f"unsupported baseline input: {member.name}"
            files[member.name] = sha(stream.extractfile(member).read())
    assert files
    return files


def check_live(files):
    for relative, expected in files.items():
        assert digest(ROOT / relative) == expected, f"canonical baseline differs: {relative}"


def assert_baseline():
    baseline = baseline_files()
    check_live(baseline)
    CONTROL.mkdir(parents=True, exist_ok=False)
    dump(CONTROL / "preparation.json", {
        "baseline_commit": BASELINE,
        "baseline_inputs": baseline,
        "baseline_assertion": "canonical tracked compiler/library inputs equal git commit",
        "fixture_inputs": fixture_files(),
        "canonical_compiler_source_root": str(ROOT),
        "canonical_fixture_manifest": str(FIXTURE / "Cargo.toml"),
        "canonical_build_script": str(HERE / "build.sh"),
        "build_script_sha256": digest(HERE / "build.sh"),
        "control_build_uses_same_script_and_source_paths_as_selected": True,
    })


def archive_members(sources):
    receipt = load(CONTROL / "source-archive.json")
    assert receipt["source_manifest_sha256"] == digest(CONTROL / "sources.json")
    assert receipt["archive_sha256"] == digest(CONTROL / "source-snapshot.tar.gz")
    with tarfile.open(CONTROL / "source-snapshot.tar.gz", "r:gz") as archive:
        members = archive.getmembers()
        assert len(members) == len(sources)
        assert {member.name for member in members} == set(sources)
        for member in members:
            assert member.isfile()
            assert (SNAPSHOT / member.name).resolve().is_relative_to(SNAPSHOT)
            content = archive.extractfile(member).read()
            assert sha(content) == sources[member.name], member.name
            yield member.name, content


def capture():
    preparation = load(CONTROL / "preparation.json")
    check_live(preparation["baseline_inputs"])
    assert fixture_files() == preparation["fixture_inputs"]
    subprocess.run([sys.executable, str(HERE / "freeze.py"), "verify"], check=True,
                   env={**os.environ, "RSX_ACCESS_QUALIFICATION_OUT": str(CONTROL)})
    sources = load(CONTROL / "sources.json")
    dependencies = load(CONTROL / "compiler-inputs.json")
    assert set(dependencies) == {f"access-{p}.d" for p in ["retained", "stable"]}
    for paths in dependencies.values():
        for relative in paths:
            assert relative in sources
            if relative.startswith("ver1/"):
                assert sources[relative] == preparation["baseline_inputs"][relative]
    SNAPSHOT.mkdir(exist_ok=False)
    archived = {}
    for relative, content in archive_members(sources):
        assert digest(ROOT / relative) == sources[relative]
        target = SNAPSHOT / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as stream:
            stream.write(content)
        archived[str(target.relative_to(ROOT))] = sources[relative]
    dump(CONTROL / "archived-sources.json", archived)
    evidence = ["sources.json", "artifacts.json", "compiler-inputs.json", "source-archive.json",
                "source-snapshot.tar.gz", "archived-sources.json", "preparation.json"]
    dump(CONTROL / "capture.json", {
        "status": "complete",
        "baseline_commit": BASELINE,
        "canonical_inputs_verified_before_source_handoff": True,
        "captured_source_count": len(sources),
        "evidence_sha256": {name: digest(CONTROL / name) for name in evidence},
    })
    verify()


def verify():
    # Canonical libraries may now contain the selected candidate. Only the
    # fixture must remain byte-identical; baseline library checks use snapshots.
    preparation = load(CONTROL / "preparation.json")
    capture = load(CONTROL / "capture.json")
    assert preparation["baseline_commit"] == capture["baseline_commit"] == BASELINE
    for name, expected in capture["evidence_sha256"].items():
        assert digest(CONTROL / name) == expected, f"control evidence changed: {name}"
    assert fixture_files() == preparation["fixture_inputs"], "current fixture changed"
    assert digest(HERE / "build.sh") == preparation["build_script_sha256"]
    sources = load(CONTROL / "sources.json")
    expected = {str((SNAPSHOT / relative).relative_to(ROOT)): value
                for relative, value in sources.items()}
    assert load(CONTROL / "archived-sources.json") == expected
    actual = {str(path.relative_to(ROOT)): digest(path)
              for path in sorted(SNAPSHOT.rglob("*")) if path.is_file()}
    assert actual == expected, "archived control closure changed"
    for relative, expected_hash in preparation["fixture_inputs"].items():
        assert sources[relative] == expected_hash
    for relative, _ in archive_members(sources):
        if relative in preparation["baseline_inputs"]:
            assert sources[relative] == preparation["baseline_inputs"][relative]
    for relative, expected_hash in load(CONTROL / "artifacts.json").items():
        assert digest(ROOT / relative) == expected_hash, f"control artifact changed: {relative}"
    if (OUT / "sources.json").exists():
        selected = load(OUT / "sources.json")
        for relative, expected_hash in preparation["fixture_inputs"].items():
            assert selected[relative] == expected_hash, "selected fixture differs"


if __name__ == "__main__":
    commands = {"assert-baseline": assert_baseline, "capture": capture, "verify": verify}
    if len(sys.argv) != 2 or sys.argv[1] not in commands:
        raise SystemExit("expected assert-baseline, capture or verify")
    commands[sys.argv[1]]()
