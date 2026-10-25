#!/usr/bin/env python3
"""Use the existing PocketIC lifecycle cleanup helpers with the Rust client."""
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
spec = importlib.util.spec_from_file_location('lifecycle', ROOT / 'bench/tools/run-api-shards.py')
lifecycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lifecycle)
SERVER = Path('/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic').resolve()
variant, = sys.argv[1:]
assert variant in ['baseline', 'candidate', 'geometry32', 'geometry-tier32', 'object-only', 'sequence-baseline', 'sequence-object-only']
runner = HERE / 'evidence' / ('sequence-runner.bin' if variant.startswith('sequence-') else 'runner.bin')
name = 'principal-sequence' if variant.startswith('sequence-') else 'principal'
out = HERE / 'evidence' / variant
assert not (out / 'ic.json').exists()
temporary = Path(tempfile.mkdtemp(prefix='p1-', dir='/srv/shared/code/icrustmem/tmp'))
process = None
result = {'variant': variant, 'started_unix_ms': lifecycle.now_ms(), 'temporary': str(temporary)}
try:
    environment = os.environ.copy()
    environment.update(TMPDIR=str(temporary), POCKET_IC_BIN=str(SERVER), POCKET_IC_MUTE_SERVER='')
    with (out / 'ic.log').open('xb') as log:
        process = subprocess.Popen([str(runner),
            str(out / f'wasm/{name}.wasm'), str(out / 'ic.json')],
            cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT)
        result.update(pid=process.pid, exit_code=process.wait(timeout=300))
    assert result['exit_code'] == 0
    assert json.loads((out / 'ic.json').read_text())['status'] == 'complete'
    result.update(status='complete', report_sha256=lifecycle.digest(out / 'ic.json'),
                  runner_sha256=lifecycle.digest(runner))
except BaseException as error:
    result.update(status='failed', error=str(error))
finally:
    if process is not None:
        result['driver_cleanup'] = lifecycle.stop_driver(process)
        port = temporary / f'pocket_ic_{process.pid}.port'
        result['server_cleanup'] = [lifecycle.stop_server(identity, SERVER, port)
            for identity in lifecycle.owned_servers(SERVER, port)]
        result['remaining_owned_servers'] = len(lifecycle.owned_servers(SERVER, port))
        assert result['remaining_owned_servers'] == 0
    shutil.rmtree(temporary)
    result['temporary_removed'] = True
    result['finished_unix_ms'] = lifecycle.now_ms()
    (out / 'execution.json').write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps(result))
assert result['status'] == 'complete'
