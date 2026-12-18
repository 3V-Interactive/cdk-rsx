#!/usr/bin/env python3
"""Measure direct, recorded and nested Nyxus owners on the same Heavy16 workload."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

RRT = Path(__file__).resolve().parents[1]
ROOT = RRT.parents[1]
sys.path.insert(0, str(ROOT))
from benches.ci import run as bench

# Cargo reports the resolved feature set, including nested-owners' dependency.
IMAGES = {"direct": [], "recorded-owner": ["recorded-owner"],
          "nested-owners": ["nested-owners", "recorded-owner"]}


def load(path):
    return json.loads(path.read_text())


def measure(name, directory, args, env):
    """Build fresh, exercise populated KEEP, then run a separate full session."""
    tools = RRT / "tools"
    artifact = directory / "build"
    results = directory / "results"
    lifecycle = directory / "lifecycle"
    build = [sys.executable, tools / "build.py", "--output", artifact,
             "--target-dir", args.target_dir, "--pocket-ic", args.pocket_ic, "--jobs", str(args.jobs)]
    if name != "direct":
        build += ["--features", name, "--reference-interface",
                  directory.parent / "direct/build/reactor_cell.wire.json"]
    subprocess.run(build, cwd=ROOT, env=env, check=True)
    manifest = load(artifact / "manifest.json")
    if manifest["features"] != IMAGES[name] or manifest["server"]["sha256"] != bench.CONFIG["pocketIcSha256"]:
        raise ValueError(f"{name}: wrong compiled features or PocketIC binary")
    # The lifecycle tool confines its writes to the RRT scratch directory.
    (RRT / "tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=RRT / "tmp") as scratch:
        check = Path(scratch) / "check"
        try:
            subprocess.run(["node", tools / "lifecycle.mjs", f"--artifact={artifact}", f"--output={check}"],
                           cwd=ROOT, env=env, check=True)
        finally:
            if check.exists():
                shutil.copytree(check, lifecycle)
    subprocess.run([sys.executable, tools / "run.py", "--artifact", artifact, "--output", results],
                   cwd=ROOT, env=env, check=True)
    rows, work = bench.normalized("heavy16", results)
    audit = load(results / "heavy16-audit.json")
    keep = load(lifecycle / "result.json")
    if (audit["artifact_sha256"] != manifest["wasmSha256"] or keep["wasm_sha256"] != manifest["wasmSha256"]
            or not keep["checks"] or not all(check is True for check in keep["checks"].values())):
        raise ValueError(f"{name}: lifecycle and measurement must pass on the same Wasm")
    context = bench.measurement_context(manifest, "heavy16", artifact, manifest["server"]["sha256"],
                                        bench.workload_hash(ROOT, "heavy16"))
    return {"features": context.pop("features"), "context": context, "work": work,
            "sourceClosureSha256": audit["source_closure_sha256"],
            "wireSha256": bench.fingerprint(load(artifact / "reactor_cell.wire.json")),
            "wasmSha256": manifest["wasmSha256"], "wasmBytes": (artifact / "reactor_cell.wasm").stat().st_size,
            "checks": keep["checks"], "latencyMillis": audit["workflow_latency_millis"],
            "throughput": audit["simulated_throughput"],
            "metrics": {**rows[0]["metrics"], "cycles": str(audit["complete_cycles"])}}


def compare(cases):
    """Only reducer features may vary. Costs, including physical calls, are outcomes."""
    if cases.keys() != IMAGES.keys():
        raise ValueError("Incomplete Heavy16 owner controls")
    direct = cases["direct"]
    common = ("work", "context", "sourceClosureSha256", "wireSha256", "checks")
    variants = {}
    for name, row in cases.items():
        if row["features"] != IMAGES[name]:
            raise ValueError(f"{name}: unexpected features")
        for field in common:
            if row[field] != direct[field]:
                raise ValueError(f"{name}: unmatched {field}")
        variants[name] = {key: value for key, value in row.items() if key not in common}
        variants[name]["instructionDelta"] = (int(row["metrics"]["instructions"])
                                               - int(direct["metrics"]["instructions"]))
    return {**{field: direct[field] for field in common}, "variants": variants}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--pocket-ic", required=True, type=Path)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    args.pocket_ic = args.pocket_ic.resolve(strict=True)
    args.target_dir = args.target_dir.resolve()
    output = args.output.resolve()
    if args.jobs < 1 or output.exists():
        parser.error("Use a fresh output directory and positive --jobs")
    if bench.sha(args.pocket_ic) != bench.CONFIG["pocketIcSha256"]:
        parser.error("Use the qualified PocketIC from benches/ci/config.json")
    before = bench.source_identity(ROOT)
    sdk = subprocess.check_output(["git", "rev-parse", "HEAD:cdk-rsx"], cwd=ROOT, text=True).strip()
    output.mkdir(parents=True)
    env = dict(os.environ, CDK_RSX_BENCH_TMPDIR="/dev/shm/newstack-ci")
    for key in ("CDK_RSX_WIRE_RUNTIME", "TAKT_BUILD_DIR", "RRT_PIC_SERVER_URL", "POCKET_IC_LIBRARY_PATH",
                "LD_LIBRARY_PATH", "GH_TOKEN", "GITHUB_TOKEN"):
        env.pop(key, None)
    cases = {name: measure(name, output / name, args, env) for name in IMAGES}
    if bench.source_identity(ROOT) != before:
        raise ValueError("Source changed during Heavy16 owner comparison")
    clean = before["trackedDiffSha256"] == hashlib.sha256(b"").hexdigest() and not before["untracked"]
    report = {"status": "PASS", "source": before, "sourceClean": clean,
              "sdkTree": sdk, "runnerSha256": bench.sha(__file__), **compare(cases)}
    path = output / "comparison.json"
    path.write_text(json.dumps(report, indent=2) + "\n")
    print(path)


if __name__ == "__main__":
    main()
