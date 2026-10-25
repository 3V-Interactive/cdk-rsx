#!/usr/bin/env python3
"""Run explicit Map artifact jobs concurrently, recording inputs and owned cleanup.

Usage: run-points.py jobs.json RUNNER NEW_OUTPUT_DIR --jobs 4
jobs.json: {"jobs":[{"id":"old-retained","artifact":"path/to/map.wasm",
                    "placement":"retained","trials":3,"provenance":"optional.json"}]}
Paths in the job file are resolved from the repository root. No builds are run.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import importlib.util
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[3]
HELPER = ROOT / "bench/tools/run-api-shards.py"
SPEC = importlib.util.spec_from_file_location("api_shard_lifecycle", HELPER)
LIFECYCLE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(LIFECYCLE)


def freeze(path, directory, name, fingerprints):
    path = path.resolve()
    fingerprints[str(path)] = LIFECYCLE.digest(path)
    destination = directory / name
    shutil.copy2(path, destination)
    assert LIFECYCLE.digest(destination) == fingerprints[str(path)]
    fingerprints[str(destination)] = fingerprints[str(path)]
    return destination


def verify_inputs(fingerprints):
    actual = {path: LIFECYCLE.digest(path) for path in fingerprints}
    return {"status": "verified" if actual == fingerprints else "failed",
            "sha256": actual,
            "changed": [path for path, expected in fingerprints.items() if actual[path] != expected]}


def verify_output(path, job, runner):
    raw = json.loads(path.read_text())
    assert raw["status"] == "complete"
    assert raw["implementation"] == job["id"] and raw["placement"] == job["placement"]
    assert raw["trials"] == job["trials"] and raw["size"] == 100_000
    assert raw["provenance"]["artifact"]["sha256"] == LIFECYCLE.digest(job["artifact"])
    assert raw["provenance"]["runner_sha256"] == LIFECYCLE.digest(runner)
    counts = raw["expected_calls_per_trial"]
    assert counts == {"point_and_batch": 24, "search": 28, "population": 98}
    observed = {(row["case"], row["trial"]) for row in raw["samples"]}
    assert len(observed) == len(raw["samples"]) == 52 * job["trials"]
    assert all(row["verified"] for row in raw["samples"])
    assert len(raw["populations"]) == job["trials"]
    assert all(row["baseline_verified_rows"] == 100_000 and len(row["fill_samples"]) == 98
               for row in raw["populations"])
    return {"samples": len(observed), "sha256": LIFECYCLE.digest(path)}


def execute(job, output, runner, server, cancel):
    result = {"id": job["id"], "status": "not_started", "started_unix_ms": LIFECYCLE.now_ms(),
              "driver_cleanup": None, "server_cleanup": [], "temporary_removed": False}
    process = temporary = None
    try:
        if cancel.is_set():
            result["status"] = "cancelled"
            return result
        directory = output / job["id"]
        directory.mkdir()
        temporary = Path(tempfile.mkdtemp(prefix="p", dir=ROOT / "bench/tmp"))
        assert len(os.fsencode(temporary)) <= 60, "temporary path too long for IC sockets"
        result["temporary_directory"] = str(temporary)
        environment = os.environ.copy()
        environment.update(BENCH_TRIALS=str(job["trials"]), TMPDIR=str(temporary), POCKET_IC_MUTE_SERVER="")
        environment.pop("MAP_POINTS_PROVENANCE", None)
        if job.get("provenance"):
            environment["MAP_POINTS_PROVENANCE"] = str(job["provenance"])
        arguments = [str(runner), str(job["artifact"]), job["id"], job["placement"], str(directory / "results.json")]
        result["command"] = arguments
        print(f"START {job['id']}", flush=True)
        with (directory / "run.log").open("xb") as log:
            process = subprocess.Popen(arguments, cwd=ROOT, env=environment, stdout=log,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            result["pid"] = process.pid
            while process.poll() is None:
                if cancel.wait(LIFECYCLE.POLL_SECONDS):
                    result["status"] = "cancelled"
                    return result
        if process.returncode:
            raise RuntimeError(f"driver exited {process.returncode}; see {directory / 'run.log'}")
        result.update(verify_output(directory / "results.json", job, runner), status="complete")
    except Exception as error:
        result.update(status="failed", error=LIFECYCLE.error_text(error))
    finally:
        cleanup_ok = True
        if process is not None:
            result["driver_cleanup"] = LIFECYCLE.stop_driver(process)
            cleanup_ok = result["driver_cleanup"]["reaped"]
            if cleanup_ok:
                port = temporary / f"pocket_ic_{process.pid}.port"
                try:
                    result["server_cleanup"] = [LIFECYCLE.stop_server(identity, server, port)
                        for identity in LIFECYCLE.owned_servers(server, port)]
                    cleanup_ok = all(row["stopped"] for row in result["server_cleanup"])
                    result["owned_servers_remaining"] = len(LIFECYCLE.owned_servers(server, port))
                    cleanup_ok = cleanup_ok and result["owned_servers_remaining"] == 0
                except Exception as error:
                    cleanup_ok = False
                    result["cleanup_error"] = LIFECYCLE.error_text(error)
        if temporary is not None and cleanup_ok:
            try:
                shutil.rmtree(temporary)
                result["temporary_removed"] = True
            except Exception as error:
                cleanup_ok = False
                result["cleanup_error"] = LIFECYCLE.error_text(error)
        if not cleanup_ok:
            result["status"] = "failed"
        result["finished_unix_ms"] = LIFECYCLE.now_ms()
        print(f"{result['status'].upper()} {job['id']}", flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("runner", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--jobs", type=LIFECYCLE.positive_integer, default=4)
    args = parser.parse_args()
    output = args.output.resolve()
    assert output.is_relative_to(ROOT), "all outputs must be repository-local"
    output.mkdir(parents=True, exist_ok=False)
    inputs = output / "inputs"
    inputs.mkdir()
    (ROOT / "bench/tmp").mkdir(exist_ok=True)
    fingerprints = {}
    plan_path = freeze(args.plan, inputs, "jobs.json", fingerprints)
    runner = freeze(args.runner, inputs, "map-points", fingerprints)
    freeze(Path(__file__), inputs, "run-points.py", fingerprints)
    freeze(HELPER, inputs, "run-api-shards.py", fingerprints)
    for path in ["research/experiments/upstream-map-points/runner/src/main.rs", "bench/protocol/src/lib.rs",
                 "bench/protocol/src/search.rs", "research/experiments/upstream-map-points/Cargo.lock"]:
        freeze(ROOT / path, inputs, path.replace("/", "__"), fingerprints)
    server = (ROOT / "ver1/tmp/pocketic16/pocket-ic").resolve()
    fingerprints[str(server)] = LIFECYCLE.digest(server)
    jobs = json.loads(plan_path.read_text())["jobs"]
    assert jobs and len({job["id"] for job in jobs}) == len(jobs)
    for job in jobs:
        assert job["id"] and all(c.isalnum() or c in "-_" for c in job["id"])
        assert job["placement"] in {"retained", "stable"}
        job.setdefault("trials", 3)
        assert type(job["trials"]) is int and 1 <= job["trials"] <= 10
        job["artifact"] = freeze(ROOT / job["artifact"], inputs, f"{job['id']}.wasm", fingerprints)
        if job.get("provenance"):
            job["provenance"] = freeze(ROOT / job["provenance"], inputs, f"{job['id']}-build.json", fingerprints)
    cancel = threading.Event()
    for number in [signal.SIGINT, signal.SIGTERM]:
        signal.signal(number, lambda *_: cancel.set())
    report = {"status": "running", "started_unix_ms": LIFECYCLE.now_ms(),
              "effective_jobs": min(args.jobs, len(jobs)), "before": verify_inputs(fingerprints),
              "workers": [], "errors": []}
    futures = {}
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=report["effective_jobs"]) as executor:
            for job in jobs:
                futures[executor.submit(execute, job, output, runner, server, cancel)] = job["id"]
            for future in concurrent.futures.as_completed(futures):
                report["workers"].append(future.result())
    except BaseException as error:
        cancel.set()
        report["errors"].append(LIFECYCLE.error_text(error))
    finally:
        for future in futures:
            if future.done() and not any(row["id"] == futures[future] for row in report["workers"]):
                try:
                    report["workers"].append(future.result())
                except BaseException as error:
                    report["errors"].append(LIFECYCLE.error_text(error))
        try:
            report["after"] = verify_inputs(fingerprints)
        except Exception as error:
            report["after"] = {"status": "failed", "error": LIFECYCLE.error_text(error)}
        complete = (not cancel.is_set() and not report["errors"] and report["before"]["status"] == "verified"
                    and report["after"]["status"] == "verified" and len(report["workers"]) == len(jobs)
                    and all(row["status"] == "complete" for row in report["workers"]))
        report["status"] = "complete" if complete else "cancelled" if cancel.is_set() else "failed"
        report["finished_unix_ms"] = LIFECYCLE.now_ms()
        LIFECYCLE.publish_json(output / "execution.json", report)
    print(f"{report['status'].upper()}: {output / 'execution.json'}", flush=True)
    return 0 if complete else 1


if __name__ == "__main__":
    raise SystemExit(main())
