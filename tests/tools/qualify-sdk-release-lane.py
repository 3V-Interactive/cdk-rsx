#!/usr/bin/env python3
"""Prepare and run the exact SDK-only qualification for a packaged example."""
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

ROOT = Path(__file__).resolve().parents[2]
HOST = ROOT / "tests/pocketic"
QUALIFIER = ROOT / "cdk-rsx/tools/qualify-compat.py"
MEMORY = "src/root/memory/v1.rs"
RESTORE = "src/root/mod.rs"
ROLLBACK_TRAP = "SDK release qualification mutation rollback"
WRITES = {
    "quickstart": "assert!(increment(11));",
    "ashroot": "seed_range(60_000, 1);",
    "takt": "assert!(submit(VenueApplication { expected_guests: 40, hours: 2, plan_submitted: true }).is_ok());",
    "rechain": """assert!(publish(ClosureNotice { number: last_notice() + 1,
        road: "Rollback Road".into(), reason: "Deliberate rejected write".into(),
    }).is_ok());""",
}
RESTORE_ANCHORS = {
    "quickstart": "        save(App::bind(store.open(&Mem::KEY)?)?);",
    "ashroot": "        save(App::bind(actor, resources)?);",
    "takt": "        save(App::bind(store.open(&Mem::KEY)?)?);",
    "rechain": "        start(store.open(&Mem::KEY)?, source())",
}


def directory(value):
    path = Path(value).resolve(strict=True)
    if not path.is_dir():
        raise ValueError(f"expected a directory: {path}")
    return path


def run(*argv, cwd=None, env=None):
    argv = [os.fspath(arg) for arg in argv]
    print("+", shlex.join(argv), flush=True)
    subprocess.run(argv, check=True, cwd=cwd, env=env)


def record(path):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"path": str(path), "sha256": digest, "bytes": path.stat().st_size}


def json_write(path, value):
    with path.open("x") as stream:
        json.dump(value, stream, indent=2)
        stream.write("\n")


def controls(lane):
    restore = RESTORE_ANCHORS[lane]
    # The layout control is a real unit-to-u64 retained root change. The
    # meaning control leaves the layout alone and changes its declared policy.
    # Only the trap companion has a test endpoint. Both paths write app state
    # before trapping, so a no-op rejected call does not satisfy rollback.
    call = "\n        crate::qualification_write_then_trap();"
    trap = (restore + call if lane != "rechain" else restore + "?;" + call + "\n        Ok(())")
    endpoint = f'''
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn qualification_write_then_trap() {{
    {WRITES[lane]}
    panic!("{ROLLBACK_TRAP}");
}}
'''
    return {
        "layout": [
            (MEMORY, "data = (),", "data = u64,"),
            (RESTORE, "scope.create(&Mem::KEY, ())", "scope.create(&Mem::KEY, 0u64)"),
        ],
        "meaning": [
            (MEMORY, "dependencies = [", "dependencies = [[0x6a; 32], "),
        ],
        "trap": [(RESTORE, restore, trap), ("src/lib.rs", None, endpoint)],
    }


@contextmanager
def patch(app, edits):
    original = {}
    try:
        for relative, old, new in edits:
            path = app / relative
            text = path.read_text()
            original.setdefault(path, path.read_bytes())
            if old is None:
                updated = text + new
            else:
                # The dependency list's comma is only valid when it already
                # had a first entry.
                if old == "dependencies = [" and "dependencies = []" in text:
                    old, new = "dependencies = []", "dependencies = [[0x6a; 32]]"
                if text.count(old) != 1:
                    raise ValueError(f"expected exactly one control anchor in {path}: {old!r}")
                updated = text.replace(old, new)
            path.write_text(updated)
        yield
    finally:
        for path, data in original.items():
            path.write_bytes(data)


def freeze_sources(app, manifest, frozen):
    for row in json.loads(manifest.read_text())["sources"]:
        path = Path(row["path"])
        if not path.is_relative_to(app):
            continue
        mapped = frozen / path.relative_to(app)
        mapped.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, mapped)


def cargo_home(build):
    for flag in build["rustflags"]:
        if flag.startswith("--remap-path-prefix=") and flag.endswith("=/cargo"):
            return flag.removeprefix("--remap-path-prefix=").removesuffix("=/cargo")
    raise ValueError("the baseline must record its original Cargo home")


def qualify(args):
    app = args.app
    output = args.output.resolve()
    if output.is_relative_to(app):
        raise ValueError("stage evidence outside the frozen candidate app")
    output.mkdir()
    old_meta = json.loads(args.baseline.read_text())["canonicalBuild"]
    # Each lane owns its manifest directory, dependency seed and target.
    # It must reproduce the published predecessor's target/features.
    cmd = [args.cli, "build", "--manifest-path", app / "Cargo.toml",
           "--wasm-target", old_meta["target"], "--name", "lane",
           "--offline", "--locked", "--compatibility-package-archives", args.archives,
           *old_meta["feature_options"]]
    raw = output / "unqualified/lane.manifest.json"
    run(*cmd, "--out-dir", raw.parent, cwd=app)
    plan = output / "plan"
    run(sys.executable, QUALIFIER, "plan", "--baseline", args.baseline,
        "--candidate", raw, "--output", plan)
    artifacts = {"unqualified": str(raw)}
    frozen_controls = {}
    for role, edits in controls(args.lane).items():
        manifest = output / role / "lane.manifest.json"
        frozen = output / "frozen" / role
        with patch(app, edits):
            run(*cmd, "--compatibility-candidate", plan / "aliases.json",
                "--out-dir", manifest.parent, cwd=app)
            freeze_sources(app, manifest, frozen)
        artifacts[role] = str(manifest)
        frozen_controls[role] = {"sourceRoot": str(frozen), "manifestSha256": record(manifest)["sha256"]}
    frozen_file = output / "frozen-controls.json"
    json_write(frozen_file, frozen_controls)
    script = HOST / "upgrade-chain/qualification.mjs"
    scenario = HOST / "upgrade-chain" / f"{args.lane}.mjs"
    native = HOST / "compatibility-native.py"
    gates = []
    old_home = Path(cargo_home(old_meta))
    native_home = output / "native-baseline-home"
    native_home.mkdir()
    for config in ("config.toml", "config"):
        if (old_home / config).is_file():
            shutil.copyfile(old_home / config, native_home / config)
    if (old_home / "registry").is_dir():
        shutil.copytree(old_home / "registry", native_home / "registry")
    for role, cargo_manifest, home in (
        ("baseline", old_meta["manifest_path"], native_home),
        ("candidate", app / "Cargo.toml", os.environ["CARGO_HOME"]),
    ):
        # A separate target prevents native qualification for V1/V2 from
        # interfering with the canonical Wasm build cache.
        gates.append({"name": f"{role} frozen library", "role": role,
                      "contract": "Verify every recorded SDK/app input, then build and test the frozen app library on the pinned native compiler.",
                      "argv": [shutil.which("env"), f"CARGO_HOME={home}",
                               f"CARGO_TARGET_DIR={output / ('native-' + role)}", sys.executable, str(native),
                               "--build-manifest", "{" + role + "_manifest}",
                               "--cargo-manifest", str(cargo_manifest), "--fixture"]})
    inputs = [native, script, scenario, HOST / "upgrade-chain/shared.mjs", frozen_file,
              *(HOST / name for name in ("package.json", "package-lock.json", "generated-artifact.mjs",
                                         "verify-build.mjs", "session.mjs", "strict-tick.mjs")),
              *sorted(path for path in (output / "frozen").rglob("*") if path.is_file())]
    lane_argv = [shutil.which("node"), str(script), "--baseline={baseline_wasm}",
                 "--candidate={candidate_wasm}", "--scenario", str(scenario),
                 f"--frozen-controls={frozen_file}", f"--pocket-ic={args.pocket_ic}",
                 f"--trap-text={ROLLBACK_TRAP}", "--result={result}", *[f"--{role}={path.removesuffix('.manifest.json')}.wasm"
                                        for role, path in artifacts.items()]]
    suite = output / "suite.json"
    json_write(suite, {
        "format": "cdk-rsx-compat-suite-v1",
        "server": record(args.pocket_ic),
        "inputs": [str(path) for path in inputs],
        "cwd": str(app),
        "candidate_build": [*map(os.fspath, cmd), "--compatibility-candidate", "{aliases}", "--out-dir",
                            "{output}/image"],
        "candidate_manifest": "{output}/image/lane.manifest.json",
        "artifacts": artifacts,
        "native": gates,
        "ic": [{"name": f"populated {args.lane} release KEEP",
                "contract": "Retain the populated app through both versions and writes, and reject layout, declared meaning, unqualified and late-trap controls.",
                "argv": lane_argv}],
    })
    run(sys.executable, QUALIFIER, "run", "--canonical-cli", args.cli,
        "--plan", plan / "plan.json", "--suite", suite, "--output", output / "qualification", cwd=app)
    run(sys.executable, QUALIFIER, "verify",
        "--qualification", output / "qualification/qualification.json", cwd=app)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lane", required=True, choices=WRITES)
    parser.add_argument("--app", type=directory, required=True)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--archives", type=directory, required=True)
    parser.add_argument("--pocket-ic", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    for key in ("baseline", "cli", "pocket_ic"):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    for key in ("CARGO_HOME", "CARGO_TARGET_DIR"):
        if not Path(os.environ.get(key, "")).is_absolute():
            parser.error(f"set a private absolute {key} for this lane")
    qualify(args)


if __name__ == "__main__":
    main()
