#!/usr/bin/env python3
"""Run the frozen current-baseline diagnostic with exact owned-process cleanup."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
evidence = Path(sys.argv[1]).resolve()
assert evidence.is_relative_to(ROOT) and not (evidence / "execution.json").exists()
experiment = ROOT / "research/experiments/2026-10-17-round2-profile"
spec = importlib.util.spec_from_file_location("lifecycle", ROOT / "bench/tools/run-api-shards.py")
lifecycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lifecycle)
server = (ROOT / "ver1/tmp/pocketic16/pocket-ic").resolve()
runner = evidence / "runner.bin"
shutil.copy2(ROOT / "bench/target/x86_64-unknown-linux-gnu/release/cdk-rsx-current-profile-runner", runner)
paths = [runner, server, evidence / "source-manifest.json", *sorted((evidence / "wasm").glob("*.wasm"))]
before = {str(p): lifecycle.digest(p) for p in paths}
temporary = Path(tempfile.mkdtemp(prefix="p", dir=ROOT / "bench/tmp"))
assert len(os.fsencode(temporary)) <= 60
process = None
record = {"status": "failed", "started_unix_ms": lifecycle.now_ms(),
          "before": before, "temporary": str(temporary)}
try:
    subprocess.run(["python3", str(experiment / "tools/freeze.py"),
                    str(evidence / "source-manifest.json"), "--check"], check=True)
    environment = dict(os.environ, TMPDIR=str(temporary), POCKET_IC_BIN=str(server), POCKET_IC_MUTE_SERVER="")
    command = [str(runner), "--artifacts", str(evidence / "wasm"), "--out", str(evidence / "results.json"),
               "--server", str(server), "--trials", "3"]
    record["command"] = command
    with (evidence / "run.log").open("xb") as log:
        process = subprocess.Popen(command, cwd=ROOT, env=environment,
                                   stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        record["pid"] = process.pid
        record["exit_code"] = process.wait()
    assert record["exit_code"] == 0, "diagnostic driver failed; see run.log"
    raw = json.loads((evidence / "results.json").read_text())
    assert raw["status"] == "complete" and len(raw["samples"]) == raw["expected_samples"] == 117
    assert all(row["verified"] for row in raw["samples"])
    subprocess.run(["python3", str(experiment / "tools/freeze.py"),
                    str(evidence / "source-manifest.json"), "--check"], check=True)
    record["after"] = {str(p): lifecycle.digest(p) for p in paths}
    assert record["after"] == before, "frozen inputs changed during execution"
    record.update(status="complete", samples=117, raw_sha256=lifecycle.digest(evidence / "results.json"))
except BaseException as error:
    record["error"] = str(error)
finally:
    cleaned = True
    if process is not None:
        record["driver_cleanup"] = lifecycle.stop_driver(process)
        cleaned = record["driver_cleanup"]["reaped"]
        port = temporary / f"pocket_ic_{process.pid}.port"
        record["server_cleanup"] = [lifecycle.stop_server(identity, server, port)
                                    for identity in lifecycle.owned_servers(server, port)]
        record["remaining_owned_servers"] = len(lifecycle.owned_servers(server, port))
        cleaned = cleaned and all(x["stopped"] for x in record["server_cleanup"]) and record["remaining_owned_servers"] == 0
    if cleaned:
        shutil.rmtree(temporary)
        record["temporary_removed"] = True
    else:
        record["status"] = "failed"
    record["finished_unix_ms"] = lifecycle.now_ms()
    lifecycle.publish_json(evidence / "execution.json", record)
print(record["status"])
raise SystemExit(0 if record["status"] == "complete" else 1)
