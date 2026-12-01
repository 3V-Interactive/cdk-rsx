#!/usr/bin/env python3
"""Build a production RRT application through the canonical SDK builder.

Use a fresh output outside source/package/cache directories. Artifacts keep the
reactor_cell stem consumed by the unchanged typed PocketIC workload harness.
"""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
SDK = ROOT / "cdk-rsx"
APP = "rrt"
APPLICATION = ("benches/rrt/canister", "rrt-fourcans-canister")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--features", default="")
    parser.add_argument("--debug-artifacts", action="store_true")
    parser.add_argument("--jobs", type=int, default=16)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path,
                        default=Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "tmp/target")))
    parser.add_argument("--pocket-ic", type=Path, required=True)
    parser.add_argument("--reference-interface", type=Path,
                        help="explicit current Wire contract to compare in full")
    args = parser.parse_args()
    output = args.output.resolve()
    if output.exists() and any(output.iterdir()):
        parser.error("use a fresh artifact output directory")
    if args.jobs < 1:
        parser.error("--jobs must be positive")
    server = args.pocket_ic.resolve(strict=True)
    target = args.target_dir.resolve()
    relative, package = APPLICATION
    builder_path = SDK / "tools/build-app.py"
    spec = importlib.util.spec_from_file_location("canonical_builder", builder_path)
    builder = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(builder)
    server_before = builder.record(server)
    reference = args.reference_interface.resolve(strict=True) if args.reference_interface else None
    reference_before = builder.record(reference) if reference else None
    env = {**os.environ, "CARGO_TARGET_DIR": str(target), "CARGO_BUILD_JOBS": str(args.jobs),
           "CARGO_HOME": str(Path(os.environ.get("CARGO_HOME", SDK / ".cargo-home")).resolve()),
           "TMPDIR": str(Path(os.environ.get("TMPDIR", ROOT / "tmp/temp")).resolve())}
    Path(env["TMPDIR"]).mkdir(parents=True, exist_ok=True)
    command = [sys.executable, str(builder_path), "--manifest-path", str(ROOT / relative / "Cargo.toml"),
               "--package", package, "--name", "reactor_cell", "--out-dir", str(output), "--offline", "--locked",
               "--archive-sources",
               "--source-file", str(Path(__file__).resolve()), "--source-file", str(ROOT / "tools/env.sh")]
    if args.features:
        command.extend(["--features", args.features])
    if args.debug_artifacts:
        command.append("--debug-artifacts")
    subprocess.run(command, cwd=ROOT, env=env, check=True)
    publish(args, builder, env, command, server_before, reference, reference_before)


def publish(args, builder, env, command, server_before, reference, reference_before):
    output, target = args.output.resolve(), args.target_dir.resolve()
    server = Path(server_before["path"])
    canonical_path = output / "reactor_cell.manifest.json"
    manifest = json.loads(canonical_path.read_text())
    assert manifest["format"] == "cdk-rsx-typed-root-artifacts-v1"
    assert manifest["package"] == APPLICATION[1]
    assert manifest["sourceUnchangedDuringBuild"] is True
    assert manifest["canonicalBuild"]["runtime"] == "typed-root"
    if reference:
        assert json.loads((output / "reactor_cell.wire.json").read_text()) == json.loads(reference.read_text()), "current Wire contract differs"
        assert builder.record(reference) == reference_before, "Wire reference changed during build"

    # Generated clients belong to this artifact/run, including package-only builds.
    runtime = Path(env.get("CDK_RSX_WIRE_RUNTIME", output / "wire-runtime/wire-runtime.mjs"))
    assert runtime.is_absolute() and runtime.name == "wire-runtime.mjs", "select an absolute wire-runtime.mjs"
    runtime = runtime.resolve()
    subprocess.run([sys.executable, str(SDK / "tools/wire_runtime.py"),
                    "--wasm-tool", str(output / "reactor_cell.wasm-tool"),
                    "--out-dir", str(runtime.parent)], cwd=ROOT, env=env, check=True)
    wire_runtime = {"module": builder.record(runtime),
                    "codec": builder.record(runtime.with_name("wire-codec.mjs"))}

    # Copy the exact preparation tool already used, never a mutable target binary.
    shutil.copy2(output / "reactor_cell.wasm-tool", output / "cdk-rsx-wasm")
    outputs = [*manifest["outputs"], *wire_runtime.values()]
    outputs.extend([builder.record(output / "cdk-rsx-wasm"), builder.record(canonical_path),
                    builder.record(output / "reactor_cell.SHA256SUMS")])
    block_verifier = None
    receipt = manifest["canonicalBuild"]
    rustc = Path(receipt["compiler_path"])
    native_env = {**env, "RUSTC": str(rustc), "RUSTDOC": str(rustc.with_name("rustdoc")),
                  "PATH": str(rustc.parent) + os.pathsep + env["PATH"],
                  "RUSTUP_HOME": str((SDK / ".rustup").resolve()),
                  "CARGO_BUILD_TARGET": receipt["host"], "RUSTFLAGS": "", "CARGO_ENCODED_RUSTFLAGS": "",
                  "CARGO_UNSTABLE_CHECKSUM_FRESHNESS": "true", "CARGO_BUILD_FINGERPRINT": "content",
                  "CDK_RSX_COMPAT_TOOLING": receipt["compatibility"]["tooling"]["sha256"],
                  "CARGO_PROFILE_RELEASE_PANIC": "unwind", "CARGO_PROFILE_RELEASE_LTO": "thin",
                  "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "1", "CARGO_PROFILE_RELEASE_OPT_LEVEL": "3",
                  "CARGO_PROFILE_RELEASE_DEBUG": "0", "CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS": "false",
                  "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "false"}
    verifier_name = "rrt-fourcans-wire-verify"
    with builder.locked([builder.library_lock(target, receipt["library"]),
            builder.lock_path(target, "release", "binary", receipt["host"], verifier_name)]) as gates:
        verifier_flags = ["--manifest-path", ROOT / "benches/rrt/Cargo.toml", "--package", verifier_name,
                          "--release", "--target", receipt["host"], "--locked", "--offline"]
        if "tripwire-workload" in manifest["features"]:
            verifier_flags.extend(["--features", "tripwire-workload"])
        messages = builder.cargo_build(rustc.with_name("cargo"), verifier_flags,
            cwd=ROOT / "benches/rrt", env=native_env, pass_fds=gates)
        executables = [row["executable"] for row in messages if row.get("reason") == "compiler-artifact"
                       and row["target"]["name"] == verifier_name and row.get("executable")]
        assert len(executables) == 1, "Cargo must report one typed block verifier"
        shutil.copy2(executables[0], output / verifier_name)
    block_verifier = builder.record(output / verifier_name)
    outputs.append(block_verifier)
    if "tripwire-workload" in manifest["features"]:
        for argument, name in [("--header-layout", "tripwire-header.json"),
                               ("--ingress-layout", "tripwire-ingress.json")]:
            raw = subprocess.check_output([block_verifier["path"], argument], env=native_env)
            json.loads(raw)
            (output / name).write_bytes(raw)
            outputs.append(builder.record(output / name))

    # Include launch tools and preserve all canonical source/byte guards through
    # the final verifier build and manifest publication.
    sources = manifest["sources"]
    for row in sources + outputs:
        assert builder.record(row["path"]) == row, f"input/output changed during build: {row['path']}"
    assert builder.record(server) == server_before, "PocketIC server changed during build"
    tool_rows = [builder.record(Path(__file__))]
    entrypoint = Path(sys.argv[0]).resolve()
    if entrypoint != Path(__file__).resolve() and entrypoint.is_file():
        tool_rows.append(builder.record(entrypoint))
    manifest.update(tools={"packagers": tool_rows}, format="rrt-typed-root-artifacts-v1", app=APP, sources=sources, outputs=outputs,
                    server=server_before, blockVerifier=block_verifier, wireRuntime=wire_runtime,
                    publicWireReference=reference_before, publicWireEqual=True if reference else None,
                    buildCommand=command, lifecycle={
                        "closedCompiledCatalogRequired": True, "explicitVersionConversionRequired": True,
                        "fullBusinessAndTransportDrainRequired": True, "registeredTransientRootsRequired": True,
                        "arbitraryRustPrivateLayoutsRejected": True, "persistentModuleOwnership": "move-only tree"})
    # This file is the RRT publication marker. A failed stage never writes it.
    marker = output / ".rrt-manifest.tmp"
    marker.write_text(json.dumps(manifest, indent=2) + "\n")
    marker.replace(output / "manifest.json")
    print(output / "reactor_cell.wasm")


if __name__ == "__main__":
    main()
