#!/usr/bin/env python3
"""Run isolated, disjoint API benchmark shards using one frozen runner binary."""
import argparse
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("--jobs", type=int, default=8)
    args = parser.parse_args()
    assert 1 <= args.jobs <= 32
    plan_path = args.plan.resolve()
    plan_hash = digest(plan_path)
    launcher_hash = digest(Path(__file__))
    with (plan_path.parent / "launcher.py").open("xb") as archived:
        archived.write(Path(__file__).read_bytes())
    plan = json.loads(plan_path.read_text())
    root = Path(plan["bench_root"]).resolve()
    runner = Path(plan["runner"]).resolve()
    workers = plan["workers"]
    assert workers and len({w["id"] for w in workers}) == len(workers)
    assert digest(runner) == plan["runner_sha256"]
    assert shutil.disk_usage(root).free >= 3 * 1024**3, "less than 3 GiB free"
    source_manifest = root / "artifacts/source-manifest.json"
    assert digest(source_manifest) == plan["source_manifest_sha256"]
    for relative, expected in json.loads(source_manifest.read_text()).items():
        assert digest(root / relative) == expected, f"changed source: {relative}"
    for relative, expected in plan["artifacts"].items():
        assert digest(root / relative) == expected, f"changed artifact: {relative}"
    output_root = plan_path.parent / "workers"
    output_root.mkdir()
    start = time.time_ns() // 1_000_000
    results = []

    def execute(worker):
        name = worker["id"]
        assert name and all(c.isalnum() or c in "-_" for c in name)
        directory = output_root / name
        directory.mkdir()
        # IC uses Unix-domain sockets below TMPDIR. Logical shard names and
        # deeply nested evidence paths must never consume its short path budget.
        temporary = Path(tempfile.mkdtemp(prefix="p", dir=root / "tmp"))
        assert len(os.fsencode(temporary)) <= 60, "benchmark checkout path is too long for IC sockets"
        assert shutil.disk_usage(root).free >= 3 * 1024**3, "less than 3 GiB free"
        environment = os.environ.copy()
        environment.update({
            "BENCH_OUT": str(directory / "api.json"),
            "BENCH_KINDS": ",".join(worker["kinds"]),
            "BENCH_PLACEMENTS": ",".join(worker["placements"]),
            "BENCH_SIZES": ",".join(map(str, worker["sizes"])),
            "BENCH_TRIALS": str(worker["trials"]),
            # A regular file has no tee pipe to hold open. Keep server errors
            # alongside driver diagnostics, including instance-start failures.
            "POCKET_IC_MUTE_SERVER": "",
            "TMPDIR": str(temporary),
        })
        environment.pop("BENCH_CATALOG_ONLY", None)
        began = time.time_ns() // 1_000_000
        print(f"START {name}", flush=True)
        with (directory / "run.log").open("xb") as log:
            process = subprocess.Popen([str(runner)], cwd=root, env=environment,
                                       stdout=log, stderr=subprocess.STDOUT)
            code = process.wait()
        # PocketIC's server is detached. Match only this worker's unique port
        # file, and only after its driver has exited, before reclaiming it.
        owned_servers = []
        owned_port = str(temporary / f"pocket_ic_{process.pid}.port").encode()
        server_binary = str((root / "../ver1/tmp/pocketic16/pocket-ic").resolve()).encode()
        for candidate in Path("/proc").iterdir():
            if not candidate.name.isdecimal():
                continue
            try:
                command = (candidate / "cmdline").read_bytes().split(b"\0")
                if command and command[0] == server_binary and owned_port in command:
                    server_pid = int(candidate.name)
                    os.kill(server_pid, signal.SIGTERM)
                    owned_servers.append(server_pid)
            except (FileNotFoundError, ProcessLookupError, PermissionError):
                pass
        result = {"id": name, "pid": process.pid, "exit_code": code,
                  "started_unix_ms": began, "finished_unix_ms": time.time_ns() // 1_000_000,
                  "output": str((directory / "api.json").relative_to(plan_path.parent)),
                  "temporary_directory": str(temporary),
                  "owned_servers_stopped": owned_servers,
                  "role": worker.get("role", "measurement")}
        if code == 0:
            raw = json.loads((directory / "api.json").read_text())
            assert raw["status"] == "complete", name
            result["samples"] = len(raw["samples"])
            result["sha256"] = digest(directory / "api.json")
        print(f"{'PASS' if code == 0 else 'FAIL'} {name}: {result}", flush=True)
        return result

    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as executor:
        futures = [executor.submit(execute, worker) for worker in workers]
        for future in concurrent.futures.as_completed(futures):
            results.append(future.result())
    assert digest(runner) == plan["runner_sha256"]
    assert digest(plan_path) == plan_hash, "plan changed during execution"
    assert digest(Path(__file__)) == launcher_hash, "launcher changed during execution"
    assert digest(source_manifest) == plan["source_manifest_sha256"]
    for relative, expected in json.loads(source_manifest.read_text()).items():
        assert digest(root / relative) == expected, f"changed source: {relative}"
    for relative, expected in plan["artifacts"].items():
        assert digest(root / relative) == expected, f"changed artifact: {relative}"
    outcome = {"plan_sha256": plan_hash, "launcher_sha256": launcher_hash,
               "jobs": args.jobs, "started_unix_ms": start,
               "finished_unix_ms": time.time_ns() // 1_000_000, "workers": results}
    with (plan_path.parent / "execution.json").open("x") as stream:
        json.dump(outcome, stream, indent=2)
        stream.write("\n")
    assert all(result["exit_code"] == 0 for result in results), "failed shard; preserve its evidence"


if __name__ == "__main__":
    main()
