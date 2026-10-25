from pathlib import Path
import datetime, hashlib, importlib.util, json, os, subprocess, sys
root=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round1/worktrees/rechain')
out=root/'rrt/tmp/rechain-parity'
out.mkdir(parents=True,exist_ok=True)
spec=importlib.util.spec_from_file_location('guard',root/'rrt/tests/rechain-ic/build.py')
guard=importlib.util.module_from_spec(spec);spec.loader.exec_module(guard)
before=guard.sources()
env=os.environ.copy()
env.update(CARGO_TARGET_DIR='/srv/shared/code/icrustmem/rrt/tmp/perf-round1/targets/rechain',CARGO_BUILD_JOBS='4',POCKET_IC_BIN='/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic',TMPDIR='/srv/shared/code/icrustmem/rrt/tmp/rpq')
Path(env['TMPDIR']).mkdir(parents=True,exist_ok=True)
commands=[]
def run(command,name):
 print('Running '+name,flush=True);commands.append(command)
 with (out/(name+'.log')).open('w') as log:
  subprocess.run(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
 assert guard.sources()==before,'source changed during '+name
run(['cargo','build','--manifest-path','rrt/Cargo.toml','-p','rrt-rechain-ic','--bins'],'native-runners')
run([sys.executable,'rrt/tests/rechain-ic/build.py','--ledger-only','--reader-protocol','--out-dir','rrt/tmp/rechain-parity/canonical','--receipt','rrt/tmp/rechain-parity/source-build-guard.json'],'canonical-build')
for label,runner,wasm in [('ledger','rrt-rechain-ic','ledger/rechain-ledger.wasm'),('reader-protocol','reader-protocol','ledger-protocol/rechain-ledger-protocol.wasm')]:
 env['RSX_RECHAIN_RUNNER']=runner
 run([sys.executable,'rrt/tests/rechain-ic/run.py',str(out/'canonical'/wasm),str(out/(label+'-ic.json'))],label+'-ic')
 serverlog=root/'rrt/rechain-pocketic.tmp.log'
 if serverlog.exists():(out/(label+'-server.log')).write_bytes(serverlog.read_bytes())
receipt=json.loads((out/'source-build-guard.json').read_text())
assert receipt['status']=='built_with_unchanged_sources'
ledger=json.loads((out/'ledger-ic.json').read_text());reader=json.loads((out/'reader-protocol-ic.json').read_text())
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
assert ledger['wasm_sha256']==receipt['artifacts']['ledger']['sha256']
assert reader['wasm_sha256']==receipt['artifacts']['ledger-protocol']['sha256']
assert ledger['runner_source_sha256']==sha(root/'rrt/tests/rechain-ic/src/main.rs')
assert reader['runner_source_sha256']==sha(root/'rrt/tests/rechain-ic/src/bin/reader-protocol.rs')
audit={'scope':'Actual fresh canonical Rechain failure-path parity on base SDK; no throughput comparison or later integrated qualification','createdAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'head':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'source_unchanged_build_and_run':True,'source_file_count':len(before),'source_sha256':hashlib.sha256(json.dumps(before,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'server_sha256':sha(Path(env['POCKET_IC_BIN'])),'artifact_hashes_match_ic':True,'runner_sources_match_embedded_sources':True,'commands':commands,'native_runners':{name:sha(Path(env['CARGO_TARGET_DIR'])/'x86_64-unknown-linux-gnu/debug'/name)for name in ['rrt-rechain-ic','reader-protocol']},'known_creation_identity_intentionally_unresolved':ledger['known_creation_principal_preserved_unresolved'],'reader_cases':reader['cases']}
(out/'audit.json').write_text(json.dumps(audit,indent=2)+'\n')
print(json.dumps(audit,indent=2),flush=True)
