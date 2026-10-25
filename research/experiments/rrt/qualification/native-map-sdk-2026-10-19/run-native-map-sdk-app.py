import datetime,gzip,hashlib,json,os,pathlib,shutil,subprocess,time
root=pathlib.Path.cwd();main=pathlib.Path('/srv/shared/code/icrustmem');out=main/'rrt/tmp/perf-round2/native-map-sdk-app';out.mkdir(exist_ok=True);(out/'inputs').mkdir()
native=main/'rrt/tmp/perf-round1/sdk-inline-native-target';wasm=main/'rrt/tmp/perf-round1/sdk-app-target';baseline=main/'rrt/research/performance/sdk-combined-content-app-screen'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();loadgz=lambda p:json.loads(gzip.decompress(p.read_bytes()))
env=dict(os.environ,CARGO_TARGET_DIR=str(wasm),CARGO_BUILD_JOBS='16',CARGO_INCREMENTAL='0',CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',CARGO_BUILD_FINGERPRINT='content',APP_SCENARIOS_ARCHIVE=str(out),BENCH_SIZES='100,100000',BENCH_TRIALS='3',BENCH_JOBS='4',POCKET_IC_BIN=str(main/'ver1/tmp/pocketic16/pocket-ic'),TMPDIR=str(main/'rrt/tmp/nmsdk'))
pathlib.Path(env['TMPDIR']).mkdir(parents=True,exist_ok=True)
def snap():
 d=json.loads(subprocess.check_output(['python3','bench/app-scenarios/fingerprint.py'],cwd=root))
 for p in [root/'ver1/research/experiments/build-parallel/build-parallel.py',root/'rrt/tmp/run-native-map-sdk-app.py']:d[str(p.relative_to(root))]=sha(p)
 return d
before=snap();(out/'source-before.json').write_text(json.dumps(before,sort_keys=True,indent=2)+'\n');(out/'source-commit.txt').write_text(subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()+'\n')
assert not subprocess.check_output(['git','status','--porcelain'],text=True)
old=loadgz(baseline/'source-before.json.gz');assert all(before[p]==d for p,d in old.items() if p.startswith('bench/'))
for p in subprocess.check_output(['git','ls-tree','-r','--name-only','e757e488','ver1/crates'],text=True).splitlines():assert (root/p).read_bytes()==subprocess.check_output(['git','show','e757e488:'+p]),p
launch={'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'runtime_source':'e757e4888d525c2a10c6cbcee656bab5cf6ca0c4','source_commit':(out/'source-commit.txt').read_text().strip(),'source_files':len(before),'environment':{k:env[k] for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_INCREMENTAL','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT','APP_SCENARIOS_ARCHIVE','BENCH_SIZES','BENCH_TRIALS','BENCH_JOBS','POCKET_IC_BIN','TMPDIR']},'native_target':str(native),'commands':[]}
(out/'launch.json').write_text(json.dumps(launch,indent=2)+'\n')
def run(command,log,extra=None):
 start=time.monotonic()
 with (out/log).open('w') as f:r=subprocess.run(command,cwd=root,env=extra or env,stdout=f,stderr=subprocess.STDOUT)
 row={'command':command,'log':log,'wall_seconds':time.monotonic()-start,'exit':r.returncode};launch['commands'].append(row);(out/'launch.json').write_text(json.dumps(launch,indent=2)+'\n');print(json.dumps(row),flush=True)
 assert r.returncode==0,row
 assert snap()==before,'source changed'
 return row
runner=main/'rrt/tmp/perf-round1/sdk-app-target/x86_64-unknown-linux-gnu/release/app-scenarios-runner';expected=gzip.decompress((baseline/'runner.sha256.gz').read_bytes()).decode().split()[0]
assert sha(runner)==expected;shutil.copyfile(runner,out/'runner');(out/'runner').chmod(0o755);(out/'runner.sha256').write_text(sha(out/'runner')+'  '+str(out/'runner')+'\n');(out/'pocketic.sha256').write_text(sha(pathlib.Path(env['POCKET_IC_BIN']))+'  '+env['POCKET_IC_BIN']+'\n')
native_env=dict(env,CARGO_TARGET_DIR=str(native),CARGO_BUILD_TARGET=env['ICRUSTMEM_HOST_TARGET'],CARGO_ENCODED_RUSTFLAGS='',RUSTFLAGS='')
run(['cargo','build','--locked','--release','--manifest-path','bench/app-scenarios/Cargo.toml','-p','app-scenarios-instrument','--target',env['ICRUSTMEM_HOST_TARGET'],'--message-format=json-render-diagnostics'],'observer-cargo.jsonl',native_env)
observer=native/env['ICRUSTMEM_HOST_TARGET']/'release/app-scenarios-instrument';shutil.copyfile(observer,out/'observer');(out/'observer').chmod(0o755)
with (out/'toolchain.txt').open('w') as f:subprocess.run(['rustc','-Vv'],cwd=root,env=env,stdout=f,check=True)
for backend in ['retained','stable','heap']:
 label='rsx-'+backend;stage=out/'canonical'/label;evidence=out/'stages'/label;manifest=out/(label+'-inputs.json');manifest.write_text(json.dumps({'format':1,'package':'app-scenarios-rsx-canister','library':'app_scenarios_rsx_canister','feature_options':['--features',backend,'--no-default-features'],'inputs':before},indent=2)+'\n')
 run(['python3','ver1/research/experiments/build-parallel/build-parallel.py','--manifest-path','bench/app-scenarios/Cargo.toml','--package','app-scenarios-rsx-canister','--features',backend,'--no-default-features','--out-dir',str(stage),'--name',label,'--locked','--offline','--native-target',str(native),'--frozen-inputs',str(manifest),'--source-root',str(root),'--evidence',str(evidence)],label+'-build.log')
 for suffix,dest in [('wasm','original.wasm'),('did','did'),('memory.json','original.memory.json')]:shutil.copyfile(stage/(label+'.'+suffix),out/'inputs'/(label+'.'+dest))
 assert (out/'inputs'/(label+'.did')).read_bytes()==gzip.decompress((baseline/'inputs'/(label+'.did.gz')).read_bytes()),'DID changed'
 run([str(out/'observer'),str(out/'inputs'/(label+'.original.wasm')),str(out/'inputs'/(label+'.wasm'))],label+'-observe.log')
 receipt=json.loads((stage/(label+'.build.json')).read_text());assert receipt['candid_source']=="root::candid() from the application's native rlib"
 for line in (stage/(label+'.SHA256SUMS')).read_text().splitlines():
  digest,name=line.split('  ');assert sha(stage/name)==digest
old_artifacts=loadgz(baseline/'artifacts.json.gz')
for suffix in ['original.wasm','wasm','instructions.json']:
 name='upstream-stable.'+suffix;p=main/'rrt/tmp/perf-round1/sdk-app-baseline/inputs'/name;assert sha(p)==old_artifacts['inputs/'+name]['sha256'];shutil.copyfile(p,out/'inputs'/name)
controls=[];artifacts={}
for label in ['rsx-retained','rsx-stable','rsx-heap','upstream-stable']:
 observed=out/'inputs'/(label+'.wasm');original=out/'inputs'/(label+'.original.wasm');receipt=observed.with_suffix('.instructions.json');proof=json.loads(receipt.read_text());memory64=label!='upstream-stable';assert proof['memory64']==memory64 and proof['input_sha256']==sha(original) and proof['output_sha256']==sha(observed)
 controls.append(dict(name=label,wasm=str(observed),original=str(original),target='wasm64-unknown-unknown' if memory64 else 'wasm32-unknown-unknown',memory64=memory64,persistent=label!='rsx-heap',receipt=str(receipt)))
 for p in [original,observed,receipt]:artifacts[str(p.relative_to(out))]={'bytes':p.stat().st_size,'sha256':sha(p)}
(out/'controls.json').write_text(json.dumps(controls,indent=2)+'\n');(out/'artifacts.json').write_text(json.dumps(artifacts,indent=2)+'\n');(out/'source-after-build.json').write_text(json.dumps(snap(),sort_keys=True,indent=2)+'\n')
run([str(out/'runner')],'run.log');(out/'source-after-run.json').write_text(json.dumps(snap(),sort_keys=True,indent=2)+'\n')
run(['python3','bench/app-scenarios/report-instructions.py',str(out),str(out/'report.md')],'report.log');print('COMPLETE: '+str(out),flush=True)
