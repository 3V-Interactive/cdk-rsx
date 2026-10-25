#!/usr/bin/env python3
"""Retry only the environment-masked Wasm checker and pending recursive tests."""
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

lane = Path(__file__).resolve().parent
repository = lane.parents[4]
inventory = lane / "qualified-source-frozen.json"
verify = [sys.executable, str(lane / "verify-freeze.py"), str(repository), str(inventory)]
subprocess.run(verify, check=True)
environment = dict(os.environ)
environment.update(CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0", CARGO_NET_OFFLINE="true",
                   CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0")
script = '''source ver1/tools/env.sh
unset CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
cd ver1
python3 tools/check-wasm-contracts.py
cd ..
cargo test --offline --locked --all-features \\
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml \\
  --target "$ICRUSTMEM_HOST_TARGET"
'''
command = ["flock", str(repository / "ver1/tmp/trial-fixes-build.lock"),
           "bash", "-e", "-o", "pipefail", "-c", script]
started = datetime.now(timezone.utc).isoformat()
before = time.monotonic()
with (lane / "native-retry.log").open("w") as log:
    process = subprocess.run(command, cwd=repository, env=environment,
                             stdout=log, stderr=subprocess.STDOUT)
execution = {"command": command, "started_at": started,
             "finished_at": datetime.now(timezone.utc).isoformat(),
             "wall_seconds_including_build_lock": time.monotonic() - before,
             "exit_code": process.returncode, "log": "native-retry.log"}
(lane / "native-retry-execution.json").write_text(json.dumps(execution, indent=2) + "\n")
if process.returncode:
    raise SystemExit(process.returncode)
subprocess.run(verify, check=True)
first = (lane / "full-check.log").read_text()
retry = (lane / "native-retry.log").read_text()
assert json.loads((lane / "native-execution.json").read_text())["exit_code"] == 1
for expected in ["read_cannot_write rejected", "lease_cannot_cross_await rejected",
                 "runtime_must_be_synchronous rejected", "scoped read releases Store"]:
    assert expected in retry
results = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                     first + "\n" + retry, re.M)
assert results and all(int(failed) == 0 for _, failed, _ in results)
summary = {
    "status": "all_required_components_passed_across_two_batches",
    "source_id": json.loads(inventory.read_text())["sdk_source_id"],
    "rust_test_executions": sum(int(passed) for passed, _, _ in results),
    "ignored": sum(int(ignored) for _, _, ignored in results),
    "rust_suites": len(results),
    "initial_execution_receipt": "native-execution.json",
    "initial_exit_code": 1,
    "retry_execution_receipt": "native-retry-execution.json",
    "retry_exit_code": 0,
    "reason_for_retry": "Empty inherited CARGO_ENCODED_RUSTFLAGS masked the unchanged Wasm checker's explicit RUSTFLAGS; unset both in the artifact wrapper, no SDK/oracle edits",
    "first_log_sha256": hashlib.sha256(first.encode()).hexdigest(),
    "retry_log_sha256": hashlib.sha256(retry.encode()).hexdigest(),
    "retry_tail": retry.splitlines()[-25:],
}
(lane / "native-summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary))
