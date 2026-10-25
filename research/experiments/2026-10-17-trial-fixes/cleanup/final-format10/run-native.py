#!/usr/bin/env python3
"""Record the unchanged combined native/static check and recursive fixture."""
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
bash ver1/tools/check.sh
cargo test --offline --locked --all-features \\
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml \\
  --target "$ICRUSTMEM_HOST_TARGET"
'''
command = ["flock", str(repository / "ver1/tmp/trial-fixes-build.lock"),
           "bash", "-e", "-o", "pipefail", "-c", script]
started = datetime.now(timezone.utc).isoformat()
before = time.monotonic()
with (lane / "full-check.log").open("w") as log:
    process = subprocess.run(command, cwd=repository, env=environment,
                             stdout=log, stderr=subprocess.STDOUT)
elapsed = time.monotonic() - before
execution = {"command": command, "started_at": started,
             "finished_at": datetime.now(timezone.utc).isoformat(),
             "wall_seconds_including_build_lock": elapsed,
             "exit_code": process.returncode, "log": "full-check.log"}
(lane / "native-execution.json").write_text(json.dumps(execution, indent=2) + "\n")
if process.returncode:
    raise SystemExit(process.returncode)
subprocess.run(verify, check=True)
contents = (lane / "full-check.log").read_text()
results = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", contents, re.M)
assert results and all(int(failed) == 0 for _, failed, _ in results)
summary = {"status": "passed", "source_id": json.loads(inventory.read_text())["sdk_source_id"],
           "rust_test_executions": sum(int(passed) for passed, _, _ in results),
           "ignored": sum(int(ignored) for _, _, ignored in results),
           "rust_suites": len(results), "execution": execution,
           "log_sha256": hashlib.sha256(contents.encode()).hexdigest(),
           "tail": contents.splitlines()[-25:]}
(lane / "native-summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary))
