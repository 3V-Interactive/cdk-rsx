#!/usr/bin/env python3
"""Run two unchanged real canonical revision pipelines under one outer batch lock."""

from datetime import datetime, timezone
import fcntl
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

LANE = Path(__file__).resolve().parent
REPO = LANE.parents[4]
SDK = REPO / "ver1"
FIXTURE = SDK / "tests/fixtures/recursive-folders"
REFERENCE = LANE.parents[1] / "cleanup/artifacts/standalone"
OUTPUT = LANE / "artifacts"
SUFFIXES = ("wasm", "did", "memory.json", "inspect.json", "toolchain.txt", "build.json")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def save(name, value):
    (LANE / name).write_text(json.dumps(value, indent=2) + "\n")


def now():
    return datetime.now(timezone.utc).isoformat()


def sources():
    paths = {SDK / name for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml")}
    for folder in (SDK / "crates", SDK / "tools", FIXTURE):
        for path in folder.rglob("*"):
            if path.is_file() and path.suffix in {".rs", ".toml", ".lock", ".py", ".sh"}:
                paths.add(path)
    return {str(path.relative_to(REPO)): digest(path) for path in sorted(paths)}


def descendants(pid):
    found = set()
    pending = [pid]
    while pending:
        current = pending.pop()
        if current in found:
            continue
        found.add(current)
        try:
            for task in Path(f"/proc/{current}/task").iterdir():
                try:
                    pending.extend(map(int, (task / "children").read_text().split()))
                except (FileNotFoundError, ProcessLookupError):
                    pass
        except (FileNotFoundError, ProcessLookupError):
            pass
    return found


def process(pid):
    folder = Path(f"/proc/{pid}")
    try:
        command = (folder / "cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace").strip()
        wait = (folder / "wchan").read_text().strip()
        gates = []
        for entry in (folder / "fd").iterdir():
            try:
                target = os.readlink(entry)
                if ".cdk-rsx-build-locks/" in target:
                    gates.append({"fd": int(entry.name), "path": target,
                                  "fdinfo": (folder / "fdinfo" / entry.name).read_text()})
            except (FileNotFoundError, ProcessLookupError):
                pass
        return {"pid": pid, "command": command, "wchan": wait, "gates": gates}
    except (FileNotFoundError, ProcessLookupError):
        return None


def verify_checksums(directory, stem):
    result = []
    for line in (directory / f"{stem}.SHA256SUMS").read_text().splitlines():
        expected, filename = line.split("  ", 1)
        actual = digest(directory / filename)
        if actual != expected:
            raise ValueError(f"checksum mismatch: {directory / filename}")
        result.append({"filename": filename, "sha256": actual})
    if len(result) != 6:
        raise ValueError(f"expected six artifacts in {stem}'s checksum receipt")
    return result


def main():
    if (LANE / "execution.json").exists():
        raise ValueError("this evidence run already exists; do not overwrite it")
    env = os.environ.copy()
    env.update(CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0", CARGO_NET_OFFLINE="true",
               CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0", PYTHONDONTWRITEBYTECODE="1")
    if Path(env["CARGO_TARGET_DIR"]).resolve() != SDK / "target":
        raise ValueError("qualification must use the ordinary shared SDK target")
    if Path(env["CARGO_HOME"]).resolve() != SDK / ".cargo-home":
        raise ValueError("qualification must reuse the ordinary shared Cargo home")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    common_lock = SDK / "tmp/trial-fixes-build.lock"
    entries = []
    logs = []
    snapshots = []
    seen_snapshots = set()
    started_ns = time.monotonic_ns()
    execution = {"started_utc": now(), "common_batch_lock": str(common_lock),
                 "driver_sha256": digest(Path(__file__)),
                 "manifest": str(FIXTURE / "Cargo.toml"), "library": "recursive_folders_canister",
                 "target_directory": env["CARGO_TARGET_DIR"], "cargo_home": env["CARGO_HOME"],
                 "jobs": 3, "simultaneous_pipelines": True, "fakes_or_source_edits": False}
    with common_lock.open("a+b") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        execution["batch_lock_acquired_utc"] = now()
        before = sources()
        save("sources-before.json", before)
        serial = {f"recursive-v{revision}.{suffix}": digest(REFERENCE / f"recursive-v{revision}.{suffix}")
                  for revision in (1, 2) for suffix in (*SUFFIXES, "SHA256SUMS")}
        save("serial-references-before.json", serial)
        try:
            for revision in (1, 2):
                stem = f"concurrent-recursive-v{revision}"
                argv = [sys.executable, str(SDK / "tools/build-app.py"), "--manifest-path", str(FIXTURE / "Cargo.toml"),
                        "--out-dir", str(OUTPUT), "--name", stem, "--offline", "--locked"]
                if revision == 2:
                    argv.extend(["--features", "revision-two"])
                log = (LANE / f"v{revision}.log").open("w")
                logs.append(log)
                launched = time.monotonic_ns()
                child = subprocess.Popen(argv, cwd=REPO, env=env, stdout=log, stderr=subprocess.STDOUT,
                                         start_new_session=True)
                entry = {"revision": revision, "name": stem, "argv": argv, "pid": child.pid,
                         "started_utc": now(), "started_ns": launched, "child": child}
                entries.append(entry)
                print(f"Started real V{revision} canonical pipeline PID {child.pid}", flush=True)
            deadline = time.monotonic() + 600
            while any(entry["child"].poll() is None for entry in entries):
                if time.monotonic() > deadline:
                    raise TimeoutError("concurrent build pair exceeded ten minutes")
                for entry in entries:
                    child = entry["child"]
                    if child.poll() is not None:
                        if "finished_ns" not in entry:
                            entry.update(finished_ns=time.monotonic_ns(), finished_utc=now(), exit_code=child.returncode)
                            print(f"V{entry['revision']} exited {child.returncode}", flush=True)
                        continue
                    for pid in descendants(child.pid):
                        observation = process(pid)
                        if not observation:
                            continue
                        signature = json.dumps(observation, sort_keys=True)
                        if signature not in seen_snapshots:
                            seen_snapshots.add(signature)
                            snapshots.append({"revision": entry["revision"], "at_ns": time.monotonic_ns(),
                                              "at_utc": now(), **observation})
                time.sleep(0.05)
            for entry in entries:
                child = entry["child"]
                code = child.wait()
                entry.setdefault("finished_ns", time.monotonic_ns())
                entry.setdefault("finished_utc", now())
                entry["exit_code"] = code
                if code:
                    raise ValueError(f"V{entry['revision']} failed with {code}; inspect its log")
            save("process-observations.json", snapshots)
            overlap = min(e["finished_ns"] for e in entries) - max(e["started_ns"] for e in entries)
            if overlap <= 0:
                raise ValueError("the real canonical processes did not overlap")
            execution["pipeline_overlap_seconds"] = overlap / 1e9
            comparisons = []
            for entry in entries:
                revision, stem = entry["revision"], entry["name"]
                checksums = verify_checksums(OUTPUT, stem)
                reference_checksums = verify_checksums(REFERENCE, f"recursive-v{revision}")
                fields = {}
                for suffix in SUFFIXES:
                    actual = OUTPUT / f"{stem}.{suffix}"
                    reference = REFERENCE / f"recursive-v{revision}.{suffix}"
                    equal = actual.read_bytes() == reference.read_bytes()
                    fields[suffix] = {"sha256": digest(actual), "serial_sha256": digest(reference),
                                      "byte_identical": equal, "bytes": actual.stat().st_size}
                    if not equal:
                        raise ValueError(f"serial/concurrent bytes differ for V{revision} {suffix}")
                receipt = json.loads((OUTPUT / f"{stem}.build.json").read_text())
                expected_features = ["revision-two"] if revision == 2 else []
                if receipt["features"] != expected_features:
                    raise ValueError(f"wrong feature receipt for V{revision}")
                comparisons.append({"revision": revision, "features": receipt["features"],
                                    "feature_options": receipt["feature_options"], "artifacts": fields,
                                    "published_checksums": checksums, "serial_checksums": reference_checksums})
            if (OUTPUT / "concurrent-recursive-v1.did").read_bytes() != (OUTPUT / "concurrent-recursive-v2.did").read_bytes():
                raise ValueError("this qualification requires a same-interface revision pair")
            if (OUTPUT / "concurrent-recursive-v1.wasm").read_bytes() == (OUTPUT / "concurrent-recursive-v2.wasm").read_bytes():
                raise ValueError("revision modules unexpectedly have identical implementation bytes")
            leftovers = [str(p) for p in OUTPUT.glob(".cdk-rsx-build-*") if p.name != ".cdk-rsx-build-locks"]
            if leftovers:
                raise ValueError(f"private staging was not removed: {leftovers}")
            after = sources()
            save("sources-after.json", after)
            if before != after:
                raise ValueError("source/lockfile content changed during concurrent qualification")
            serial_after = {name: digest(REFERENCE / name) for name in serial}
            save("serial-references-after.json", serial_after)
            if serial != serial_after:
                raise ValueError("serial reference artifacts changed")
            execution.update(status="passed", same_interface=True, source_inputs=len(before), sources_unchanged=True,
                             serial_references_unchanged=True, private_staging_leftovers=leftovers,
                             byte_identical_serial_comparisons=comparisons)
        finally:
            for entry in entries:
                child = entry["child"]
                if child.poll() is None:
                    child.send_signal(signal.SIGINT)
                    try:
                        child.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        for pid in reversed(sorted(descendants(child.pid))):
                            try:
                                os.kill(pid, signal.SIGKILL)
                            except ProcessLookupError:
                                pass
                        child.wait()
                entry["exit_code"] = child.returncode
            for log in logs:
                log.close()
            execution["pipelines"] = [{key: value for key, value in entry.items() if key != "child"} for entry in entries]
            execution["owned_processes_reaped"] = all(entry["child"].poll() is not None for entry in entries)
            execution["finished_utc"] = now()
            execution["elapsed_seconds"] = (time.monotonic_ns() - started_ns) / 1e9
            save("process-observations.json", snapshots)
            save("execution.json", execution)
    print(json.dumps({key: value for key, value in execution.items() if key != "byte_identical_serial_comparisons"}, indent=2))


if __name__ == "__main__":
    main()
