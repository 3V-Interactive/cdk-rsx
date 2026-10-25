#!/usr/bin/env python3
"""Run both frozen IC gates against one owned, pinned server and reap it."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round9/worktrees/deferred-reclamation')
OUT = Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round9/deferred-reclamation')
SERVER = Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    before = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    assert not subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT)
    version = subprocess.check_output([SERVER, '--version'], text=True).strip()
    assert version == 'pocket-ic-server 16.1.0'
    port = OUT / 'server-port'
    port.unlink(missing_ok=True)
    receipt = OUT / 'ic-receipt.json'
    receipt.unlink(missing_ok=True)
    commands = [
        ['bash', 'ver1/tools/run-standalone.sh', '--run-only', '--recursive-only', str(OUT / 'recursive')],
        ['cargo', 'run', '--offline', '--locked', '--release', '--manifest-path', 'rrt/Cargo.toml',
         '--package', 'rrt-reactor-ic', '--bin', 'rrt-reactor-ic', '--',
         str(OUT / 'reactor/v1/rrt-reactor-probe.wasm'),
         str(OUT / 'reactor/v2/rrt-reactor-probe.wasm'), str(OUT / 'reactor-results.json')],
    ]
    logs = [OUT / 'recursive-run.log', OUT / 'reactor-run.log']
    with (OUT / 'server.log').open('w') as log:
        server = subprocess.Popen([SERVER, '--port-file', port, '--ttl', '600'], stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 30
            while not port.exists() or not port.read_text().strip():
                assert server.poll() is None, 'owned server exited during startup'
                assert time.monotonic() < deadline, 'server startup timeout'
                time.sleep(.1)
            env = dict(os.environ, POCKET_IC_BIN=str(SERVER),
                       POCKET_IC_URL='http://127.0.0.1:' + port.read_text().strip())
            for command, output in zip(commands, logs):
                with output.open('w') as log:
                    subprocess.run(command, cwd=ROOT, env=env, stdout=log,
                                   stderr=subprocess.STDOUT, check=True)
        finally:
            server.terminate()
            try:
                server.wait(timeout=15)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
    assert before == subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    assert not subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT)
    inputs = [OUT / 'recursive/report.json', OUT / 'reactor-results.json',
              OUT / 'reactor/build-receipt.json', OUT / 'native-receipt.json', *logs]
    receipt.write_text(json.dumps({
        'source': before, 'source_clean_before_and_after': True, 'server': str(SERVER),
        'server_sha256': sha(SERVER), 'server_version': version, 'owned_server_reaped': True,
        'timestamp_utc': datetime.datetime.now(datetime.UTC).isoformat(),
        'commands': commands, 'evidence': {str(p): sha(p) for p in inputs},
        'scope': 'actual fresh wasm64 fixture behavior, idle drain, KEEP debt and Reactor first-poll trap recovery; no performance claim',
    }, indent=2) + '\n')
    print(receipt, flush=True)


if __name__ == '__main__':
    main()
