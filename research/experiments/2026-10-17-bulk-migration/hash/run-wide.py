#!/usr/bin/env python3
"""Own one official-client server, using existing cleanup helpers."""
import importlib.util,json,os
from pathlib import Path
import shutil,subprocess,tempfile
HERE=Path(__file__).resolve().parent;ROOT=HERE.parents[3]
spec=importlib.util.spec_from_file_location('lifecycle',ROOT/'bench/tools/run-api-shards.py');lifecycle=importlib.util.module_from_spec(spec);spec.loader.exec_module(lifecycle)
server=Path('/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic').resolve();label=os.environ.get('HASH_BULK_WIDE_LABEL','wide');assert Path(label).name==label
suffix=os.environ.get('HASH_BULK_WIDE_SUFFIX','')
out=HERE/'evidence'/label;out.mkdir(parents=True,exist_ok=True);assert not (out/'ic.json').exists()
runner=ROOT/'ver1/target/x86_64-unknown-linux-gnu/release/wide';temporary=Path(tempfile.mkdtemp(prefix='hw-',dir='/srv/shared/code/icrustmem/tmp'));process=None
result={'started_unix_ms':lifecycle.now_ms(),'temporary':str(temporary),'runner_sha256':lifecycle.digest(runner)}
try:
 environment=os.environ.copy();environment.update(TMPDIR=str(temporary),POCKET_IC_BIN=str(server),POCKET_IC_MUTE_SERVER='')
 command=[str(runner),str(HERE/('evidence/artifacts/wide-control'+suffix)/'hash.wasm'),str(HERE/('evidence/artifacts/wide-grouped'+suffix)/'hash.wasm'),str(out/'ic.json')];result['command']=command
 with (out/'ic.log').open('xb') as log:
  process=subprocess.Popen(command,cwd=ROOT,env=environment,stdout=log,stderr=subprocess.STDOUT);result.update(pid=process.pid,exit_code=process.wait(timeout=600))
 assert result['exit_code']==0;assert json.loads((out/'ic.json').read_text())['status']=='complete';result.update(status='complete',report_sha256=lifecycle.digest(out/'ic.json'))
except BaseException as e:result.update(status='failed',error=str(e))
finally:
 if process is not None:
  result['driver_cleanup']=lifecycle.stop_driver(process);port=temporary/f'pocket_ic_{process.pid}.port';result['server_cleanup']=[lifecycle.stop_server(i,server,port)for i in lifecycle.owned_servers(server,port)];result['remaining_owned_servers']=len(lifecycle.owned_servers(server,port));assert result['remaining_owned_servers']==0
 shutil.rmtree(temporary);result['temporary_removed']=True;result['finished_unix_ms']=lifecycle.now_ms();(out/'execution.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result));assert result['status']=='complete'
