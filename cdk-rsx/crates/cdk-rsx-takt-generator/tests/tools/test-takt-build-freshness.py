#!/usr/bin/env python3
"""Check real workflow build scripts across same-size, older-mtime checkouts.

Only the generator and tiny native string consumers compile, not the apps or
their runtimes. Source tools/env.sh before running this regression.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

GENERATOR = Path(__file__).resolve().parents[2]
ROOT = GENERATOR.parents[2]
EPOCH = 1_700_000_000
CASES = {
    "chat": ("tests/canisters/rrt-chat", ["send"]),
    "fourcans": ("benches/rrt/canister", [
        "local", "parallel", "sequence", "scheduled", "child", "fanout", "relay",
    ]),
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def run(command, cwd, env, log):
    start = time.monotonic()
    result = subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True)
    log.with_suffix(".stdout").write_text(result.stdout)
    log.with_suffix(".stderr").write_text(result.stderr)
    assert result.returncode == 0, f"{command}: {result.stderr}"
    return result.stdout, time.monotonic() - start


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path)
    args = parser.parse_args()
    common_git = Path(subprocess.check_output(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
        cwd=ROOT, text=True).strip())
    temporary = common_git.parent / "tests/tmp"
    temporary.mkdir(parents=True, exist_ok=True)
    output = (args.out_dir.resolve() if args.out_dir else
              Path(tempfile.mkdtemp(prefix="takt-build-input-", dir=temporary)))
    output.relative_to(temporary)
    output.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(output / "target"),
               CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content",
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    env.setdefault("CARGO_BUILD_JOBS", "4")
    host = env.get("ICRUSTMEM_HOST_TARGET")
    assert host, "source tools/env.sh before running this test"
    versions = {tool: subprocess.check_output([tool, "--version"], env=env, text=True).strip()
                for tool in ["cargo", env.get("RUSTC", "rustc")]}
    rows, inputs = [], {}
    for case, (relative, names) in CASES.items():
        app = ROOT / relative
        files = {"build.rs": (app / "build.rs").read_bytes()}
        helper = app / "src/workflows/build.rs"
        if helper.exists():
            files["src/workflows/build.rs"] = helper.read_bytes()
        expected = {}
        for name in names:
            path = f"src/workflows/{name}/{name}.takt.json"
            files[path] = (app / path).read_bytes()
            expected[name] = json.loads(files[path])["Workflow"]["Version"]
        for name, data in files.items():
            inputs[f"{relative}/{name}"] = sha(data)
        manifest = ('[package]\nname="takt-input-' + case +
                    '"\nversion="0.1.0"\nedition="2024"\n[workspace]\n' +
                    '[build-dependencies]\ncdk-rsx-takt-generator={path=' +
                    json.dumps(str(GENERATOR)) + '}\nblake3={package="cdk-rsx-crypto-blake3",path=' +
                    json.dumps(str(ROOT / "cdk-rsx/crates/crypto/vendor/blake3")) +
                    ',version="=1.8.7",default-features=false,features=["pure","zeroize","wasm32_simd"]}\n')
        consumer = "fn main() {\n" + "".join(
            f'println!("{name}:{{}}", include_str!(concat!(env!("OUT_DIR"), "/{name}.rs"))'
            '.lines().find(|line| line.starts_with("pub const DEFINITION_VERSION:")).unwrap());\n'
            for name in names) + "}\n"
        lock = None
        for changed in [None, *names]:
            label = f"{case}-{changed or 'base'}"
            checkout = output / label
            assert not checkout.exists(), f"use a fresh output directory: {checkout}"
            # Keep the real repository-relative app depth. Fourcans' build
            # script also hashes its frozen graphs from the repository root.
            package = checkout / relative
            package.mkdir(parents=True)
            for name, data in files.items():
                target = package / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
            (package / "Cargo.toml").write_text(manifest)
            (package / "src/main.rs").write_text(consumer)
            current = dict(expected)
            change = None
            if changed:
                target = package / f"src/workflows/{changed}/{changed}.takt.json"
                before = target.read_bytes()
                old = expected[changed]
                assert 0 < old < 9, "fixture needs a same-length version increment"
                after, count = re.subn(
                    rb'("Workflow"\s*:\s*\{.*?"Version"\s*:\s*)' + str(old).encode(),
                    lambda match: match[1] + str(old + 1).encode(), before, count=1,
                    flags=re.DOTALL)
                assert count == 1 and len(after) == len(before) and after != before
                target.write_bytes(after)
                current[changed] += 1
                change = {"path": str(target.relative_to(package)), "bytes": len(after),
                          "before_sha256": sha(before), "after_sha256": sha(after)}
            if lock is None:
                run(["cargo", "generate-lockfile", "--offline", "--manifest-path",
                     str(package / "Cargo.toml")], package, env, output / f"{label}-lock")
                lock = (package / "Cargo.lock").read_bytes()
            else:
                (package / "Cargo.lock").write_bytes(lock)
            for file in package.rglob("*"):
                if file.is_file():
                    os.utime(file, (EPOCH, EPOCH))
            if change:
                os.utime(package / change["path"], (EPOCH - 60, EPOCH - 60))
                change["mtime"] = EPOCH - 60
                change["baseline_mtime"] = EPOCH
            stdout, elapsed = run(
                ["cargo", "run", "--quiet", "--locked", "--offline", "--target", host,
                 "--manifest-path", str(package / "Cargo.toml")],
                package, env, output / label)
            actual = {name: int(version) for name, version in re.findall(
                r"^([^:]+):pub const DEFINITION_VERSION: u32 = (\d+);$", stdout, re.MULTILINE)}
            assert actual == current, f"stale generated output for {label}: {actual} != {current}"
            rows.append({"case": case, "changed": changed, "generated_versions": actual,
                         "change": change, "wall_seconds": elapsed})
    inputs["cdk-rsx/crates/cdk-rsx-takt-generator/src/lib.rs"] = sha(
        (GENERATOR / "src/lib.rs").read_bytes())
    receipt = {"scope": "Native generator freshness regression; no app/runtime or IC build",
               "tools": versions, "cargo_target": host, "shared_target": env["CARGO_TARGET_DIR"],
               "freshness": {key: env[key] for key in [
                   "CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_BUILD_FINGERPRINT"]},
               "input_hashes": inputs, "rows": rows,
               "passed_json_mutations": sum(len(names) for _, names in CASES.values())}
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"receipt": str(output / "receipt.json"), "cargo_runs": len(rows),
                      "passed_json_mutations": receipt["passed_json_mutations"]}, indent=2))


if __name__ == "__main__":
    main()
