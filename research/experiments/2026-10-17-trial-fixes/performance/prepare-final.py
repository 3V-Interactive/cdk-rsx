#!/usr/bin/env python3
"""Overlay the final format10 freeze, preserving all earlier run receipts."""
from pathlib import Path
import fcntl
import hashlib
import json
import os
import shutil
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"
SNAPSHOT = ROOT / "ver1/tmp/pf"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

assert json.loads((OUT / "singleton-screen-run.json").read_text())["status"] == "complete"
receipt_path = OUT / "candidate-fixed-overlay.json"
assert not receipt_path.exists()
with (ROOT / "ver1/tmp/trial-fixes-build.lock").open("a") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX)
    freeze_path = ROOT / "research/experiments/2026-10-17-trial-fixes/source-frozen.json"
    freeze = json.loads(freeze_path.read_text())
    assert all(sha(ROOT / name) == expected for name, expected in freeze["files"].items())
    prior = json.loads((OUT / "candidate-global-source-frozen.json").read_text())
    assert freeze["sdk_source_id"] != prior["sdk_source_id"]
    baseline = json.loads((OUT / "baseline-source.json").read_text())
    paths = {name for name in baseline["files"] if name.startswith("ver1/") and (ROOT / name).is_file()}
    paths.update(freeze["files"])
    copied = {}
    for name in sorted(paths):
        source, target = ROOT / name, SNAPSHOT / name
        previous = sha(target) if target.exists() else None
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        os.utime(target, None)
        copied[name] = {"previous_sha256": previous, "sha256": sha(target), "mtime_ns": target.stat().st_mtime_ns}
    for name in ("convention.md", "ver1/docs/verification.md"):
        shutil.copyfile(ROOT / name, SNAPSHOT / name)
    assert (ROOT / "bench/Cargo.lock").read_bytes() == (SNAPSHOT / "bench/Cargo.lock").read_bytes()
    for name, expected in baseline["files"].items():
        if name.startswith("bench/") and name != "bench/Cargo.lock":
            assert sha(ROOT / name) == expected == sha(SNAPSHOT / name), name
    shutil.copyfile(freeze_path, OUT / "candidate-fixed-global-source-frozen.json")
    receipt_path.write_text(json.dumps({"status": "complete", "sdk_source_id": freeze["sdk_source_id"],
        "snapshot": str(SNAPSHOT.relative_to(ROOT)), "copied_current_sdk_inputs": copied,
        "mtime_policy": "copyfile followed by utime(now); real Store/SDK recompilation required in build log",
        "completed_unix_ns": time.time_ns()}, indent=2) + "\n")
    print(json.dumps({"sdk_source_id": freeze["sdk_source_id"], "copied_inputs": len(copied)}))
