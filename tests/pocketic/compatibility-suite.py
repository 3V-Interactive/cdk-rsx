#!/usr/bin/env python3
"""Rehearse a packaged SDK change with the shared Minima and Hylix probe."""

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys


HOST = Path(__file__).resolve().parent
STEM = "composition"
PAYLOAD = "src/payloads/mod.rs"
MEMORY = "src/payloads/memory/v1.rs"
INIT = "src/payloads/memory/mod.rs"
CONTROLS = {
    "layout": (
        (MEMORY, "revision: u64,", "revision: u64,\n    pub(in crate::payloads) extra: [u64; 4],"),
        (INIT, "revision: 0,", "revision: 0,\n            extra: [0; 4],"),
    ),
    "meaning": (
        (MEMORY, "[0xe0; 32]", "[0xe2; 32]"),
        (INIT, "revision: 0,", "revision: 1 << 63,"),
        (PAYLOAD, "revision: data.revision,", "revision: data.revision ^ (1 << 63),"),
        (PAYLOAD, "data.revision = salt;", "data.revision = salt ^ (1 << 63);"),
    ),
    "trap": (
        ("src/lib.rs", '#[cfg(feature = "trap-upgrade")]\nfn trap_restoration()', "fn trap_restoration()"),
        ("src/root/mod.rs", '        #[cfg(feature = "trap-upgrade")]\n        crate::trap_restoration();',
         "        crate::trap_restoration();"),
    ),
}


def run(*argv, env):
    argv = [str(arg) for arg in argv]
    print("+", shlex.join(argv), flush=True)
    subprocess.run(argv, check=True, env=env)


def write_json(path, value):
    with path.open("x") as stream:
        json.dump(value, stream, indent=2)
        stream.write("\n")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def copy_app(source, destination):
    shutil.copytree(source / "src", destination / "src")
    for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
        shutil.copy2(source / name, destination)
    return destination / "Cargo.toml"


@contextmanager
def changed_source(app, edits):
    original = {}
    try:
        for relative, before, after in edits:
            path = app / relative
            text = path.read_text()
            if text.count(before) != 1:
                raise ValueError(f"expected one control anchor in {path}: {before!r}")
            if path not in original:
                original[path] = path.read_bytes()
            path.write_text(text.replace(before, after))
        yield
    finally:
        for path, data in original.items():
            path.write_bytes(data)


def build_command(sdk, app, archives, cli=None):
    command = [cli, "build"] if cli is not None else [sys.executable, sdk / "tools/build-app.py"]
    command += ["--manifest-path", app, "--name", STEM, "--locked", "--offline"]
    if archives is not None:
        command.extend(("--compatibility-package-archives", archives))
    return list(map(str, command))


def manifest(directory):
    return directory / f"{STEM}.manifest.json"


def verify_cli_receipt(directory, data, cli):
    if cli is None:
        return
    archive = directory / f"{STEM}.wasm-tool"
    expected = {"path": str(archive), "bytes": cli.stat().st_size, "sha256": digest(cli)}
    if (expected not in data["outputs"]
            or data["canonicalBuild"].get("wasm_tool_sha256") != expected["sha256"]
            or archive.stat().st_size != expected["bytes"]
            or digest(archive) != expected["sha256"]):
        raise ValueError(f"{manifest(directory)} does not record the requested CLI {cli}")


def probe_sources(app):
    root = app.with_name("src")
    return {path.relative_to(root): digest(path) for path in root.rglob("*") if path.is_file()}


def example(args):
    baseline_sdk, candidate_sdk = args.baseline_sdk.resolve(strict=True), args.candidate_sdk.resolve(strict=True)
    server = args.pocket_ic.resolve(strict=True)
    server_record = {"path": str(server), "bytes": server.stat().st_size, "sha256": digest(server)}
    output = args.output.resolve()
    output.mkdir(parents=True)
    # Keep both complete app roots and use one private target for all six builds.
    # The Cargo home already holds the inputs fetched for both SDKs and apps.
    baseline_app = copy_app(args.baseline_app.resolve(strict=True), output / "baseline-app")
    candidate_app = copy_app(args.candidate_app.resolve(strict=True), output / "candidate-app")
    if probe_sources(baseline_app) != probe_sources(candidate_app):
        raise ValueError("use the same probe source in both locked app copies")
    environment = dict(os.environ, CARGO_TARGET_DIR=str(output / "target"))
    environment["CARGO_HOME"] = str(Path(environment.get("CARGO_HOME", Path.home() / ".cargo")).resolve())
    old_build = build_command(baseline_sdk, baseline_app, args.baseline_archives, args.baseline_cli)
    new_build = build_command(candidate_sdk, candidate_app, args.candidate_archives, args.candidate_cli)
    qualifier = [sys.executable, candidate_sdk / "tools/qualify-compat.py"]

    baseline, raw = output / "baseline", output / "raw"
    run(*old_build, "--out-dir", baseline, env=environment)
    run(*new_build, "--out-dir", raw, env=environment)
    for directory, cli in ((baseline, args.baseline_cli), (raw, args.candidate_cli)):
        data = json.loads(manifest(directory).read_text())
        if not data["canonicalBuild"]["compatibility"].get("sdk_packages"):
            raise ValueError(f"no verified SDK archive sources for {manifest(directory)}")
        verify_cli_receipt(directory, data, cli)
    plan = output / "plan"
    run(*qualifier, "plan", "--baseline", manifest(baseline), "--candidate", manifest(raw),
        "--output", plan, env=environment)
    control_dirs = {"unqualified": raw}
    frozen_controls = {}
    for role, edits in CONTROLS.items():
        destination, frozen = output / role, output / "frozen" / role
        with changed_source(candidate_app.parent, edits):
            run(*new_build, "--compatibility-candidate", plan / "aliases.json", "--out-dir", destination,
                env=environment)
            verify_cli_receipt(destination, json.loads(manifest(destination).read_text()), args.candidate_cli)
            copy_app(candidate_app.parent, frozen)
        control_dirs[role] = destination
        frozen_controls[role] = {"sourceRoot": str(frozen), "manifestSha256": digest(manifest(destination))}
    control_file = output / "frozen-controls.json"
    write_json(control_file, frozen_controls)

    native_runner = HOST / "compatibility-native.py"
    ic_runner = HOST / "compatibility-lifecycle.mjs"
    inputs = [Path(__file__).resolve(), native_runner, ic_runner, control_file]
    inputs.extend(HOST / name for name in ("package.json", "package-lock.json", "generated-artifact.mjs",
                                          "verify-build.mjs", "session.mjs", "strict-tick.mjs"))
    inputs.extend(cli for cli in (args.baseline_cli, args.candidate_cli) if cli is not None)
    if args.candidate_cli is None:
        inputs.extend(candidate_sdk / "tools" / name for name in ("build-app.py", "compatibility.py"))
    inputs.extend(path for path in (output / "frozen").rglob("*") if path.is_file())
    suite_path = output / "suite.json"
    write_json(suite_path, {
        "format": "cdk-rsx-compat-suite-v1",
        "server": server_record,
        "inputs": sorted(str(path) for path in inputs),
        "candidate_build": new_build + ["--compatibility-candidate", "{aliases}", "--out-dir", "{output}/artifact"],
        "candidate_manifest": "{output}/artifact/composition.manifest.json",
        "artifacts": {role: str(manifest(directory)) for role, directory in control_dirs.items()},
        "native": [{"name": f"{role} mixed storage", "role": role,
                    "contract": "Read, rewrite and preserve Minima slot generations and Hylix records.",
                    "argv": [sys.executable, str(native_runner), "--fixture", "--build-manifest", "{" + role + "_manifest}",
                             "--cargo-manifest", str(app)]}
                   for role, app in (("baseline", baseline_app), ("candidate", candidate_app))],
        "ic": [{"name": "populated mixed-storage KEEP", "contract": "Read and write the same records across KEEP in both directions. Check rejected contracts and rollback.",
                "argv": ["node", str(ic_runner), "--baseline={baseline_wasm}", "--candidate={candidate_wasm}",
                         *(f"--{role}={directory / f'{STEM}.wasm'}" for role, directory in control_dirs.items()),
                         f"--frozen-controls={control_file}", f"--pocket-ic={server}", "--result={result}"]}],
    })
    result = output / "qualification"
    canonical = ["--canonical-cli", args.candidate_cli] if args.candidate_cli is not None else []
    run(*qualifier, "run", *canonical, "--plan", plan / "plan.json", "--suite", suite_path,
        "--output", result, env=environment)
    run(*qualifier, "verify", "--qualification", result / "qualification.json", env=environment)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline-sdk", "candidate-sdk", "baseline-app", "candidate-app", "pocket-ic", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    for name in ("baseline-archives", "candidate-archives"):
        parser.add_argument("--" + name, type=lambda value: Path(value).resolve(strict=True))
    for role in ("baseline", "candidate"):
        parser.add_argument(f"--{role}-cli", type=lambda value: Path(value).resolve(strict=True),
                            help=f"Use the installed {role} cdk-rsx build command instead of Python")
    args = parser.parse_args()
    example(args)


if __name__ == "__main__":
    main()
