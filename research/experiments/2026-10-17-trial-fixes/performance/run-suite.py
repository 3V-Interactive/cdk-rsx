#!/usr/bin/env python3
"""Canonical API phases with a shared build lock, released before PocketIC.

The snapshot's benchmark sources and tools remain byte-identical to production.
Only orchestration lives here; each build archives its immutable source closure.
"""
from pathlib import Path
from datetime import datetime, timezone
import argparse
import fcntl
import hashlib
import json
import os
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"
SNAPSHOT = ROOT / "ver1/tmp/pf"
BENCH = SNAPSHOT / "bench"
LOCK = ROOT / "ver1/tmp/trial-fixes-build.lock"


def now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ") + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("build", "measure", "publish"))
    parser.add_argument("label", choices=("baseline", "candidate", "singleton-screen", "candidate-fixed"))
    parser.add_argument("--jobs", type=int, default=16)
    args = parser.parse_args()
    env = os.environ.copy()
    env.update(CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0",
               CARGO_TARGET_DIR=str(BENCH / "target"), TMPDIR=str(BENCH / "tmp"),
               CARGO_HOME=str(ROOT / "ver1/.cargo-home"))
    for key in ("BENCH_KINDS", "BENCH_SIZES", "BENCH_PLACEMENTS", "BENCH_TRIALS",
                "BENCH_CATALOG_ONLY", "CARGO_ENCODED_RUSTFLAGS"):
        env.pop(key, None)
    screen = args.label == "singleton-screen"
    if screen:
        env.update(BENCH_KINDS="cell,map", BENCH_SIZES="100,10000")
    state_path = OUT / f"{args.label}-run.json"
    if args.phase == "build":
        (BENCH / "artifacts").mkdir(exist_ok=True)
        assert not state_path.exists(), "refuse overwriting run record"
        stamp = datetime.now(timezone.utc).strftime("%Y-%m-%d-%H%M%S")
        directory = BENCH / "results" / stamp
        directory.mkdir(parents=True)
        state = {"label": args.label, "stamp": stamp, "snapshot_run": str(directory),
                 "status": "building", "selected_screen": screen,
                 "expected_cohorts": 8 if screen else 78,
                 "orchestrator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
        state_path.write_text(json.dumps(state, indent=2) + "\n")
        (directory / "phase-started.txt").write_text(now())
        with LOCK.open("a") as lock, (directory / "build.log").open("w") as log:
            fcntl.flock(lock, fcntl.LOCK_EX)
            def run(*command):
                subprocess.run(command, cwd=BENCH, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
            run("python3", "tools/fingerprint.py")
            shutil.copy2(BENCH / "artifacts/source-manifest.json", directory / "source-before-build.json")
            run("python3", "tools/archive-inputs.py", str(directory))
            run("bash", "tools/build-api.sh")
            shutil.copytree(BENCH / "artifacts/api/dep-info", directory / "dep-info")
            shutil.copy2(BENCH / "artifacts/api/compiler-input-audit.json", directory / "compiler-input-audit.json")
            run("bash", "-c", 'source ../ver1/tools/env.sh; RUSTFLAGS="" cargo build --locked -p cdk-rsx-map-bench-runner --bin api --release --target "$ICRUSTMEM_HOST_TARGET"')
            run("python3", "tools/fingerprint.py")
            assert (directory / "source-before-build.json").read_bytes() == (BENCH / "artifacts/source-manifest.json").read_bytes(), "source changed during build"
        (directory / "phase-built.txt").write_text(now())
        state["status"] = "built"
        state_path.write_text(json.dumps(state, indent=2) + "\n")
        print(f"BUILT {args.label}: {directory}", flush=True)
        return
    state = json.loads(state_path.read_text())
    assert state["status"] == "built"
    directory = Path(state["snapshot_run"])
    env["BENCH_OUT"] = str(directory / "merged/api.json.gz")
    plan = directory / "parallel-plan.json"
    if args.phase == "measure":
        subprocess.run(["python3", "tools/plan-api-shards.py", str(plan)], cwd=BENCH, env=env, check=True)
        with (directory / "run.log").open("w") as log:
            subprocess.run(["python3", "tools/run-api-shards.py", str(plan), "--jobs", str(args.jobs)],
                           cwd=BENCH, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
        (directory / "phase-measured.txt").write_text(now())
    execution = json.loads((directory / "execution.json").read_text())
    assert execution["status"] == "complete" and len(execution["workers"]) == (8 if screen else 78)
    merge = ["python3", "tools/merge-api-shards.py", "--matrix", str(plan), "--output-dir", str(directory / "merged")]
    if screen:
        merge.append("--allow-subset")
    for name in ("launcher.py", "execution.json", "source-inputs.tar.gz", "source-before-build.json",
                 "compiler-input-audit.json", "build.log", "phase-started.txt", "phase-built.txt", "phase-measured.txt"):
        merge += ["--orchestration", str(directory / name)]
    merge += ["--orchestration", str(Path(__file__).resolve())]
    merge += [str(directory / worker["output"]) for worker in execution["workers"]]
    subprocess.run(merge, cwd=BENCH, env=env, check=True)
    report = SNAPSHOT / f"bench-{state['stamp']}.md"
    subprocess.run(["python3", "tools/report-api.py", env["BENCH_OUT"], "--output-dir", str(directory / "merged"),
                    "--report", str(report)], cwd=BENCH, env=env, check=True)
    (directory / "phase-reported.txt").write_text(now())
    for worker in execution["workers"]:
        (directory / worker["output"]).with_suffix(".jsonl").unlink(missing_ok=True)
    final = ROOT / "bench/results" / state["stamp"]
    assert not final.exists()
    shutil.move(directory, final)
    shutil.move(report, ROOT / report.name)
    state.update(status="complete", final_run=str(final.relative_to(ROOT)))
    state_path.write_text(json.dumps(state, indent=2) + "\n")
    print(f"COMPLETE {args.label}: {final}", flush=True)


if __name__ == "__main__":
    main()
