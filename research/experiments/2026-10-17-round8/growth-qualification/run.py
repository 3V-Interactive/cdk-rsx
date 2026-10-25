#!/usr/bin/env python3
"""Run independent qualification workers with owned PocketIC cleanup."""
import concurrent.futures
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = Path(os.environ.get("RSX_GROWTH_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round8/growth-qualification")).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts")
spec = importlib.util.spec_from_file_location("lifecycle", ROOT / "bench/tools/run-api-shards.py")
lifecycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lifecycle)
SERVER = (ROOT / "ver1/tmp/pocketic16/pocket-ic").resolve()


def run(case):
    stage, config, placement = case
    label = f"{stage}-{config}-{placement}"
    temporary = Path(tempfile.mkdtemp(prefix="q", dir=ROOT / "bench/tmp"))
    process = None
    result = {"label": label, "temporary": str(temporary), "started_unix_ms": lifecycle.now_ms()}
    try:
        environment = os.environ.copy()
        environment.update(TMPDIR=str(temporary), POCKET_IC_BIN=str(SERVER),
                           RSX_REPOSITORY=str(ROOT), POCKET_IC_MUTE_SERVER="",
                           RSX_GROWTH_QUALIFICATION_OUT=str(OUT))
        runner = OUT / "runner.bin"
        result["runner_sha256"] = lifecycle.digest(runner)
        with (OUT / f"{label}.log").open("xb") as log:
            process = subprocess.Popen([str(runner), stage, config, placement], cwd=ROOT,
                                       env=environment, stdout=log, stderr=subprocess.STDOUT)
            result["pid"] = process.pid
            result["exit_code"] = process.wait()
        if result["exit_code"] != 0:
            raise RuntimeError(f"{label} runner failed; see its log")
        report = OUT / f"{label}.json"
        raw = json.loads(report.read_text())
        assert raw["status"] == "complete"
        assert raw["provenance_checked_before_execution_and_report"] is True
        result.update(report_sha256=lifecycle.digest(report), status="complete")
    except BaseException as error:
        result.update(status="failed", error=str(error))
    finally:
        cleaned = True
        try:
            if process is not None:
                result["driver_cleanup"] = lifecycle.stop_driver(process)
                cleaned = result["driver_cleanup"]["reaped"]
                if cleaned:
                    port = temporary / f"pocket_ic_{process.pid}.port"
                    result["server_cleanup"] = [lifecycle.stop_server(identity, SERVER, port)
                        for identity in lifecycle.owned_servers(SERVER, port)]
                    cleaned = all(row["stopped"] for row in result["server_cleanup"])
                    result["remaining_owned_servers"] = len(lifecycle.owned_servers(SERVER, port))
                    cleaned = cleaned and result["remaining_owned_servers"] == 0
            if cleaned:
                shutil.rmtree(temporary)
                result["temporary_removed"] = True
        except BaseException as error:
            cleaned = False
            result["cleanup_error"] = str(error)
        if not cleaned:
            result["status"] = "failed"
        result["finished_unix_ms"] = lifecycle.now_ms()
    print(f"{label}: {result['status']}", flush=True)
    return result


def main():
    subprocess.run(["python3", str(HERE / "freeze.py"), "verify"], check=True)
    assert sys.argv[1:] in ([], ["--large"]), "only the separately granted --large stage is supported"
    stage = "large" if sys.argv[1:] else "core"
    cases = [(stage, config, placement) for config in ["none", "100k", "1m"]
             for placement in ["retained", "stable"]]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(run, cases))
    subprocess.run(["python3", str(HERE / "freeze.py"), "verify"], check=True)
    report = {"status": "complete" if all(row["status"] == "complete" for row in results) else "failed",
              "stage": stage, "pocket_ic_sha256": lifecycle.digest(SERVER), "workers": results}
    lifecycle.publish_json(OUT / f"{stage}-execution.json", report)
    raise SystemExit(0 if report["status"] == "complete" else 1)


if __name__ == "__main__":
    main()
