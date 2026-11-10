#!/usr/bin/env python3
"""Build and run one bounded IC benchmark lane; never substitute native timing."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
CONFIG = json.loads((HERE / "config.json").read_text())


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def fingerprint(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def clean_work(value):
    """Counters and storage geometry are costs, not the logical-work oracle."""
    if isinstance(value, dict):
        return {k: clean_work(v) for k, v in value.items() if k not in {
            "measurement", "body_instructions", "prelude_instructions", "check_instructions",
            "entry_counter", "end_counter", "warmup_instructions", "temporary_blocks",
            "scratch_bytes", "capacity_bytes", "allocated_bytes"}}
    if isinstance(value, list):
        return [clean_work(v) for v in value]
    return value


def metric_row(identifier, work, **metrics):
    return {"id": identifier, "workSha256": fingerprint(clean_work(work)),
            "metrics": {k: str(v) for k, v in metrics.items() if v is not None}}


def normalized(suite, output):
    if suite == "heavy16":
        data = json.loads((output / "heavy16-audit.json").read_text())
        if data["status"] != "PASS":
            raise ValueError("Heavy16 audit did not pass")
        latency = data["workflow_latency_millis"]
        return [metric_row("heavy16", data["exact_work"],
            instructions=data["complete"]["replicated"]["instructions"],
            heapPageInstructions=data["complete"]["replicated"]["pageAccessInstructions"],
            heapCapacityBytes=data["memory_after_drain"]["wasm_memory_size"],
            stableCapacityBytes=data["memory_after_drain"]["stable_memory_size"],
            simulatedMillis=data["complete_millis"],
            workflowLatencyP95Millis=latency["p95"],
            physicalCalls=data["physical_calls"])], data["exact_work"]
    data = json.loads((output / ("result.json" if suite == "collections" else "results.json")).read_text())
    if data["status"] != "PASS":
        raise ValueError(f"{suite} returned partial or failed measurements")
    rows = []
    if suite == "collections":
        for setup in data.get("setup", []):
            if "populationInstructions" not in setup:
                continue
            memory = setup["populated"]["status"]["memory_metrics"]
            rows.append(metric_row("population/" + setup["label"],
                {"entries": setup["entries"], "sourceEdgeSha256": setup["sourceEdgeSha256"],
                 "physicalUpdates": setup["replicatedPopulationCalls"]},
                instructions=setup["populationInstructions"],
                heapCapacityBytes=memory["wasm_memory_size"], stableCapacityBytes=memory["stable_memory_size"]))
        for row in data["rows"]:
            identifier = f"{row['layout']}/{row['shape']}/{row['name']}"
            # Mixed rows have two real updates per logical step. Keep that
            # population distinct from one-update lookup and BFS rows.
            work = {k: row.get(k) for k in ("inputs", "replies", "samples", "budgetPerCall",
                    "logicalQueriesPerCall", "logicalMutationsPerStep", "logicalLookupsPerStep", "physicalUpdatesPerStep")}
            metrics = {"instructions": row["instructions"]["mean"]}
            if "heapPageInstructions" in row:
                metrics["heapPageInstructions"] = row["heapPageInstructions"]["mean"]
            rows.append(metric_row(identifier, work, **metrics))
        return rows, {"samples": data["samples"], "vertices": data["vertices"], "protocol": data["protocol"]}
    for result in data["results"]:
        if result["status"] != "measured" or len(result["samples"]) != CONFIG[suite]["samples"]:
            raise ValueError(f"Missing actual {suite} samples")
        row = result["row"]
        identifier = (f"{row['case_id']}/{row['message_len']}B/N{row['batch']}" if suite == "crypto" else
                      f"{row['name']}/{row['direction']}/N{row['batch']}/{row['buffer']}")
        for index, sample in enumerate(result["samples"]):
            if not sample["ok"] or not sample["reply"]["ok"]:
                raise ValueError("Unsuccessful sample cannot be compared")
            logical_reply = sample["reply"] if suite == "crypto" else {
                key: value for key, value in sample["reply"].items() if key != "written"}
            rows.append(metric_row(f"{identifier}/sample{index + 1}",
                {"row": row, "reply": logical_reply},
                instructions=sample["endpoint"]["instructions"],
                heapPageInstructions=sample["endpoint"].get("pageAccessInstructions", sample["endpoint"].get("heapPageInstructions")),
                heapCapacityBytes=result["footprintAfter"]["heap_capacity_bytes"],
                outputBytes=None if suite == "crypto" else sample["reply"]["written"][0]))
    return rows, {"plannedRows": data["plannedRows"], "measuredRows": data["measuredRows"]}


def workload_hash(source, suite):
    roots = {"heavy16": ["benches/rrt/canister/src"], "crypto": ["benches/crypto/api/src", "benches/crypto/cases/src", "benches/crypto/canister/src"],
             "compression": ["benches/compression/canister/src", "benches/compression/oracle/src"], "collections": ["benches/minima-graph/src"]}[suite]
    harnesses = {"heavy16": ["benches/rrt/host", "benches/rrt/support", "benches/rrt/tools"],
                 "crypto": ["benches/crypto"], "compression": ["benches/compression"],
                 "collections": ["benches/minima-graph"]}[suite]
    files = {path for name in roots for path in (source / name).rglob("*")
             if path.is_file() and path.suffix in {".rs", ".c", ".h", ".bin", ".hex", ".json"}}
    for name in [*harnesses, "tests/pocketic", "benches/minima", "benches/minima-papers"]:
        files.update(path for path in (source / name).glob("*") if path.suffix in {".mjs", ".py"} and path.is_file())
    # The first source relocation changes literal checkout paths and comments,
    # not these workload algorithms. Normalize that exact spelling only. Other
    # changes, including graph JSON, oracles, feeds and audit limits, refuse a
    # direct comparison. This is a harness identity, not a product ABI waiver.
    return fingerprint({str(path.relative_to(source)): hashlib.sha256(path.read_bytes().replace(
        b"cdk-rsx/ver1", b"cdk-rsx")).hexdigest() for path in sorted(files)})


def source_identity(source):
    diff = subprocess.check_output(["git", "diff", "--binary", "HEAD"], cwd=source)
    names = subprocess.check_output(["git", "ls-files", "--others", "--exclude-standard", "-z"], cwd=source).decode().split("\0")
    return {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip(),
            "trackedDiffSha256": hashlib.sha256(diff).hexdigest(),
            "untracked": {name: sha(source / name) for name in names if name and (source / name).is_file()}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--suite", choices=CONFIG["suites"], required=True)
    parser.add_argument("--pocket-ic", required=True, type=Path)
    parser.add_argument("--cargo-home", type=Path)
    parser.add_argument("--build-jobs", type=int, default=2)
    parser.add_argument("--clang", help="Explicit crypto C compiler (no installation)")
    parser.add_argument("--clang-resource-dir", help="Explicit crypto Clang resource headers")
    args = parser.parse_args()
    source, output, binary = args.source_root.resolve(strict=True), args.output.resolve(), args.pocket_ic.resolve(strict=True)
    if args.build_jobs < 1:
        parser.error("--build-jobs must be positive")
    if sha(binary) != CONFIG["pocketIcSha256"]:
        parser.error("PocketIC binary differs from the fixed measurement pin")
    output.mkdir(parents=True, exist_ok=False)
    sdk = source / "cdk-rsx"
    # Base revisions before the flattening still use the same SDK source.
    if not (sdk / "Cargo.toml").is_file():
        sdk /= "ver1"
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip()
    before = source_identity(source)
    clean = before["trackedDiffSha256"] == hashlib.sha256(b"").hexdigest() and not before["untracked"]
    report = {"schema": "newstack-pr-bench-v1", "suite": args.suite, "status": "running", "sourceCommit": commit,
        "sourceCommitKind": "clean-head" if clean else "head-with-local-changes", "sourceClean": clean,
        "sdkTree": subprocess.check_output(["git", "rev-parse", f"HEAD:{sdk.relative_to(source)}"], cwd=source, text=True).strip(),
        "serverSha256": sha(binary), "planSha256": fingerprint(CONFIG), "runnerSha256": sha(__file__),
        "workloadSha256": workload_hash(source, args.suite), "sourceBefore": before, "rows": []}
    def save():
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    save()
    started = time.monotonic()
    env = dict(os.environ)
    env.pop("LD_LIBRARY_PATH", None)
    env.update(CARGO_TARGET_DIR=str(output / "target"), TMPDIR=str(output / "temp"),
               CARGO_BUILD_JOBS=str(args.build_jobs), CDK_RSX_BENCH_TMPDIR="/dev/shm/newstack-ci",
               CDK_RSX_WIRE_RUNTIME=str(output / "wire-runtime/wire-runtime.mjs"))
    if args.cargo_home:
        env["CARGO_HOME"] = str(args.cargo_home.resolve())
    Path(env["TMPDIR"]).mkdir()
    def run(command):
        # Arguments are positional; source paths and commands never become shell code.
        subprocess.run(["bash", "-c", 'source "$1/tools/env.sh"; shift; exec "$@"', "ci-bench", str(source), *map(str, command)],
                       cwd=source, env=env, check=True)
    builder = [sys.executable, sdk / "tools/build-app.py"]
    artifact, results = output / "artifact", output / "results"
    try:
        manifests = [sdk / "Cargo.toml"]
        package = {"crypto": "cdk-rsx-crypto-bench", "compression": "cdk-rsx-compression-bench", "collections": "minima-graph-canister"}
        if args.suite == "heavy16":
            manifests.append(source / "benches/rrt/Cargo.toml")
        else:
            manifests.append(source / f"benches/{'minima-graph' if args.suite == 'collections' else args.suite}/Cargo.toml")
        for manifest in manifests:
            run(["cargo", "fetch", "--locked", "--manifest-path", manifest])
        if args.suite == "heavy16":
            run([sys.executable, source / "benches/rrt/tools/build.py", "--output", artifact,
                 "--target-dir", output / "target", "--pocket-ic", binary, "--jobs", args.build_jobs])
            if not Path(env["CDK_RSX_WIRE_RUNTIME"]).is_file():
                run([sys.executable, sdk / "tools/wire_runtime.py", "--wasm-tool", artifact / "reactor_cell.wasm-tool",
                     "--out-dir", output / "wire-runtime"])
            run([sys.executable, source / "benches/rrt/tools/run.py", "--artifact", artifact, "--output", results])
        else:
            stem = "crypto-bench" if args.suite == "crypto" else args.suite
            if args.suite == "crypto":
                command = [sys.executable, source / "benches/crypto/build.py", "--out-dir", artifact,
                           "--target-dir", output / "target", "--temp-dir", output / "temp"]
                for name in ("clang", "clang_resource_dir"):
                    if getattr(args, name):
                        command.extend(["--" + name.replace("_", "-"), getattr(args, name)])
                run(command)
            else:
                run([*builder, "--manifest-path", manifests[-1], "--package", package[args.suite],
                     "--name", stem, "--out-dir", artifact, "--offline", "--locked"])
            run([sys.executable, sdk / "tools/wire_runtime.py", "--wasm-tool", artifact / f"{stem}.wasm-tool",
                 "--out-dir", output / "wire-runtime"])
            if args.suite == "collections":
                reject = output / "reject-artifact"
                run([*builder, "--manifest-path", manifests[-1], "--package", package[args.suite],
                     "--name", "collections", "--features", "reject-contract", "--out-dir", reject, "--offline", "--locked"])
                options = CONFIG["collections"]
                run(["node", source / "benches/minima-graph/run.mjs", "--artifact", artifact, "--reject-artifact", reject,
                     "--out", results, "--pocket-ic", binary, "--samples", options["samples"], "--vertices", options["vertices"],
                     "--kinds", ",".join(map(str, options["kinds"])), "--shapes", ",".join(options["shapes"]), "--screen-only", "--skip-profiles"])
            else:
                command = ["node", source / f"benches/{args.suite}/run.mjs", "--artifact", artifact,
                           "--out", results, "--pocket-ic", binary, "--profiles", "0", "--symbolize", "none"]
                for key, value in CONFIG[args.suite].items():
                    command.extend([f"--{key}", ",".join(map(str, value)) if isinstance(value, list) else str(value)])
                if args.suite == "compression":
                    run(["cargo", "build", "--manifest-path", manifests[-1], "--package", "cdk-rsx-compression-oracle", "--locked", "--offline"])
                    # Cargo's host comes from the pinned compiler, not platform guesses.
                    host = subprocess.check_output(["bash", "-c", 'source "$1/tools/env.sh"; rustc -vV', "ci-bench", str(source)], cwd=source, env=env, text=True)
                    host = next(line.split(": ", 1)[1] for line in host.splitlines() if line.startswith("host: "))
                    command.extend(["--oracle", output / "target" / host / "debug/cdk-rsx-compression-oracle"])
                run(command)
        report["rows"], report["work"] = normalized(args.suite, results)
        stem = {"heavy16": "reactor_cell", "crypto": "crypto-bench"}.get(args.suite, args.suite)
        report["wasmBytes"] = (artifact / f"{stem}.wasm").stat().st_size
        report["wasmSha256"] = sha(artifact / f"{stem}.wasm")
        canonical = json.loads((artifact / f"{stem}.manifest.json").read_text())
        report["sourceClosureSha256"] = fingerprint(canonical["sources"])
        if not report["rows"] or len({row["id"] for row in report["rows"]}) != len(report["rows"]):
            raise ValueError("No measurements or duplicate measurement identities")
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
        raise
    finally:
        report["hostSeconds"] = time.monotonic() - started
        report["sourceAfter"] = source_identity(source)
        report["sourceUnchanged"] = report["sourceBefore"] == report["sourceAfter"]
        save()


if __name__ == "__main__":
    main()
