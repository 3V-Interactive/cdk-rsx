#!/usr/bin/env python3
"""Freeze this campaign's local build inputs; check compiler dependency closure."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = Path(os.environ.get("RSX_ACCESS_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round4/access-qualification")).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts/2026-10-17-round4")
EXCLUDED = {"target", "tmp", "artifacts", "results", "reference", ".git"}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs():
    files = set()
    for directory in [ROOT / "ver1/crates", HERE]:
        for path in directory.rglob("*"):
            if EXCLUDED.intersection(path.relative_to(directory).parts):
                continue
            if path.is_file() and (path.suffix in {".rs", ".toml", ".lock", ".sh", ".py", ".json", ".did"}
                                   or (directory == HERE and path.suffix == ".md")):
                files.add(path)
    for relative in ["ver1/.cargo/config.toml", "ver1/rust-toolchain.toml",
                     "ver1/Cargo.lock", "ver1/Cargo.toml", "ver1/tools/env.sh",
                     "ver1/tools/wasm-retain/env.sh", "bench/tools/run-api-shards.py"]:
        files.add(ROOT / relative)
    for name in ["cdk-rsx", "cdk-rsx-management", "cdk-rsx-macros"]:
        files.add(ROOT / "ver1/crates" / name / "README.md")
    return {str(path.relative_to(ROOT)): digest(path) for path in sorted(files)}


def verify(manifest):
    for relative, expected in manifest.items():
        assert digest(ROOT / relative) == expected, f"changed frozen input: {relative}"


def main():
    command = sys.argv[1]
    path = OUT / "sources.json"
    if command == "freeze":
        OUT.mkdir(parents=True, exist_ok=True)
        with path.open("x") as stream:
            json.dump(inputs(), stream, indent=2)
            stream.write("\n")
    elif command == "verify":
        manifest = json.loads(path.read_text())
        verify(manifest)
        assert inputs() == manifest, "source closure changed"
    elif command == "artifacts":
        manifest = json.loads(path.read_text())
        verify(manifest)
        dependencies = {}
        for info in sorted((OUT / "wasm").glob("*.d")):
            words = shlex.split(info.read_text().replace("\\\n", "").splitlines()[0].split(": ", 1)[1])
            local = []
            for word in words:
                source = Path(word).resolve()
                if not source.is_relative_to(ROOT) or "target" in source.relative_to(ROOT).parts:
                    continue
                relative = str(source.relative_to(ROOT))
                assert relative in manifest, f"compiler input not frozen: {relative}"
                assert digest(source) == manifest[relative], f"changed compiler input: {relative}"
                local.append(relative)
            assert local, f"empty compiler input closure: {info}"
            dependencies[info.name] = sorted(set(local))
        assert len(dependencies) == 2, "two Wasm compiler input closures required"
        files = {str(p.relative_to(ROOT)): digest(p) for p in sorted((OUT / "wasm").iterdir()) if p.is_file()}
        for extra in [OUT / "runner.bin", OUT / "cdk-rsx-wasm.bin", OUT / "toolchain.txt"]:
            files[str(extra.relative_to(ROOT))] = digest(extra)
        (OUT / "artifacts.json").write_text(json.dumps(files, indent=2) + "\n")
        (OUT / "compiler-inputs.json").write_text(json.dumps(dependencies, indent=2) + "\n")
    else:
        raise SystemExit("expected freeze, verify or artifacts")


if __name__ == "__main__":
    main()
