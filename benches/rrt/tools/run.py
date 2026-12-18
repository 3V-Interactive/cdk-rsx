#!/usr/bin/env python3
"""Run the fixed ordinary Heavy16 workload with unchanged-source and trace guards."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[3]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def records(value):
    if isinstance(value, dict):
        if isinstance(value.get("path"), str) and isinstance(value.get("sha256"), str):
            yield value
        for child in value.values():
            yield from records(child)
    elif isinstance(value, list):
        for child in value:
            yield from records(child)


def dependency_inputs(package, name, wanted):
    """Pin an exact registry version or the complete frozen local package."""
    metadata = (package / "node_modules" / name / "package.json").resolve()
    assert metadata.is_file(), f"install or link pinned {name} in {package}; do not use Bun auto-install"
    installed = json.loads(metadata.read_text())
    assert installed["name"] == name, f"installed package name differs: {name}"
    entry = {"name": name, "version": installed["version"],
             "path": str(metadata), "sha256": digest(metadata)}
    if wanted.startswith("file:"):
        expected = (package / wanted.removeprefix("file:")).resolve(strict=True)
        expected_metadata = json.loads((expected / "package.json").read_text())
        assert expected_metadata["name"] == name, f"local package name differs: {name}"
        assert installed["version"] == expected_metadata["version"], f"local package version differs: {name}"
        def package_files(root):
            # npm installs nested dependencies separately from package source.
            return {path.relative_to(root): path for path in root.rglob("*")
                    if path.is_file() and path.relative_to(root).parts[0] != "node_modules"}
        source_files = package_files(expected)
        installed_files = package_files(metadata.parent)
        assert source_files.keys() == installed_files.keys(), f"local package file set differs: {name}"
        inputs = {}
        for relative, source_file in sorted(source_files.items()):
            actual_file = installed_files[relative]
            assert source_file.read_bytes() == actual_file.read_bytes(), f"local package content differs: {name}/{relative}"
            for path in (source_file, actual_file):
                inputs[str(path)] = {"path": str(path), "sha256": digest(path)}
        entry["local_source"] = str(expected)
        entry["inputs"] = list(inputs.values())
    else:
        assert installed["version"] == wanted, f"{name}: installed {installed['version']}, expected {wanted}"
    return entry


def host_dependencies(source):
    """Reject Bun cache fallback before creating any canisters."""
    installed = []
    for relative in ("benches/rrt", "tests/pocketic"):
        package = source / relative
        wanted = json.loads((package / "package.json").read_text())["dependencies"]
        for name, requirement in wanted.items():
            installed.append({"package": relative, **dependency_inputs(package, name, requirement)})
    return installed



def runtime_input(manifest, environment):
    runtime = Path(manifest["wireRuntime"]["module"]["path"])
    codec = Path(manifest["wireRuntime"]["codec"]["path"])
    assert runtime.is_absolute() and runtime.name == "wire-runtime.mjs", "invalid runtime module"
    assert codec == runtime.with_name("wire-codec.mjs"), "runtime codec must share its module directory"
    selected = environment.get("CDK_RSX_WIRE_RUNTIME")
    if selected:
        assert Path(selected).is_absolute() and Path(selected).resolve() == runtime.resolve(), "selected runtime differs from artifact"
    return runtime.resolve()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifact", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--source-root", default=ROOT, type=Path)
    parser.add_argument("--source-revision", help="40-hex provenance revision for an independently pinned frozen source copy")
    args = parser.parse_args()
    if args.source_revision is not None and not re.fullmatch(r"[0-9a-f]{40}", args.source_revision):
        parser.error("--source-revision must be a full lowercase 40-hex revision")
    source, artifact, output = args.source_root.resolve(), args.artifact.resolve(), args.output.resolve()
    sdk = source / "cdk-rsx"
    manifest_path = artifact / "manifest.json"
    manifest = json.loads(manifest_path.read_text())
    assert manifest["app"] == "rrt"
    assert manifest["format"] == "rrt-typed-root-artifacts-v1"
    assert manifest["package"] == "rrt-fourcans-canister"
    images = ([], ["recorded-owner"], ["nested-owners", "recorded-owner"],
              ["tripwire"], ["tripwire", "tripwire-workload"])
    assert manifest["features"] in images, "select one exact benchmark codec image"
    wasm_sha256 = manifest["wasmSha256"]
    assert manifest["sourceUnchangedDuringBuild"] is True
    dependencies = host_dependencies(source)
    pinned = {row["path"]: row["sha256"] for row in records(manifest)}
    for path, expected in pinned.items():
        assert digest(path) == expected, f"changed build input/output: {path}"
    pinned[str(manifest_path)] = digest(manifest_path)
    for dependency in dependencies:
        for row in records(dependency):
            pinned[row["path"]] = row["sha256"]
    # The benchmark archives these exact source bytes. Keep both compile inputs
    # and its complete host harness fixed through final maintenance inspection.
    for directory in ("benches/rrt/host", "benches/rrt/support"):
        for path in (source / directory).glob("*.mjs"):
            pinned[str(path)] = digest(path)
    for relative in ("tests/pocketic/reactor-wire.mjs",
                     "tests/pocketic/rechain-verification.mjs",
                     "benches/rrt/package.json",
                     "benches/rrt/package-lock.json",
                     "benches/rrt/tools/audit.mjs", "tests/pocketic/session.mjs",
                     "tests/pocketic/strict-tick.mjs", "tests/pocketic/resources.mjs",
                     "tests/pocketic/verify-build.mjs", "tests/pocketic/instruction-profile.mjs",
                     "tests/pocketic/native-memory-trace.mjs", "tests/pocketic/wire-client.mjs",
                     "tests/pocketic/package.json",
                     "tests/pocketic/package-lock.json"):
        pinned[str(source / relative)] = digest(source / relative)
    runtime = runtime_input(manifest, os.environ)
    pinned[str(source / "tests/pocketic/wire-runtime.mjs")] = digest(source / "tests/pocketic/wire-runtime.mjs")
    pinned[str(Path(__file__).resolve())] = digest(Path(__file__))
    audit = Path(__file__).with_name("audit.mjs").resolve()
    for path in (audit, audit.with_name("artifact.mjs")):
        pinned[str(path)] = digest(path)
    runner = source / "benches/rrt"
    server = manifest["server"]
    command = ["bun", "host/benchmark.mjs", "--canisters=16", "--workload=heavy", "--rates=1000",
        "--arrival-rounds=30", "--round-ms=600", "--batches=1024", "--budget=500000000",
        "--concurrency=4096", "--callbacks=40", "--batch-bytes=1900000", "--max-rounds=1000",
        "--topology=same", "--memory-tracing=true", "--trace-scope=complete",
        f"--pocket-ic={server['path']}", f"--build-dir={artifact}",
        f"--build-manifest={manifest_path}", f"--expected-wasm-sha256={wasm_sha256}",
        f"--results-dir={output}"]
    output.mkdir(parents=True, exist_ok=False)
    launch = {"command": command, "cwd": str(runner), "manifest_sha256": digest(manifest_path),
        "wasm_sha256": wasm_sha256, "server_sha256": server["sha256"], "source_before": pinned,
        "wire_runtime": str(runtime), "server_url": os.environ.get("RRT_PIC_SERVER_URL"), "runner_sha256": digest(Path(__file__)),
        "host_dependencies": dependencies, "source_root": str(source),
        "source_commit": args.source_revision or subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip(),
        "source_revision_origin": "explicit-frozen-source" if args.source_revision else "git-head",
        "auditor": {"path": str(audit), "sha256": digest(audit)}}
    (output / "launch.json").write_text(json.dumps(launch, indent=2) + "\n")
    started = time.monotonic()
    with (output / "process.log").open("w") as log:
        process = subprocess.run(command, cwd=runner,
            env={**os.environ, "TAKT_BUILD_DIR": str(artifact), "CDK_RSX_WIRE_RUNTIME": str(runtime)}, stdout=log, stderr=subprocess.STDOUT)
    changed = [path for path, expected in pinned.items() if not Path(path).is_file() or digest(path) != expected]
    receipt = {"returncode": process.returncode, "source_unchanged": not changed, "changed_inputs": changed,
               "process_host_seconds": time.monotonic() - started, "runner_sha256": digest(Path(__file__))}
    (output / "process-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    if process.returncode:
        # Surface the child diagnostic in the harness task log and CI artifact.
        # The complete private log remains beside the unchanged run receipt.
        print((output / "process.log").read_text(errors="replace")[-32_768:], file=sys.stderr, flush=True)
    assert process.returncode == 0, f"Heavy16 failed (exit {process.returncode}); see {output / 'process.log'}"
    assert not changed, f"inputs changed during Heavy16: {changed}"
    with (output / "heavy16-audit.json").open("w") as report:
        subprocess.run(["node", str(audit), str(output), str(artifact)], cwd=source, check=True, stdout=report)
    print(output / "heavy16-audit.json")


if __name__ == "__main__":
    main()
