#!/usr/bin/env python3
"""Build the crypto benchmark through the canonical pinned SDK builder."""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tomllib

BENCH = Path(__file__).resolve().parent
REPOSITORY = BENCH.parents[1]
CRYPTO = REPOSITORY / "cdk-rsx/crates/crypto"
TARGET = "wasm64-unknown-unknown"
NAME = "crypto-bench"
PACKAGE = "cdk-rsx-crypto-bench"
TARGET_FLAGS = ["--target=" + TARGET, "-ffreestanding", "-mbulk-memory", "-mno-multivalue"]
CFLAG_NAMES = ["CFLAGS", "TARGET_CFLAGS", "CFLAGS_wasm64_unknown_unknown", "CFLAGS_" + TARGET]


def identity(path: Path) -> dict:
    path = path.resolve(strict=True)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"path": str(path), "sha256": digest.hexdigest(), "bytes": path.stat().st_size}


def capture(command: list[str], env: dict[str, str]) -> str:
    try:
        result = subprocess.run(command, env=env, text=True, capture_output=True, check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        detail = getattr(error, "stderr", None) or str(error)
        raise ValueError(f"tool probe failed: {shlex.join(command)}\n{detail.strip()}") from error
    return result.stdout.strip()


def executable(value: str, env: dict[str, str]) -> Path:
    found = shutil.which(value, path=env.get("PATH", ""))
    if found is None:
        raise ValueError(f"compiler executable not found: {value!r}; set --clang or RSA_CLANG/FOURQ_CLANG to an installed clang")
    return Path(found).resolve(strict=True)


def discover_clang(env: dict[str, str]) -> Path:
    found = shutil.which("clang", path=env.get("PATH", ""))
    if found:
        return Path(found).resolve(strict=True)
    # Some toolchains publish only a versioned executable. Respect PATH order;
    # within each directory select the highest numeric version deterministically.
    for directory in env.get("PATH", "").split(os.pathsep):
        base = Path(directory or ".")
        if not base.is_dir():
            continue
        candidates = []
        for entry in base.iterdir():
            match = re.fullmatch(r"clang-(\d+(?:\.\d+)*)", entry.name)
            if match and entry.is_file() and os.access(entry, os.X_OK):
                candidates.append((tuple(map(int, match[1].split("."))), entry))
        if candidates:
            return max(candidates)[1].resolve(strict=True)
    raise ValueError("clang with the wasm64 backend is required for RSA and FourQ. Install it using your toolchain manager, then put clang on PATH or pass --clang /path/to/clang. This helper never installs tools.")


def unwrap_nix_compiler(path: Path) -> tuple[Path, dict | None]:
    original = path.parent.parent / "nix-support/orig-cc"
    if not original.is_file():
        return path, None
    bare = Path(original.read_text().strip()) / "bin/clang"
    if not bare.is_file() or not os.access(bare, os.X_OK):
        raise ValueError(f"Nix wrapper {path} points to missing compiler {bare}; restore its declared toolchain")
    return bare.resolve(strict=True), {"entry": identity(path), "orig_cc": identity(original)}


def effective_cflags(env: dict[str, str]) -> list[str]:
    # cc-rs appends these variables in this order. By default it uses ASCII
    # whitespace; shell quoting is opt-in through CC_SHELL_ESCAPED_FLAGS.
    escaped = env.get("CC_SHELL_ESCAPED_FLAGS", "0") not in ("", "0", "false", "no")
    flags = []
    for name in CFLAG_NAMES:
        value = env.get(name, "")
        flags.extend(shlex.split(value) if escaped else re.findall(r"[^ \t\r\n\f\v]+", value))
    return flags


def resource_flag(flags: list[str]) -> str | None:
    result = None
    for index, flag in enumerate(flags):
        if flag.startswith(("-resource-dir=", "--resource-dir=")):
            result = flag.split("=", 1)[1]
        elif flag in ("-resource-dir", "--resource-dir"):
            if index + 1 == len(flags):
                raise ValueError("CFLAGS ends with a resource-dir option without its path")
            result = flags[index + 1]
    return result


def configure_compilers(args, env: dict[str, str]) -> dict:
    if args.clang_resource_dir:
        requested = str(Path(args.clang_resource_dir).resolve(strict=True))
        existing = resource_flag(effective_cflags(env))
        if existing and Path(existing).resolve() != Path(requested):
            raise ValueError("--clang-resource-dir conflicts with the existing CFLAGS resource-dir; choose one explicit setting")
        if not existing:
            token = "-resource-dir=" + requested
            if any(character.isspace() for character in token):
                if env.get("CC_SHELL_ESCAPED_FLAGS", "0") in ("", "0", "false", "no"):
                    raise ValueError("a resource path containing spaces requires CC_SHELL_ESCAPED_FLAGS=1")
                token = shlex.quote(token)
            name = CFLAG_NAMES[-1]
            env[name] = (env.get(name, "") + " " + token).strip()
    flags = effective_cflags(env)
    for index, flag in enumerate(flags):
        selected = flag.split("=", 1)[1] if flag.startswith("--target=") else None
        if flag in ("-target", "--target") and index + 1 < len(flags):
            selected = flags[index + 1]
        if selected and selected != TARGET:
            raise ValueError(f"CFLAGS selects {selected}; the crypto benchmark requires {TARGET}")
    result = {}
    common = None
    for family, variable in (("rsa", "RSA_CLANG"), ("fourq", "FOURQ_CLANG")):
        explicit = args.clang or env.get(variable)
        if explicit:
            chosen = executable(explicit, env)
        else:
            if common is None:
                common = discover_clang(env)
            chosen = common
        compiler, wrapper = unwrap_nix_compiler(chosen)
        version = capture([str(compiler), "--version"], env)
        if "clang version" not in version.lower():
            raise ValueError(f"{compiler} did not identify itself as clang; use a clang executable with a wasm64 backend")
        targets = capture([str(compiler), "--print-targets"], env)
        if not re.search(r"^\s*wasm64\s+-", targets, re.MULTILINE):
            raise ValueError(f"{compiler} does not report the wasm64 backend; select a clang built with WebAssembly support")
        resource = Path(capture([str(compiler), *TARGET_FLAGS, *flags, "-print-resource-dir"], env))
        headers = [resource / "include" / name for name in ("stddef.h", "stdint.h", "stdbool.h")]
        if not resource.is_dir() or not all(header.is_file() for header in headers):
            raise ValueError(f"clang resource headers are missing at {resource}; restore that toolchain output or pass --clang-resource-dir /path/to/lib/clang/VERSION (equivalently a target-specific CFLAGS resource-dir)")
        env[variable] = str(compiler)
        result[family] = {"requested": str(chosen), "executable": identity(compiler),
                          "version": version, "resource_directory": str(resource.resolve()),
                          "resource_headers": [identity(header) for header in headers],
                          "nix_wrapper": wrapper, "probe_target_flags": TARGET_FLAGS,
                          "effective_cflags": flags,
                          "package_build_script": identity(CRYPTO / family / "build.rs")}
    return result


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(description=__doc__)
    result.add_argument("--out-dir", help="fresh artifact directory; required unless --check-tools")
    result.add_argument("--target-dir", help="exclusive Cargo target; default CARGO_TARGET_DIR or benches/crypto/tmp/target")
    result.add_argument("--temp-dir", help="temporary directory; default TMPDIR or benches/crypto/tmp/temp")
    result.add_argument("--clang", help="one installed clang for both RSA and FourQ; overrides their environment variables")
    result.add_argument("--clang-resource-dir", help="explicit shared clang builtin-resource directory")
    result.add_argument("--generated-dir", action="append", default=[], help="additional generated output root to exclude")
    result.add_argument("--source-file", action="append", default=[], help="additional explicit canonical build input, such as a CFLAGS response file")
    result.add_argument("--features", action="append", default=[], help="Cargo features forwarded unchanged to the canonical builder; repeat or comma-separate")
    result.add_argument("--debug-artifacts", action="store_true", help="include canonical DWARF/origin sidecars")
    result.add_argument("--check-tools", action="store_true", help="report C tools without running Cargo or creating artifacts")
    return result


def plan(args, environ: dict[str, str] | None = None) -> dict:
    env = dict(os.environ if environ is None else environ)
    output = Path(args.out_dir).resolve() if args.out_dir else None
    if not args.check_tools and output is None:
        raise ValueError("--out-dir is required for a build")
    if output is not None and (output.exists() or output.is_symlink()):
        raise ValueError(f"artifact directory already exists: {output}; choose a fresh --out-dir")
    sdk = REPOSITORY / "cdk-rsx"
    canonical = sdk / "tools/build-app.py"
    if not canonical.is_file():
        raise ValueError(f"canonical SDK builder is missing: {canonical}; restore the tracked CDK source")
    env["CARGO_TARGET_DIR"] = str(Path(args.target_dir or env.get("CARGO_TARGET_DIR", BENCH / "tmp/target")).resolve())
    env["TMPDIR"] = str(Path(args.temp_dir or env.get("TMPDIR", BENCH / "tmp/temp")).resolve())
    compilers = configure_compilers(args, env)
    generated = {BENCH / "tmp", BENCH / "target", BENCH / "artifacts", BENCH / "results",
                 Path(env["CARGO_TARGET_DIR"]), Path(env["TMPDIR"]),
                 *(Path(path).resolve() for path in args.generated_dir)}
    runtime = REPOSITORY / "tests/pocketic/.generated/wire-runtime.mjs"
    if not args.check_tools and (selected := env.get("CDK_RSX_WIRE_RUNTIME")):
        runtime = Path(selected)
        if not runtime.is_absolute() or runtime.name != "wire-runtime.mjs":
            raise ValueError("CDK_RSX_WIRE_RUNTIME must name an absolute wire-runtime.mjs path")
        runtime = runtime.parent.resolve() / runtime.name
        generated.add(runtime.parent)
    if output:
        generated.add(output)
    command = [sys.executable, str(canonical), "--manifest-path", str(BENCH / "Cargo.toml"),
               "--package", PACKAGE, "--name", NAME, "--wasm-target", TARGET,
               "--offline", "--locked", "--archive-sources", "--source-file", str(Path(__file__).resolve())]
    if output:
        command.extend(["--out-dir", str(output)])
    if args.debug_artifacts:
        command.append("--debug-artifacts")
    for features in args.features:
        command.extend(["--features", features])
    for source in args.source_file:
        command.extend(["--source-file", str(Path(source).resolve(strict=True))])
    for directory in sorted(generated):
        command.extend(["--generated-dir", str(directory)])
    return {"env": env, "output": output, "runtime": runtime, "command": command, "compilers": compilers,
            "builder": canonical, "sdk": sdk, "generated": list(map(str, sorted(generated)))}


def write_evidence(build: dict) -> Path:
    output = build["output"]
    receipt_path = output / (NAME + ".build.json")
    manifest_path = output / (NAME + ".manifest.json")
    marker = output / (NAME + ".SHA256SUMS")
    if not all(path.is_file() for path in (receipt_path, manifest_path, marker)):
        raise ValueError("canonical builder returned without its complete artifact receipts; C-tool evidence was not published")
    checked = set()
    for line in marker.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  ([^/\\]+)", line)
        if not match or match[2] in (".", ".."):
            raise ValueError("canonical completion marker has malformed entries")
        if identity(output / match[2])["sha256"] != match[1]:
            raise ValueError(f"canonical completion hash mismatch: {match[2]}")
        checked.add(match[2])
    if not {receipt_path.name,manifest_path.name,NAME+".wasm"}.issubset(checked):
        raise ValueError("canonical completion marker omits required artifact identities")
    receipt = json.loads(receipt_path.read_text())
    manifest = json.loads(manifest_path.read_text())
    wasm = identity(output / (NAME + ".wasm"))
    if manifest.get("wasmSha256") != wasm["sha256"] or receipt.get("target") != TARGET:
        raise ValueError("canonical artifact identity/target does not match the completed Wasm64 build")
    for compiler in build["compilers"].values():
        recorded = compiler["executable"]
        if identity(Path(recorded["path"])) != recorded:
            raise ValueError("a C compiler changed during the build; companion evidence was not published")
        for recorded in compiler["resource_headers"]:
            if identity(Path(recorded["path"])) != recorded:
                raise ValueError("clang resource headers changed during the build")
    rustc = Path(receipt["compiler_path"])
    document = {
        "format": "cdk-rsx-crypto-build-tools-v1",
        "completed_utc": dt.datetime.now(dt.timezone.utc).isoformat(),
        "canonical_command": build["command"], "helper": identity(Path(__file__)),
        "c_compilers": build["compilers"],
        "cflags_environment": {name: build["env"][name] for name in [*CFLAG_NAMES, "CC_SHELL_ESCAPED_FLAGS"] if name in build["env"]},
        "cargo_target_directory": build["env"]["CARGO_TARGET_DIR"],
        "temporary_directory": build["env"]["TMPDIR"], "generated_directories": build["generated"],
        "sdk": {"builder": identity(build["builder"]), "compiler": identity(rustc),
                "toolchain_spec": identity(build["sdk"] / "rust-toolchain.toml"),
                "toolchain": tomllib.loads((build["sdk"] / "rust-toolchain.toml").read_text()),
                "compiler_verbose": (output / (NAME + ".toolchain.txt")).read_text(),
                "canonical_facts": {name: receipt[name] for name in ("toolchain", "compiler_path", "host", "target", "rustflags", "profile", "debug_artifacts")}},
        "installed_wasm": wasm, "canonical_build_receipt": identity(receipt_path),
        "canonical_manifest": identity(manifest_path), "canonical_completion": identity(marker),
    }
    evidence = output / (NAME + ".c-toolchains.json")
    temporary = evidence.with_suffix(evidence.suffix + ".tmp")
    temporary.write_text(json.dumps(document, indent=2) + "\n")
    temporary.replace(evidence)
    completion = output / (NAME + ".c-toolchains.SHA256SUMS")
    temporary = completion.with_suffix(completion.suffix + ".tmp")
    temporary.write_text("".join(f"{identity(path)['sha256']}  {path.name}\n" for path in (evidence, marker)))
    temporary.replace(completion)
    return evidence


def main(argv=None) -> int:
    args = parser().parse_args(argv)
    try:
        build = plan(args)
        if args.check_tools:
            print(json.dumps(build["compilers"], indent=2))
            return 0
        build["output"].mkdir(parents=True, exist_ok=False)
        result = subprocess.run(build["command"], cwd=REPOSITORY, env=build["env"])
        if result.returncode:
            return result.returncode
        tool = build["output"] / (NAME + ".wasm-tool")
        result = subprocess.run([tool, "wire-runtime-js", build["runtime"].parent],
                                cwd=REPOSITORY, env=build["env"])
        if result.returncode:
            return result.returncode
        evidence = write_evidence(build)
        print(f"C toolchains: {evidence}")
        return 0
    except (OSError, ValueError, KeyError) as error:
        print(f"crypto build: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
