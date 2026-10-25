#!/usr/bin/env python3
"""Build and measure the separately instrumented 128-schema canister."""
import argparse
import json
from pathlib import Path
import shutil

from test_size import HERE, MANIFEST, REPO, environment, run


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label")
    parser.add_argument("out", type=Path)
    parser.add_argument("--queries", action="store_true",
                        help="also build truthful query report endpoints and measure actual queries")
    parser.add_argument("--query-samples", type=int, default=3)
    parser.add_argument("--residency-sweeps", type=int, default=0,
                        help="optional same-canister sweeps over all 64 update schemas")
    parser.add_argument("--config", action="append", default=[],
                        help="Cargo config override, forwarded to builds and source metadata")
    args = parser.parse_args()
    assert args.query_samples >= 3, "use at least three query samples per phase"
    assert args.residency_sweeps >= 0
    assert not args.residency_sweeps or args.queries, "residency sweeps require --queries"
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    assert not (out / "instructions.json").exists(), "preserve existing measured results"
    assert not (out / "query-instructions.json").exists(), "preserve existing query results"
    native = environment(REPO / "ver1/tools/env.sh")
    wasm = environment(REPO / "ver1/tools/wasm-retain/env.sh")
    for env in (native, wasm):
        env.update(CANDID_SIZE_ENDPOINTS="128", CANDID_SIZE_SCHEMA="distinct")
        env.setdefault("CARGO_BUILD_JOBS", "4")
    native["RUSTFLAGS"] = ""
    target = Path(native["CARGO_TARGET_DIR"])
    host = native["ICRUSTMEM_HOST_TARGET"]
    native.setdefault("POCKET_IC_BIN", str(REPO / "ver1/tmp/pocketic16/pocket-ic"))
    record = ["python3", HERE / "record_source.py", args.label, out, "--instrumented"]
    if args.queries:
        record += ["--queries"]
    overrides = []
    for config in args.config:
        overrides += ["--config", config]
    record += overrides
    run(record, native, out / "source-before.log")
    source = json.loads((out / "source-receipt.json").read_text())
    base = ["cargo", "build", "--locked", "--offline", "--release", "--manifest-path", MANIFEST] + overrides
    codec_feature = "measure-queries" if args.queries else "measure-codecs"
    print("Building instrumented native descriptors", flush=True)
    run(base + ["-p", "cdk-rsx-candid-size-runner", "--bins", "--target", host],
        native, out / "runner-build.log")
    run(base + ["-p", "cdk-rsx-candid-size-canister", "--bin", "describe", "--features", codec_feature, "--target", host],
        native, out / "native-build.log")
    run([target / host / "release/describe", out], native, out / "describe.log")
    print("Building instrumented wasm64 artifact", flush=True)
    run(base + ["-Zbuild-std=std,panic_abort", "-p", "cdk-rsx-candid-size-canister", "--lib",
                "--features", codec_feature, "--target", "wasm64-unknown-unknown"],
        wasm, out / "wasm-build.log")
    shutil.copyfile(target / "wasm64-unknown-unknown/release/cdk_rsx_candid_size_canister.wasm", out / "raw.wasm")
    run(record, native, out / "source-after.log")
    assert source == json.loads((out / "source-receipt.json").read_text()), "sources changed during the build"
    run([target / host / "release/cdk-rsx-candid-size-runner", "prepare", out], native, out / "prepare.log")
    print("Measuring first and repeated updates on PocketIC", flush=True)
    run([target / host / "release/instructions", out], native, out / "instructions.log")
    print("PASS: 36 measured calls with exact replies", flush=True)
    if args.queries:
        print("Measuring fresh-state and post-update queries on PocketIC", flush=True)
        run([target / host / "release/queries", out, args.query_samples, args.residency_sweeps],
            native, out / "queries.log")
        report = json.loads((out / "query-instructions.json").read_text())
        query_calls = len(report["cases"]) * 2 * args.query_samples
        print(f"PASS: {query_calls} actual queries with exact inner replies", flush=True)


if __name__ == "__main__":
    main()
