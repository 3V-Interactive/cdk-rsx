#!/usr/bin/env python3
"""Overlay the frozen current SDK only after the exact baseline is archived."""
from pathlib import Path
import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import time
import tomllib

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"
SNAPSHOT = ROOT / "ver1/tmp/pf"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


assert json.loads((OUT / "baseline-run.json").read_text())["status"] == "complete"
assert not (OUT / "candidate-overlay.json").exists()
with (ROOT / "ver1/tmp/trial-fixes-build.lock").open("a") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX)
    baseline = json.loads((OUT / "baseline-source.json").read_text())
    freeze_path = ROOT / "research/experiments/2026-10-17-trial-fixes/source-frozen.json"
    freeze = json.loads(freeze_path.read_text())
    for name, expected in freeze["files"].items():
        assert sha(ROOT / name) == expected, "current frozen source changed: " + name
    for name, expected in baseline["files"].items():
        if name.startswith("bench/"):
            assert sha(ROOT / name) == expected, "benchmark input changed before authorized lock update: " + name
    paths = {name for name in baseline["files"] if name.startswith("ver1/") and (ROOT / name).is_file()}
    paths.update(freeze["files"])
    copied = {}
    for name in sorted(paths):
        source, target = ROOT / name, SNAPSHOT / name
        target.parent.mkdir(parents=True, exist_ok=True)
        # Deliberately write new mtimes. copy2 could preserve an older source
        # timestamp and let Cargo reuse a baseline artifact after the overlay.
        shutil.copyfile(source, target)
        os.utime(target, None)
        copied[name] = {"sha256": sha(target), "mtime_ns": target.stat().st_mtime_ns}
    # These are existence-only publication witnesses in check-api-coverage.py;
    # they are outside fingerprint.py and the compiler dep-info closure. Preserve
    # their exact per-revision bytes separately, without altering frozen archives.
    witnesses = {}
    for name in ("convention.md", "ver1/docs/verification.md"):
        target = SNAPSHOT / name
        old_hash = sha(target)
        shutil.copyfile(ROOT / name, target)
        witnesses[name] = {"baseline_sha256": old_hash, "candidate_sha256": sha(target),
                           "role": "noncompiled classification/publication witness"}
    old_lock_bytes = (SNAPSHOT / "bench/Cargo.lock").read_bytes()
    env = os.environ.copy()
    env.update(CARGO_HOME=str(ROOT / "ver1/.cargo-home"), CARGO_TARGET_DIR=str(ROOT / "bench/target"),
               CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0", RUSTFLAGS="")
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    with (OUT / "candidate-lock-metadata.json").open("w") as stdout, (OUT / "candidate-lock-update.log").open("w") as stderr:
        subprocess.run(["bash", "-c", 'source ../ver1/tools/env.sh; cargo metadata --offline --format-version=1'],
                       cwd=SNAPSHOT / "bench", env=env, stdout=stdout, stderr=stderr, check=True)
    new_lock_bytes = (SNAPSHOT / "bench/Cargo.lock").read_bytes()
    before, after = tomllib.loads(old_lock_bytes.decode()), tomllib.loads(new_lock_bytes.decode())
    stores = [package for package in before["package"] if package["name"] == "cdk-rsx-store"]
    assert len(stores) == 1 and "ic_principal" not in stores[0]["dependencies"]
    stores[0]["dependencies"] = sorted(stores[0]["dependencies"] + ["ic_principal"])
    assert before == after, "unexpected package/version/source or lock edge change"
    # The parent explicitly authorized this generated existing-dependency edge
    # in the real benchmark lockfile so its normal --locked build stays usable.
    assert (ROOT / "bench/Cargo.lock").read_bytes() == old_lock_bytes
    (ROOT / "bench/Cargo.lock").write_bytes(new_lock_bytes)
    shutil.copyfile(freeze_path, OUT / "candidate-global-source-frozen.json")
    receipt = {"status": "complete", "sdk_source_id": freeze["sdk_source_id"],
        "baseline": baseline["baseline"], "snapshot": str(SNAPSHOT.relative_to(ROOT)),
        "copied_current_sdk_inputs": copied,
        "noncompiled_classification_witnesses": witnesses,
        "mtime_policy": "copyfile followed by utime(now); no preserved historical source timestamps",
        "completed_unix_ns": time.time_ns(),
        "bench_lock_change": {"old_sha256": hashlib.sha256(old_lock_bytes).hexdigest(),
            "new_sha256": hashlib.sha256(new_lock_bytes).hexdigest(),
            "only_change": "Existing cdk-rsx-store -> ic_principal dependency edge; all package/version/source identities unchanged"}}
    (OUT / "candidate-overlay.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"sdk_source_id": receipt["sdk_source_id"], "copied_inputs": len(copied),
                      "bench_lock_change": receipt["bench_lock_change"]}))
