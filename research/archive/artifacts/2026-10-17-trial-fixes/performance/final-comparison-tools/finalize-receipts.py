#!/usr/bin/env python3
"""Record final source guards, process reaping and host phase timings."""
from datetime import datetime
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"
SNAPSHOT = ROOT / "ver1/tmp/pf"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--candidate-label", choices=("candidate", "candidate-fixed"), default="candidate")
args = parser.parse_args()
label_name = args.candidate_label
freeze = json.loads((OUT / f"{label_name}-global-source-frozen.json").read_text())
assert all(sha(ROOT / name) == expected for name, expected in freeze["files"].items())
result = {"checked_unix_ns": time.time_ns(), "sdk_source_id": freeze["sdk_source_id"],
          "frozen_current_files_verified": len(freeze["files"]), "runs": {}}
for label in ("baseline", label_name):
    state = json.loads((OUT / f"{label}-run.json").read_text())
    assert state["status"] == "complete"
    run = ROOT / state["final_run"]
    execution = json.loads((run / "execution.json").read_text())
    assert execution["status"] == "complete" and len(execution["workers"]) == 78
    drivers, servers = [], []
    for worker in execution["workers"]:
        driver = worker["driver_cleanup"]
        assert driver["reaped"] and driver["exit_code"] == 0
        assert not (Path("/proc") / str(driver["pid"])).exists()
        drivers.append(dict(id=worker["id"], pid=driver["pid"], reaped=True, proc_present=False))
        assert worker["temporary_removed"]
        for server in worker["server_cleanup"]:
            stat = Path("/proc") / str(server["pid"]) / "stat"
            fields = stat.read_text().rsplit(")", 1)[1].split() if stat.exists() else None
            same = fields is not None and fields[19] == server["start"]
            assert server["stopped"] and not same
            servers.append(dict(id=worker["id"], pid=server["pid"], start=server["start"],
                current_start=fields[19] if fields else None, same_identity_present=same))
    phases = {name: (run / f"phase-{name}.txt").read_text().strip()
              for name in ("started", "built", "measured", "reported")}
    seconds = lambda name: datetime.fromisoformat(phases[name].replace("Z", "+00:00")).timestamp()
    result["runs"][label] = {"path": state["final_run"], "phases": phases,
        "build_seconds": seconds("built") - seconds("started"),
        "measurement_seconds": (execution["after"]["checked_unix_ms"] - execution["started_unix_ms"]) / 1000,
        "execution_sha256": sha(run / "execution.json"), "drivers": drivers, "servers": servers,
        "remaining_owned_processes": [], "temporary_directories_removed": True,
        "source_manifest_sha256": sha(run / "source-manifest.json"),
        "source_archive_sha256": sha(run / "source-inputs.tar.gz"),
        "compiler_input_audit_sha256": sha(run / "compiler-input-audit.json"),
        "build_log_sha256": sha(run / "build.log")}

candidate = ROOT / result["runs"][label_name]["path"]
manifest = json.loads((candidate / "source-manifest.json").read_text())
assert all(sha(SNAPSHOT / "bench" / name) == expected for name, expected in manifest.items())
log = (candidate / "build.log").read_text()
assert "Compiling cdk-rsx-store v" in log and "Compiling cdk-rsx v" in log
prepared = OUT / f"{label_name}-preparation-manifests"
prepared.mkdir()
preparation = {}
for source in sorted((SNAPSHOT / "bench/artifacts/api").glob("*.json")):
    if source.name.endswith((".memory.json", ".inspect.json")):
        shutil.copyfile(source, prepared / source.name)
        preparation[source.name] = sha(source)
assert len(preparation) == 52
result.update(candidate_source_inputs_verified=len(manifest),
    candidate_preparation_manifests=preparation,
    host_timing_scope="Warm-cache host timings include orchestration and shared-machine activity; not matched compile-cost or IC latency claims.",
    recompilation_evidence="Candidate build.log explicitly records Store and SDK compilation after overlay copyfile+utime(now).")
target = OUT / ("final-receipts.json" if label_name == "candidate" else "final-fixed-receipts.json")
assert not target.exists()
target.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"source_id": result["sdk_source_id"], "runs": {
    label: {name: value[name] for name in ("path", "build_seconds", "measurement_seconds", "remaining_owned_processes")}
    for label, value in result["runs"].items()}}))
