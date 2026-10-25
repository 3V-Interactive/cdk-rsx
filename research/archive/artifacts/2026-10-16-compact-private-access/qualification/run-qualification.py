#!/usr/bin/env python3
"""Execute the two frozen IC qualification runners with owned-process cleanup."""
import concurrent.futures
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
Q = Path(os.environ.get("RSX_QUALIFICATION_DIR", str(ROOT / "research/artifacts/2026-10-16-compact-access/qualification"))).resolve()
spec = importlib.util.spec_from_file_location("lifecycle", ROOT / "bench/tools/run-api-shards.py")
lifecycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lifecycle)
server = (ROOT / "ver1/tmp/pocketic16/pocket-ic").resolve()


def run(label):
    temporary = Path(tempfile.mkdtemp(prefix="p", dir=ROOT / "bench/tmp"))
    process = None
    result = {"label": label, "temporary": str(temporary), "started_unix_ms": lifecycle.now_ms()}
    try:
        environment = os.environ.copy()
        environment.update(TMPDIR=str(temporary), POCKET_IC_BIN=str(server), POCKET_IC_MUTE_SERVER="",
                           ICRUSTMEM_IC_REPORT="tests/ic/compact-access-report.json")
        runner = Q / f"{label}-runner.bin"
        result["runner_sha256"] = lifecycle.digest(runner)
        with (Q / f"{label}.log").open("xb") as out:
            process = subprocess.Popen([str(runner)], cwd=ROOT / "ver1", env=environment,
                                       stdout=out, stderr=subprocess.STDOUT)
            result["pid"] = process.pid
            result["exit_code"] = process.wait()
        if result["exit_code"] != 0:
            raise RuntimeError(f"{label} runner failed, see its log")
        if label == "apps":
            shutil.copy2(ROOT / "ver1/tests/apps/report.json", Q / "apps-report.json")
        else:
            shutil.copy2(ROOT / "ver1/tests/ic/compact-access-report.json", Q / "ic-report.json")
        report = Q / f"{label}-report.json"
        raw = json.loads(report.read_text())
        assert raw["provenance_checked_before_execution_and_report"] is True
        result.update(report_sha256=lifecycle.digest(report), status="complete")
    except BaseException as error:
        result.update(status="failed", error=str(error))
    finally:
        cleaned = True
        if process is not None:
            result["driver_cleanup"] = lifecycle.stop_driver(process)
            cleaned = result["driver_cleanup"]["reaped"]
            port = temporary / f"pocket_ic_{process.pid}.port"
            result["server_cleanup"] = [lifecycle.stop_server(identity, server, port)
                for identity in lifecycle.owned_servers(server, port)]
            cleaned = cleaned and all(row["stopped"] for row in result["server_cleanup"])
            result["remaining_owned_servers"] = len(lifecycle.owned_servers(server, port))
            cleaned = cleaned and result["remaining_owned_servers"] == 0
        if cleaned:
            shutil.rmtree(temporary)
            result["temporary_removed"] = True
        else:
            result["status"] = "failed"
        result["finished_unix_ms"] = lifecycle.now_ms()
    print(f"{label}: {result['status']}", flush=True)
    return result


subprocess.run(["python3", str(Q / "freeze.py"), "verify"], check=True)
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    results = list(pool.map(run, ("apps", "ic")))
subprocess.run(["python3", str(Q / "freeze.py"), "verify"], check=True)
report = {"status": "complete" if all(row["status"] == "complete" for row in results) else "failed",
          "pocket_ic_sha256": lifecycle.digest(server), "workers": results}
lifecycle.publish_json(Q / "execution.json", report)
raise SystemExit(0 if report["status"] == "complete" else 1)
