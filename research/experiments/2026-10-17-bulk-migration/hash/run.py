#!/usr/bin/env python3
"""Existing official-client server lifecycle; all state owned by this lane."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[3]
spec=importlib.util.spec_from_file_location('lifecycle',ROOT/'bench/tools/run-api-shards.py')
lifecycle=importlib.util.module_from_spec(spec);spec.loader.exec_module(lifecycle)
SERVER=Path('/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic').resolve()
suite,=sys.argv[1:]
assert suite in ['smoke','full','default','cold']
label=os.environ.get('HASH_BULK_LABEL',suite)
assert Path(label).name==label
artifacts=Path(os.environ.get('HASH_BULK_ARTIFACTS',HERE/'evidence/artifacts')).resolve()
out=HERE/'evidence'/label
out.mkdir(parents=True,exist_ok=True)
assert not (out/'ic.json').exists()
runner=ROOT/'ver1/target/x86_64-unknown-linux-gnu/release/hash-bulk-ic-runner'
temporary=Path(tempfile.mkdtemp(prefix='hb-',dir='/srv/shared/code/icrustmem/tmp'))
process=None
result={'suite':suite,'label':label,'artifacts':str(artifacts),'started_unix_ms':lifecycle.now_ms(),'temporary':str(temporary)}
try:
    environment=os.environ.copy();environment.update(TMPDIR=str(temporary),POCKET_IC_BIN=str(SERVER),POCKET_IC_MUTE_SERVER='')
    with (out/'ic.log').open('xb') as log:
        command=[str(runner),str(artifacts),str(out/'ic.json'),suite]
        if 'HASH_BULK_SHARD_INDEX' in os.environ:
            command += [os.environ['HASH_BULK_SHARD_INDEX'],os.environ['HASH_BULK_SHARD_COUNT']]
        result['command']=command
        process=subprocess.Popen(command,cwd=ROOT,env=environment,stdout=log,stderr=subprocess.STDOUT)
        result.update(pid=process.pid,exit_code=process.wait(timeout=7200))
    assert result['exit_code']==0
    assert json.loads((out/'ic.json').read_text())['status']=='complete'
    result.update(status='complete',report_sha256=lifecycle.digest(out/'ic.json'),runner_sha256=lifecycle.digest(runner))
except BaseException as error:result.update(status='failed',error=str(error))
finally:
    if process is not None:
        result['driver_cleanup']=lifecycle.stop_driver(process)
        port=temporary/f'pocket_ic_{process.pid}.port'
        result['server_cleanup']=[lifecycle.stop_server(identity,SERVER,port) for identity in lifecycle.owned_servers(SERVER,port)]
        result['remaining_owned_servers']=len(lifecycle.owned_servers(SERVER,port));assert result['remaining_owned_servers']==0
    shutil.rmtree(temporary);result['temporary_removed']=True;result['finished_unix_ms']=lifecycle.now_ms()
    (out/'execution.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result));assert result['status']=='complete'
