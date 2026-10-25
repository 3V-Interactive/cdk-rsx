#!/usr/bin/env python3
"""Run isolated API benchmark shards, preserving failures and cleanup evidence."""
from __future__ import annotations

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
import threading
import time

MIN_FREE_BYTES = 3 * 1024**3
POLL_SECONDS = 0.1
STOP_SECONDS = 5


def digest(path):
    result = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def now_ms():
    return time.time_ns() // 1_000_000


def error_text(error):
    return f"{type(error).__name__}: {error}"


def positive_integer(value):
    number = int(value)
    if number < 1:
        raise argparse.ArgumentTypeError("jobs must be a positive integer")
    return number


def publish_json(path, value):
    """Publish a complete file atomically, never replacing existing evidence."""
    path = Path(path)
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", prefix=".execution-", suffix=".json",
                                         dir=path.parent, delete=False) as stream:
            temporary = Path(stream.name)
            json.dump(value, stream, indent=2)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        # link is atomic and exclusive; unlike rename it cannot replace a winner.
        os.link(temporary, path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def process_snapshot(pid, proc=Path("/proc")):
    try:
        directory = proc / str(pid)
        fields = (directory / "stat").read_text().rsplit(")", 1)[1].split()
        state, start = fields[0], fields[19]
        if state == "Z":
            return {"pid": pid, "start": start, "state": state}
        command = (directory / "cmdline").read_bytes().split(b"\0")
        executable = os.readlink(directory / "exe")
        again = (directory / "stat").read_text().rsplit(")", 1)[1].split()
        if again[19] != start:
            return None
        return {"pid": pid, "start": start, "state": again[0],
                "command": command, "executable": executable}
    except (FileNotFoundError, ProcessLookupError):
        return None


def matches_server(snapshot, binary, port):
    if not snapshot or snapshot["state"] == "Z":
        return False
    command = snapshot.get("command", [])
    binary_bytes, port_bytes = os.fsencode(binary), os.fsencode(port)
    ports = [command[index + 1] for index, token in enumerate(command[:-1])
             if token == b"--port-file"]
    ports += [token.split(b"=", 1)[1] for token in command if token.startswith(b"--port-file=")]
    return (snapshot.get("executable") == str(binary) and command and
            command[0] == binary_bytes and ports == [port_bytes])


def owned_servers(binary, port, proc=Path("/proc")):
    servers = []
    for candidate in proc.iterdir():
        if not candidate.name.isdecimal():
            continue
        try:
            snapshot = process_snapshot(int(candidate.name), proc)
            if matches_server(snapshot, binary, port):
                servers.append(snapshot)
        except PermissionError:
            # Other users' processes cannot own this launcher's private port file.
            continue
    return servers


def server_state(identity, binary, port, proc=Path("/proc")):
    current = process_snapshot(identity["pid"], proc)
    if current is None:
        return "gone"
    if current["start"] != identity["start"]:
        return "identity_changed"
    if current["state"] == "Z":
        return "zombie"
    if not matches_server(current, binary, port):
        return "identity_changed"
    return "running"


def stop_server(identity, binary, port, proc=Path("/proc")):
    result = {"pid": identity["pid"], "start": identity["start"], "signals": []}
    try:
        for number in (signal.SIGTERM, signal.SIGKILL):
            state = server_state(identity, binary, port, proc)
            if state != "running":
                break
            try:
                # Recheck exact executable, private port and start time before
                # each signal, including escalation. Never signal a process group.
                os.kill(identity["pid"], number)
                result["signals"].append(signal.Signals(number).name)
            except ProcessLookupError:
                pass
            deadline = time.monotonic() + STOP_SECONDS
            while server_state(identity, binary, port, proc) == "running" and time.monotonic() < deadline:
                time.sleep(POLL_SECONDS)
        result["final_state"] = server_state(identity, binary, port, proc)
        result["stopped"] = result["final_state"] in {"gone", "zombie", "identity_changed"}
    except Exception as error:
        result.update(stopped=False, error=error_text(error))
    return result


def stop_driver(process):
    result = {"pid": process.pid, "signals": [], "reaped": False}
    try:
        if process.poll() is None:
            process.terminate()
            result["signals"].append("SIGTERM")
        try:
            code = process.wait(timeout=STOP_SECONDS)
        except subprocess.TimeoutExpired:
            process.kill()
            result["signals"].append("SIGKILL")
            code = process.wait(timeout=STOP_SECONDS)
        result.update(exit_code=code, reaped=True)
    except Exception as error:
        result["error"] = error_text(error)
    return result


def verify_inputs(plan_path, plan_hash, launcher, launcher_hash, plan, source_manifest):
    result = {"checked_unix_ms": now_ms(), "status": "failed"}
    try:
        root = Path(plan["bench_root"])
        actual = {"plan_sha256": digest(plan_path), "launcher_sha256": digest(launcher),
                  "runner_sha256": digest(plan["runner"]),
                  "source_manifest_sha256": digest(root / "artifacts/source-manifest.json"),
                  "artifacts": {path: digest(root / path) for path in plan["artifacts"]}}
        result.update(actual)
        require(actual["plan_sha256"] == plan_hash, "plan changed during execution")
        require(actual["launcher_sha256"] == launcher_hash, "launcher changed during execution")
        require(actual["runner_sha256"] == plan["runner_sha256"], "runner changed")
        require(actual["source_manifest_sha256"] == plan["source_manifest_sha256"], "source manifest changed")
        for relative, expected in source_manifest.items():
            require(digest(root / relative) == expected, f"changed source: {relative}")
        require(actual["artifacts"] == plan["artifacts"], "artifact changed")
        result.update(status="verified", source_files=len(source_manifest))
    except Exception as error:
        result["error"] = error_text(error)
    return result


def verify_output(path, worker, catalog):
    raw = json.loads(path.read_text())
    require(raw.get("status") == "complete", "driver output is not complete")
    for field in ("kinds", "placements", "sizes", "trials"):
        require(raw.get(field) == worker[field], f"driver selection differs: {field}")
    expected = {(kind, placement, size, entry["operation"], trial)
                for kind in worker["kinds"] for placement in worker["placements"]
                for size in worker["sizes"] for entry in catalog[kind]
                for trial in range(1, worker["trials"] + 1)}
    observed = set()
    for sample in raw["samples"]:
        key = tuple(sample[field] for field in ("kind", "placement", "size", "operation", "trial"))
        require(sample.get("verified") is True and key not in observed, "unverified or duplicate sample")
        observed.add(key)
    require(observed == expected and bool(expected), "incomplete or unexpected shard sample matrix")
    return {"samples": len(observed), "sha256": digest(path)}


def execute(worker, index, context, cancel):
    root, output_root, runner, catalog = (context[key] for key in ("root", "output_root", "runner", "catalog"))
    directory = output_root / f"worker-{index:04d}"
    result = {"id": worker["id"], "status": "not_started", "pid": None, "exit_code": None,
              "started_unix_ms": now_ms(), "role": worker.get("role", "measurement"),
              "selection": {key: worker[key] for key in ("kinds", "placements", "sizes", "trials")},
              "output": str((directory / "api.json").relative_to(output_root.parent)),
              "driver_cleanup": None, "server_cleanup": [], "temporary_removed": False}
    process, temporary = None, None
    try:
        if cancel.is_set():
            result["status"] = "cancelled"
            return result
        directory.mkdir()
        require(shutil.disk_usage(root).free >= MIN_FREE_BYTES, "less than 3 GiB free")
        temporary = Path(tempfile.mkdtemp(prefix="p", dir=(root / "tmp").resolve()))
        result["temporary_directory"] = str(temporary)
        require(len(os.fsencode(temporary)) <= 60, "benchmark checkout path is too long for IC sockets")
        environment = os.environ.copy()
        environment.update({"RSX_BENCH_ROOT": str(root), "BENCH_OUT": str(directory / "api.json"),
            "BENCH_KINDS": ",".join(worker["kinds"]), "BENCH_PLACEMENTS": ",".join(worker["placements"]),
            "BENCH_SIZES": ",".join(map(str, worker["sizes"])), "BENCH_TRIALS": str(worker["trials"]),
            # A regular file cannot hold a tee pipe open. Retain actual server
            # stderr, including instance-start diagnostics, alongside the driver.
            "POCKET_IC_MUTE_SERVER": "", "TMPDIR": str(temporary)})
        environment.pop("BENCH_CATALOG_ONLY", None)
        print(f"START {worker['id']}", flush=True)
        with (directory / "run.log").open("xb") as log:
            if cancel.is_set():
                result["status"] = "cancelled"
                return result
            process = subprocess.Popen([str(runner)], cwd=root, env=environment,
                                       stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
            result["pid"] = process.pid
            while process.poll() is None:
                if cancel.wait(POLL_SECONDS):
                    result["status"] = "cancelled"
                    return result
            result["exit_code"] = process.returncode
        require(process.returncode == 0, f"driver exited {process.returncode}; see run.log")
        result.update(verify_output(directory / "api.json", worker, catalog), status="complete")
    except Exception as error:
        result.update(status="failed", error=error_text(error))
    finally:
        cleanup_ok = True
        if process is not None:
            result["driver_cleanup"] = stop_driver(process)
            result["exit_code"] = result["driver_cleanup"].get("exit_code", result["exit_code"])
            cleanup_ok = result["driver_cleanup"]["reaped"]
            if cleanup_ok:
                binary = (root / "../ver1/tmp/pocketic16/pocket-ic").resolve()
                port = temporary / f"pocket_ic_{process.pid}.port"
                try:
                    result["server_cleanup"] = [stop_server(server, binary, port)
                        for server in owned_servers(binary, port)]
                    cleanup_ok = all(item["stopped"] for item in result["server_cleanup"])
                except Exception as error:
                    cleanup_ok = False
                    result["cleanup_error"] = error_text(error)
        if temporary is not None and cleanup_ok:
            try:
                shutil.rmtree(temporary)
                result["temporary_removed"] = True
            except Exception as error:
                cleanup_ok = False
                result["cleanup_error"] = error_text(error)
        if not cleanup_ok:
            result["status"] = "failed"
            result.setdefault("cleanup_error", "owned process cleanup was not confirmed")
        result["finished_unix_ms"] = now_ms()
        print(f"{result['status'].upper()} {worker['id']}", flush=True)
    return result


def run(plan_path, jobs=8, cancel=None):
    require(type(jobs) is int and jobs > 0, "jobs must be a positive integer")
    plan_path, launcher = Path(plan_path).resolve(), Path(__file__).resolve()
    execution_path = plan_path.parent / "execution.json"
    require(not execution_path.exists(), f"refusing to overwrite {execution_path}")
    # A claim protects against simultaneous launchers before final atomic publish.
    claim = plan_path.parent / ".execution.lock"
    descriptor = os.open(claim, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    os.close(descriptor)
    cancel = cancel if cancel is not None else threading.Event()
    outcome = {"status": "failed", "jobs": jobs, "effective_jobs": 0,
               "started_unix_ms": now_ms(), "workers": [], "errors": []}
    plan, source_manifest, executor, futures = None, None, None, {}
    interrupted = False
    try:
        require(not execution_path.exists(), f"refusing to overwrite {execution_path}")
        plan_bytes, launcher_bytes = plan_path.read_bytes(), launcher.read_bytes()
        outcome["plan_sha256"] = hashlib.sha256(plan_bytes).hexdigest()
        outcome["launcher_sha256"] = hashlib.sha256(launcher_bytes).hexdigest()
        with (plan_path.parent / "launcher.py").open("xb") as archive:
            archive.write(launcher_bytes)
        plan = json.loads(plan_bytes)
        root, runner = Path(plan["bench_root"]).resolve(), Path(plan["runner"]).resolve()
        workers = plan["workers"]
        require(isinstance(workers, list) and workers, "plan has no workers")
        require(all(isinstance(w.get("id"), str) and w["id"] and
                    all(c.isalnum() or c in "-_" for c in w["id"]) for w in workers), "invalid worker id")
        require(len({worker["id"] for worker in workers}) == len(workers), "duplicate worker id")
        outcome["workers"] = [{"id": worker["id"], "status": "not_started", "exit_code": None,
            "selection": {key: worker[key] for key in ("kinds", "placements", "sizes", "trials")}}
            for worker in workers]
        outcome["effective_jobs"] = min(jobs, len(workers))
        source_manifest = json.loads((root / "artifacts/source-manifest.json").read_text())
        outcome["before"] = verify_inputs(plan_path, outcome["plan_sha256"], launcher,
                                           outcome["launcher_sha256"], plan, source_manifest)
        require(outcome["before"]["status"] == "verified", outcome["before"].get("error", "input verification failed"))
        require(shutil.disk_usage(root).free >= MIN_FREE_BYTES, "less than 3 GiB free")
        catalog_path = root / "api-coverage.json"
        require(source_manifest.get("api-coverage.json") == digest(catalog_path), "coverage inventory is not frozen")
        catalog = json.loads(catalog_path.read_text())["case_catalog"]
        output_root = plan_path.parent / "workers"
        output_root.mkdir()
        (root / "tmp").mkdir(exist_ok=True)
        context = {"root": root, "runner": runner, "output_root": output_root, "catalog": catalog}
        executor = concurrent.futures.ThreadPoolExecutor(max_workers=outcome["effective_jobs"])
        for index, worker in enumerate(workers):
            futures[executor.submit(execute, worker, index + 1, context, cancel)] = index
        for future in concurrent.futures.as_completed(futures):
            outcome["workers"][futures[future]] = future.result()
    except KeyboardInterrupt:
        interrupted = True
        # Set cancellation BEFORE executor shutdown waits for its threads.
        cancel.set()
        outcome["errors"].append("interrupted; cancelling owned workers")
    except Exception as error:
        cancel.set()
        outcome["errors"].append(error_text(error))
    finally:
        if executor is not None:
            # Workers poll cancellation and always clean up their own children.
            executor.shutdown(wait=True, cancel_futures=True)
            for future, index in futures.items():
                if future.cancelled():
                    outcome["workers"][index]["status"] = "cancelled"
                else:
                    try:
                        outcome["workers"][index] = future.result()
                    except BaseException as error:
                        outcome["workers"][index].update(status="failed", error=error_text(error))
        if plan is not None and source_manifest is not None:
            outcome["after"] = verify_inputs(plan_path, outcome["plan_sha256"], launcher,
                                               outcome["launcher_sha256"], plan, source_manifest)
            if outcome["after"]["status"] != "verified":
                outcome["errors"].append(outcome["after"].get("error", "final input verification failed"))
        if cancel.is_set() and (interrupted or not outcome["errors"]):
            outcome["status"] = "cancelled" if not any(w["status"] == "failed" for w in outcome["workers"]) else "failed"
        elif (not outcome["errors"] and outcome["workers"] and
              all(worker["status"] == "complete" for worker in outcome["workers"])):
            outcome["status"] = "complete"
        outcome["finished_unix_ms"] = now_ms()
        try:
            publish_json(execution_path, outcome)
        finally:
            claim.unlink(missing_ok=True)
    return outcome


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("--jobs", type=positive_integer, default=8)
    args = parser.parse_args()
    # SIGTERM, like Ctrl-C, must reach workers before waiting for the pool.
    cancel = threading.Event()
    def interrupted(_number, _frame):
        cancel.set()
    signal.signal(signal.SIGINT, interrupted)
    signal.signal(signal.SIGTERM, interrupted)
    try:
        outcome = run(args.plan, args.jobs, cancel)
    except Exception as error:
        parser.exit(1, f"{error_text(error)}\n")
    print(f"{outcome['status'].upper()}: {args.plan.parent / 'execution.json'}", flush=True)
    raise SystemExit(0 if outcome["status"] == "complete" else 130 if outcome["status"] == "cancelled" else 1)


if __name__ == "__main__":
    main()
