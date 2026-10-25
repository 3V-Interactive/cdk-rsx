#!/usr/bin/env python3
"""Build and fail on a real endpoint/type scaling size or installation regression.

The byte budget is an experiment acceptance criterion, not an asserted IC limit.
PocketIC installation independently records the actual validator's decision.
"""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
MANIFEST = HERE / "Cargo.toml"
# Pinned PocketIC 16.0.0 replica source; see ic-limits.md. This is the
# decompressed CodeSectionStart.size limit, not the complete file-size budget.
POCKET_IC_16_CODE_LIMIT = 12 * 1024 * 1024


def run(args, env, log):
    started = time.monotonic()
    with log.open("w") as output:
        result = subprocess.run([str(a) for a in args], cwd=REPO / "ver1", env=env, stdout=output, stderr=subprocess.STDOUT)
    if result.returncode:
        raise RuntimeError(f"command failed ({result.returncode}): {args}\n{log.read_text()[-10000:]}")
    return round(time.monotonic() - started, 3)


def environment(script):
    data = subprocess.check_output(["bash", "-c", 'source "$1" >/dev/null; env -0', "bash", str(script)])
    return dict(part.decode().split("=", 1) for part in data.split(b"\0") if part)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--counts", default="1,32,128")
    parser.add_argument("--schemas", default="shared,distinct")
    parser.add_argument("--out", type=Path, default=HERE / "artifacts")
    parser.add_argument("--max-wasm-bytes", type=int, default=10_000_000)
    parser.add_argument("--install", action="store_true", help="chunk-install every prepared artifact and roundtrip first/middle/last endpoints")
    options = parser.parse_args()
    counts = [int(n) for n in options.counts.split(",")]
    schemas = options.schemas.split(",")
    assert counts and all(1 <= n <= 999 for n in counts)
    assert schemas and set(schemas) <= {"scalar", "shared", "distinct"}
    out = options.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    # Source the repository environment so both targets use the pinned compiler.
    native = environment(REPO / "ver1/tools/env.sh")
    wasm = environment(REPO / "ver1/tools/wasm-retain/env.sh")
    target = Path(native["CARGO_TARGET_DIR"])
    host = native["ICRUSTMEM_HOST_TARGET"]
    native["RUSTFLAGS"] = ""
    native.setdefault("CARGO_BUILD_JOBS", "4")
    wasm.setdefault("CARGO_BUILD_JOBS", "4")
    base = ["cargo", "build", "--locked", "--offline", "--manifest-path", MANIFEST, "--release"]
    run(base + ["-p", "cdk-rsx-candid-size-runner", "--target", host], native, out / "runner-build.log")
    runner = target / host / "release/cdk-rsx-candid-size-runner"
    describe = target / host / "release/describe"
    report = {
        "git_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip(),
        "compiler": subprocess.check_output([native.get("RUSTC", "rustc"), "-Vv"], env=native, text=True),
        "release_profile": {"opt_level": 3, "lto": "thin", "codegen_units": 1},
        "rustflags": wasm["RUSTFLAGS"], "candid": "0.10.38",
        "wasm_budget_bytes": options.max_wasm_bytes,
        "pocket_ic_16_code_limit_bytes": POCKET_IC_16_CODE_LIMIT,
        "budget_is_not_an_ic_limit": True, "cases": [],
    }
    if options.install:
        server = native.get("POCKET_IC_BIN", str(REPO / "ver1/tmp/pocketic16/pocket-ic"))
        native["POCKET_IC_BIN"] = server
        report["pocket_ic"] = {"version": subprocess.check_output([server, "--version"], text=True).strip(), "sha256": hashlib.sha256(Path(server).read_bytes()).hexdigest()}
    failures = []
    for schema in schemas:
        for count in counts:
            case = out / f"{schema}-{count}"
            case.mkdir(exist_ok=True)
            print(f"Building {schema}/{count} endpoints", flush=True)
            for env in (native, wasm):
                env.update(CANDID_SIZE_ENDPOINTS=str(count), CANDID_SIZE_SCHEMA=schema)
            native_time = run(base + ["-p", "cdk-rsx-candid-size-canister", "--bin", "describe", "--target", host], native, case / "native-build.log")
            run([describe, case], native, case / "describe.log")
            wasm_time = run(base + ["-Zbuild-std=std,panic_abort", "-p", "cdk-rsx-candid-size-canister", "--lib", "--target", "wasm64-unknown-unknown"], wasm, case / "wasm-build.log")
            shutil.copyfile(target / "wasm64-unknown-unknown/release/cdk_rsx_candid_size_canister.wasm", case / "raw.wasm")
            run([runner, "prepare", case], native, case / "prepare.log")
            row = json.loads((case / "size.json").read_text())
            row.update(schema=schema, endpoints=count, native_build_seconds=native_time, wasm_build_seconds=wasm_time)
            if "prepared" in row:
                final = (case / "prepared.wasm").read_bytes()
                compressed = gzip.compress(final, compresslevel=9, mtime=0)
                (case / "prepared.wasm.gz").write_bytes(compressed)
                row["prepared"]["gzip_bytes"] = len(compressed)
                assert row["prepared"]["methods"] == count, "endpoint export missing"
                if len(final) > options.max_wasm_bytes:
                    failures.append(f"{schema}/{count}: {len(final):,} bytes exceeds experiment budget {options.max_wasm_bytes:,}")
                code_bytes = row["prepared"]["replica_code_body_bytes"]
                if code_bytes > POCKET_IC_16_CODE_LIMIT:
                    failures.append(f"{schema}/{count}: {code_bytes:,} code bytes exceeds PocketIC 16 replica limit {POCKET_IC_16_CODE_LIMIT:,}")
                if options.install:
                    run([runner, "install", case], native, case / "install.log")
                    row["installation"] = json.loads((case / "install.json").read_text())
                    if not row["installation"]["installed"]:
                        failures.append(f"{schema}/{count}: PocketIC rejected installation")
                print(f"  final={len(final):,}, code={row['prepared']['code_section_bytes']:,}, gzip={len(compressed):,}", flush=True)
            else:
                failures.append(f"{schema}/{count}: preparation failed: {row['prepare_error']}")
                print(f"  preparation failed: {row['prepare_error']}", flush=True)
            report["cases"].append(row)
            report["failures"] = failures
            (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    if failures:
        raise SystemExit("SIZE REGRESSION REPRODUCED:\n" + "\n".join(failures))
    print("PASS: requested size budget and installation checks", flush=True)


if __name__ == "__main__":
    main()
