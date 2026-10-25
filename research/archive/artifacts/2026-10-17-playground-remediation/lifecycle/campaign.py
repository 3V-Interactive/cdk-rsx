#!/usr/bin/env python3
"""Frozen correctness qualification; artifacts only, no application source edits."""
import concurrent.futures
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/icrustmem')
BASE = ROOT / 'research/artifacts/2026-10-17-playground-remediation'
LIFE = BASE / 'lifecycle'
NEW = BASE / 'new-collections'
Q = ROOT / 'research/experiments/2026-10-17-new-collections/qualification'
SERVER = ROOT / 'ver1/tmp/pocketic16/pocket-ic'
DRIVERS = [Path(__file__).resolve(), NEW / 'build.sh', ROOT / 'bench/tools/run-api-shards.py']
ENV = os.environ | {'CARGO_TARGET_DIR':str(ROOT/'ver1/target'), 'TMPDIR':str(ROOT/'ver1/tmp'),
                   'CARGO_INCREMENTAL':'0', 'CARGO_BUILD_JOBS':'4', 'PYTHONDONTWRITEBYTECODE':'1',
                   'RSX_NEW_COLLECTIONS_QUALIFICATION_OUT':str(NEW)}

def digest(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as stream:
        for block in iter(lambda:stream.read(1024*1024), b''):
            h.update(block)
    return h.hexdigest()

def write(path, obj):
    with path.open('x') as stream:
        json.dump(obj, stream, indent=2)
        stream.write('\n')

def verify(manifest):
    for name, expected in manifest.items():
        assert digest(ROOT/name)==expected, f'changed frozen input: {name}'

def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

CLEANUP = load_module('owned_cleanup', ROOT/'bench/tools/run-api-shards.py')

def run_logged(label, command, cwd, out):
    result = {'label':label, 'command':command, 'cwd':str(cwd),
              'environment':{k:ENV[k] for k in ['CARGO_TARGET_DIR','TMPDIR','CARGO_INCREMENTAL','CARGO_BUILD_JOBS','PYTHONDONTWRITEBYTECODE','RSX_NEW_COLLECTIONS_QUALIFICATION_OUT']},
              'started_unix_ns':time.time_ns()}
    with (out/f'{label}.log').open('xb') as log:
        process=subprocess.run(command,cwd=cwd,env=ENV,stdout=log,stderr=subprocess.STDOUT)
    result.update(exit_code=process.returncode,finished_unix_ns=time.time_ns(),log_sha256=digest(out/f'{label}.log'))
    write(out/f'{label}-execution.json', result)
    if process.returncode:
        raise RuntimeError(f'{label} failed with {process.returncode}; see log')
    return result

def archive_sources(out, manifest):
    with tarfile.open(out/'source.tar.gz','w:gz') as archive:
        for name in manifest:
            archive.add(ROOT/name,arcname=name,recursive=False)


def prepare():
    subprocess.run([sys.executable,str(ROOT/'ver1/tools/source-manifest.py'),str(LIFE/'source-build.sha256')],check=True,env=ENV)
    files={ROOT/'ver1'/line.split('  ',1)[1] for line in (LIFE/'source-build.sha256').read_text().splitlines()}
    files.update(path for path in (ROOT/'ver1/tests/ic').rglob('*') if path.is_file() and path.suffix in {'.rs','.toml','.lock'})
    files.update(DRIVERS)
    source={str(path.relative_to(ROOT)):digest(path) for path in sorted(files)}
    write(LIFE/'sources.json',source)
    archive_sources(LIFE,source)
    subprocess.run([sys.executable,str(Q/'freeze.py'),'freeze'],check=True,env=ENV)
    archive_sources(NEW,json.loads((NEW/'sources.json').read_text()))
    drivers={str(path.relative_to(ROOT)):digest(path) for path in DRIVERS}
    common={'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
            'driver_inputs':drivers,'pocket_ic_sha256':digest(SERVER),
            'pocket_ic_version':subprocess.check_output([str(SERVER),'--version'],text=True).strip(),
            'native_jobs':4,'scope':'Correctness qualification only; no performance comparison.',
            'source_freeze_released':True,'shared_target_build_requires_parent_slot':True}
    write(LIFE/'campaign-inputs.json',common)
    write(NEW/'campaign-inputs.json',common)
    print(json.dumps({'prepared':True,'lifecycle_source_inputs':len(source),'newcollection_source_inputs':len(json.loads((NEW/'sources.json').read_text()))}))


def check(out):
    verify(json.loads((out/'sources.json').read_text()))
    inputs=json.loads((out/'campaign-inputs.json').read_text())
    verify(inputs['driver_inputs'])
    assert digest(SERVER)==inputs['pocket_ic_sha256']
    if out==NEW:
        subprocess.run([sys.executable,str(Q/'freeze.py'),'verify'],check=True,env=ENV)
    else:
        check_path=LIFE/'current-source-build.sha256'
        subprocess.run([sys.executable,str(ROOT/'ver1/tools/source-manifest.py'),str(check_path)],check=True,env=ENV)
        assert check_path.read_bytes()==(LIFE/'source-build.sha256').read_bytes(),'source closure changed'
        check_path.unlink()


def build_lifecycle():
    check(LIFE)
    run_logged('build', ['bash','-c','set -euo pipefail\nsource tools/env.sh\nbash tools/wasm-retain/build.sh\ncargo build --locked --manifest-path tests/ic/Cargo.toml --release --bin cdk-rsx-ic-tests'], ROOT/'ver1', LIFE)
    check(LIFE)
    target=ROOT/'ver1/target/ic'
    assert (target/'source-before-build.sha256').read_bytes()==(LIFE/'source-build.sha256').read_bytes()
    assert (target/'source-after-build.sha256').read_bytes()==(LIFE/'source-build.sha256').read_bytes()
    archive_dir=LIFE/'artifacts'
    archive_dir.mkdir()
    for source in target.iterdir():
        if source.is_file() and (source.name.startswith('memory-demo-') or source.name in {'SHA256SUMS','source-before-build.sha256','source-after-build.sha256','toolchain.txt'}):
            shutil.copy2(source,archive_dir/source.name)
    host='x86_64-unknown-linux-gnu'
    shutil.copy2(ROOT/f'ver1/target/{host}/release/cdk-rsx-ic-tests',LIFE/'runner.bin')
    shutil.copy2(ROOT/f'ver1/target/{host}/release/cdk-rsx-ic-tests.d',LIFE/'runner.d')
    artifacts={str(path.relative_to(ROOT)):digest(path) for path in archive_dir.iterdir() if path.is_file()}
    artifacts[str((LIFE/'runner.bin').relative_to(ROOT))]=digest(LIFE/'runner.bin')
    artifacts[str((LIFE/'runner.d').relative_to(ROOT))]=digest(LIFE/'runner.d')
    live={str((ROOT/'ver1'/line.split('  ',1)[1]).relative_to(ROOT)):line.split('  ',1)[0] for line in (target/'SHA256SUMS').read_text().splitlines()}
    verify(live)
    write(LIFE/'artifacts.json',artifacts)
    write(LIFE/'live-artifacts.json',live)
    print('Lifecycle build ready: 3 fresh prepared Wasms and runner.')


def run_lifecycle():
    check(LIFE)
    artifacts=json.loads((LIFE/'artifacts.json').read_text())
    live=json.loads((LIFE/'live-artifacts.json').read_text())
    verify(artifacts); verify(live)
    report_source=ROOT/'ver1/tmp/playground-remediation-lifecycle-report.json'
    assert not report_source.exists(),'report path must be fresh'
    temporary=Path(tempfile.mkdtemp(prefix='pl',dir=ROOT/'ver1/tmp'))
    assert len(os.fsencode(temporary))<=60
    process=None
    result={'started_unix_ns':time.time_ns(),'temporary':str(temporary),'runner_sha256':digest(LIFE/'runner.bin'),'pocket_ic_sha256':digest(SERVER),'installed_wasm_count':3,'status':'failed'}
    try:
        env=ENV|{'TMPDIR':str(temporary),'POCKET_IC_BIN':str(SERVER),'POCKET_IC_MUTE_SERVER':'','ICRUSTMEM_IC_REPORT':str(report_source.relative_to(ROOT/'ver1'))}
        result['command']=[str(LIFE/'runner.bin')]
        result['environment']={key:env[key] for key in ['TMPDIR','POCKET_IC_BIN','ICRUSTMEM_IC_REPORT']}
        with (LIFE/'run.log').open('xb') as log:
            process=subprocess.Popen(result['command'],cwd=ROOT/'ver1',env=env,stdout=log,stderr=subprocess.STDOUT)
            result['pid']=process.pid
            result['exit_code']=process.wait()
        assert result['exit_code']==0,'lifecycle runner failed; see run.log'
        check(LIFE); verify(artifacts); verify(live)
        report=json.loads(report_source.read_text())
        assert report['provenance_checked_before_execution_and_report'] is True
        assert report['source_sha256']==(LIFE/'source-build.sha256').read_text()
        assert report['artifact_sha256']==(LIFE/'artifacts/SHA256SUMS').read_text()
        for name, expected in report['qualification_harness_sha256'].items():
            assert digest(ROOT/'ver1/tests/ic/src'/name)==expected
        shutil.copy2(report_source,LIFE/'ic-report.json')
        result.update(report_sha256=digest(LIFE/'ic-report.json'),source_and_artifact_verification='pass',status='complete')
        report_source.unlink()
    except BaseException as error:
        result['error']=str(error)
    finally:
        if process is not None:
            result['driver_cleanup']=CLEANUP.stop_driver(process)
            port=temporary/f'pocket_ic_{process.pid}.port'
            result['server_cleanup']=[CLEANUP.stop_server(identity,SERVER,port) for identity in CLEANUP.owned_servers(SERVER,port)]
            result['remaining_owned_servers']=len(CLEANUP.owned_servers(SERVER,port))
            cleaned=result['driver_cleanup']['reaped'] and result['remaining_owned_servers']==0 and all(row['stopped'] for row in result['server_cleanup'])
        else:
            cleaned=True
        if cleaned:
            shutil.rmtree(temporary)
            result['temporary_removed']=True
        else:
            result['status']='failed'
        result['finished_unix_ns']=time.time_ns()
        if (LIFE/'run.log').exists():result['log_sha256']=digest(LIFE/'run.log')
        write(LIFE/'execution.json',result)
    print(json.dumps({key:result.get(key) for key in ['status','exit_code','remaining_owned_servers','temporary_removed']}))
    assert result['status']=='complete',result.get('error','lifecycle cleanup failed')


def build_new():
    check(NEW)
    run_logged('build',['bash',str(NEW/'build.sh')],ROOT,NEW)
    check(NEW)
    verify(json.loads((NEW/'artifacts.json').read_text()))
    write(NEW/'native-dependency-manifests.json',{str(path.relative_to(ROOT)):digest(path) for path in sorted((NEW/'native-deps').iterdir())})
    print('New collections build ready: 12 fresh prepared Wasms and runner.')


def run_new():
    check(NEW)
    artifacts=json.loads((NEW/'artifacts.json').read_text()); verify(artifacts)
    os.environ.update(ENV)
    module=load_module('newcollections_campaign',Q/'run.py')
    original_mkdtemp=tempfile.mkdtemp
    def owned_temp(*args,**kwargs):
        kwargs['dir']=ROOT/'ver1/tmp'
        kwargs['prefix']='pn'
        return original_mkdtemp(*args,**kwargs)
    module.tempfile.mkdtemp=owned_temp
    workers=int(os.environ.get('REMEDIATION_RUNTIME_WORKERS','3'))
    assert 1<=workers<=3
    cases=[(kind,placement) for kind in ['radix-map','hash-map','hash-set','bloom-filter','conversion'] for placement in ['retained','stable']]
    started=time.time_ns()
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        results=list(pool.map(module.run,cases))
    check(NEW); verify(artifacts)
    result={'status':'complete' if all(row['status']=='complete' for row in results) else 'failed',
            'started_unix_ns':started,'finished_unix_ns':time.time_ns(),'max_runtime_workers':workers,
            'pocket_ic_sha256':digest(SERVER),'workers':results,'installed_wasm_count':12,
            'source_and_artifact_verification':'pass','qualification_not_performance_comparison':True}
    write(NEW/'execution.json',result)
    print(json.dumps({'status':result['status'],'workers':len(results)}))
    assert result['status']=='complete','newcollections worker failed'

if __name__=='__main__':
    {'prepare':prepare,'build-lifecycle':build_lifecycle,'run-lifecycle':run_lifecycle,'build-new':build_new,'run-new':run_new}[sys.argv[1]]()
