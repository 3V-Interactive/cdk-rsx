#!/usr/bin/env python3
"""Prepare a pinned, separately owned native or wasm32-WASI OT fixture build."""
import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--work", type=Path, required=True, help="Fresh dedicated build directory")
    parser.add_argument("--target", choices=["native", "wasi"], required=True)
    parser.add_argument("--wasi-sdk", type=Path)
    parser.add_argument("--jobs", type=int, default=8)
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error("--jobs must be positive")
    if args.target == "wasi" and not args.wasi_sdk:
        parser.error("--wasi-sdk is required for the wasi target")
    fixture = Path(__file__).resolve().parent
    profile = json.loads((fixture.parents[3] / "cdk-rsx/ver1/crates/crypto/garbled-circuit/crypto-profile.json").read_text())["ot"]
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=False)
    commands = []

    def run(argv, cwd=None):
        argv = [str(value) for value in argv]
        number = len(commands) + 1
        log = work / f"command-{number:02d}.log"
        command = {"argv": argv, "cwd": str(cwd) if cwd else None, "log": log.name}
        commands.append(command)
        (work / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        with log.open("wb") as output:
            result = subprocess.run(argv, cwd=cwd, stdout=output, stderr=subprocess.STDOUT)
        command["exit_code"] = result.returncode
        (work / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        if result.returncode:
            raise RuntimeError(f"Command {number} failed; see {log}")

    def checkout(repository, commit, destination):
        run(["git", "init", "-q", destination])
        run(["git", "-C", destination, "remote", "add", "origin", repository])
        run(["git", "-C", destination, "fetch", "--depth", "1", "origin", commit])
        run(["git", "-C", destination, "checkout", "--detach", "FETCH_HEAD"])

    source = work / "libOTe"
    dependencies = work / "deps"
    prefix = work / "install"
    build = work / "backend-build"
    dependencies.mkdir()
    prefix.mkdir()
    build.mkdir()
    checkout(profile["backend"]["repository"], profile["backend"]["commit"], source)
    run(["git", "submodule", "update", "--init", "--recursive", "--depth", "1"], cwd=source)
    for dependency in profile["dependencies"]:
        if dependency["name"] != "cryptoTools":
            checkout(dependency["repository"], dependency["commit"], dependencies / dependency["name"])
    for name, repository in [
        ("libote", source), ("cryptotools", source / "cryptoTools"),
        ("coproto", dependencies / "coproto"), ("macoro", dependencies / "macoro"),
    ]:
        run(["git", "apply", fixture / "patches" / f"{name}-portability.patch"], cwd=repository)

    toolchain = []
    compiler_flags = []
    if args.target == "wasi":
        toolchain = [f"-DCMAKE_TOOLCHAIN_FILE={args.wasi_sdk.resolve()}/share/cmake/wasi-sdk-p1.cmake"]
        compiler_flags = [
            "-DCMAKE_CXX_FLAGS=-fwasm-exceptions -mllvm -wasm-use-legacy-eh=false",
            "-DCMAKE_EXE_LINKER_FLAGS=-fwasm-exceptions -lunwind -Wl,-z,stack-size=2097152 -Wl,--max-memory=134217728",
        ]
    # Upstream's function2 fetch does not forward the cross-toolchain. Configure
    # its header-only package first so its pointer-width package check is correct.
    function_build = dependencies / "function2/out/build/linux"
    run(["cmake", "-S", dependencies / "function2", "-B", function_build,
         "-DBUILD_TESTING=OFF", "-DCMAKE_BUILD_TYPE=Release", *toolchain])
    run(["cmake", "--install", function_build, "--prefix", prefix])
    function_config = list(prefix.rglob("function2Config.cmake"))
    if len(function_config) != 1:
        raise RuntimeError("Expected exactly one installed function2 configuration")
    (prefix / "include").mkdir(exist_ok=True)
    shutil.copy2(dependencies / "libdivide/libdivide.h", prefix / "include/libdivide.h")
    flags = [
        "-DCMAKE_BUILD_TYPE=Release", "-DFETCH_AUTO=ON", "-DFETCH_COPROTO=ON",
        "-DENABLE_SIMPLESTOT=ON", "-DENABLE_SOFTSPOKEN_OT=ON", "-DENABLE_MOCK_OT=OFF",
        "-DENABLE_LOGVOLE=OFF", "-DENABLE_SPIN=OFF", "-DENABLE_SPAN_LITE=OFF",
        "-DENABLE_BOOST=OFF", "-DENABLE_OPENSSL=OFF", "-DENABLE_SODIUM=OFF", "-DENABLE_RELIC=OFF",
        "-DENABLE_SSE=OFF", "-DENABLE_AVX=OFF", "-DENABLE_AVX2=OFF", "-DENABLE_AVX512=OFF",
        "-DENABLE_VAES=OFF", "-DENABLE_BMI2=OFF", "-DENABLE_ARM_AES=OFF",
        "-DENABLE_EDWARDS25519_ASM=OFF", "-DENABLE_EDWARDS25519_IFMA=OFF",
        "-DLIBOTE_STD_VER=20", "-DCRYPTO_TOOLS_STD_VER=20",
        f"-DLIBOTE_BUILD_DIR={build}", f"-DCRYPTOTOOLS_BUILD_DIR={build}/cryptoTools",
        f"-DOC_THIRDPARTY_CLONE_DIR={dependencies}", f"-DOC_THIRDPARTY_INSTALL_PREFIX={prefix}",
        f"-DCMAKE_PREFIX_PATH={prefix}", f"-Dfunction2_DIR={function_config[0].parent}",
        f"-DLIBDIVIDE_INCLUDE_DIRS={prefix}/include",
    ]
    run(["cmake", "-S", source, "-B", build, *flags, *toolchain, *compiler_flags])
    run(["cmake", "--build", build, "--target", "libOTe", "--parallel", args.jobs])
    probe = work / "probe-build"
    run(["cmake", "-S", fixture, "-B", probe, "-DCMAKE_BUILD_TYPE=Release",
         f"-DLIBOTE_SOURCE={source}", f"-DLIBOTE_BUILD={build}",
         f"-DDEPENDENCY_ROOT={dependencies}", f"-DDEPENDENCY_PREFIX={prefix}",
         *toolchain, *compiler_flags])
    run(["cmake", "--build", probe, "--parallel", args.jobs])
    binary = probe / "gc_ot_probe"
    receipt = {
        "target": args.target, "binary": str(binary),
        "sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "bytes": binary.stat().st_size,
        "scope": "Standalone qualification fixture; not an IC canister or a Rust OT adapter",
    }
    (work / "build-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
