#!/usr/bin/env python3
"""Own a PocketIC server and reap it even when the Rust qualification fails."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

root = Path('/srv/shared/code/icrustmem')
server = Path(os.environ.get("POCKET_IC_BIN", root / "ver1/tmp/pocketic16/pocket-ic"))
runner = Path(os.environ.get("TAKT_IC_RUNNER", root / "ver1/target/x86_64-unknown-linux-gnu/debug/rrt-takt-ic"))
with tempfile.TemporaryDirectory(prefix="phase4-takt-ic-", dir=root / "rrt/tmp") as temp:
    port = Path(temp) / "port"
    with open(root / "rrt/tmp/phase4-takt-pocketic.log", "w") as log:
        process = subprocess.Popen([str(server), "--port-file", str(port), "--ttl", "600"], stdout=log, stderr=log)
        try:
            for _ in range(200):
                if port.exists() and port.read_text().strip():
                    break
                if process.poll() is not None:
                    raise RuntimeError("PocketIC exited before writing its port")
                time.sleep(.1)
            env = dict(os.environ, POCKET_IC_BIN=str(server), POCKET_IC_URL="http://127.0.0.1:" + port.read_text().strip())
            result = subprocess.run([str(runner), *sys.argv[1:]], env=env, cwd=root)
        finally:
            process.terminate()
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
        sys.exit(result.returncode)
