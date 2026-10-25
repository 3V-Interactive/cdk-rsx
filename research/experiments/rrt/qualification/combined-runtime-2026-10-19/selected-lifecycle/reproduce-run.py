from pathlib import Path
import datetime,hashlib,json,os,shutil,subprocess,tempfile,time
base=Path('/srv/shared/code/icrustmem');root=base/'rrt/tmp/perf-round8/worktrees/rrt-candid-direct-wire';out=base/'rrt/tmp/perf-round8/rrt-direct-wire-final-lifecycle'
expected='91db23333443401defd6c1fcf86d3695e06f7312';sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,d):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(d,indent=2)+'\n')
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()==expected
assert not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
assert not subprocess.check_output(['git','diff','--name-only','5c5ca0b7','HEAD','--','ver1/crates','ver1/Cargo.toml','ver1/Cargo.lock'],cwd=root,text=True).strip()
out.mkdir(exist_ok=False)
paths=subprocess.check_output(['git','ls-files','ver1/crates','ver1/tools','ver1/.cargo','ver1/Cargo.toml','ver1/Cargo.lock','ver1/rust-toolchain.toml','rrt/crates','rrt/examples/takt-probe','rrt/tests/takt-ic','rrt/Cargo.toml','rrt/Cargo.lock','rrt/.cargo'],cwd=root,text=True).splitlines();inputs={p:sha(root/p) for p in paths if (root/p).is_file()}
write(out/'source-before.json',inputs)
changed=lambda:[p for p,h in inputs.items() if sha(root/p)!=h]
receipt={'source':expected,'source_files':len(inputs),'source_root':str(root),'commands':[],'target':os.environ['CARGO_TARGET_DIR'],'status':'running','host_source':'4545c53cd226bbceb42a3e96fdfef8fe7c91bb80','scope':'Exact selected direct-Wire RRT source; four freshly canonical variants and existing corrected Takt host; no SDK/codec rerun because SDK bytes equal qualified5c.'}
write(out/'receipt.json',receipt);started=time.monotonic()
def run(command,label,env=None):
 at=time.monotonic();row={'label':label,'command':list(map(str,command)),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat()};receipt['commands'].append(row);write(out/'receipt.json',receipt)
 with (out/(label+'.log')).open('wb') as log:p=subprocess.run(row['command'],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
 row.update(returncode=p.returncode,seconds=time.monotonic()-at);write(out/'receipt.json',receipt);print(json.dumps(row),flush=True);assert p.returncode==0,row;assert not changed()
try:
 for manifest in ['ver1/Cargo.toml','rrt/Cargo.toml']:
  for platform in [os.environ['ICRUSTMEM_HOST_TARGET'],'wasm64-unknown-unknown']:
   run(['cargo','metadata','--manifest-path',str(root/manifest),'--locked','--offline','--all-features','--format-version','1','--filter-platform',platform],manifest.split('/')[0]+'-'+platform+'-metadata')
 artifacts=[]
 for label,feature in [('v1',None),('v2','revision-two'),('bad','incompatible'),('changed','changed-definition')]:
  command=['python3',str(root/'ver1/tools/build-app.py'),'--manifest-path',str(root/'rrt/examples/takt-probe/Cargo.toml'),'--out-dir',str(out/label),'--name','rrt-takt-probe','--locked','--offline']
  if feature:command+=['--features',feature]
  run(command,'build-'+label);stem=out/label/'rrt-takt-probe'
  for line in stem.with_suffix('.SHA256SUMS').read_text().strip().splitlines():
   digest,path=line.split('  ');assert sha(stem.parent/path)==digest
  artifacts.append({'fixture':label,'path':str(stem.with_suffix('.wasm')),'sha256':sha(stem.with_suffix('.wasm')),'did_sha256':sha(stem.with_suffix('.did')),'bytes':stem.with_suffix('.wasm').stat().st_size})
 assert len({a['sha256'] for a in artifacts})==4
 write(out/'build-receipt.json',{'source_unchanged_during_build':True,'source_sha256':sha(out/'source-before.json'),'source_file_count':len(inputs),'source':expected,'artifacts':artifacts,'canonical_marker_files_verified':24})
 runner=base/'rrt/tmp/perf-round8/combined-candid-wire-admission/lifecycle-host-depth3/rrt-takt-ic';assert sha(runner)=='ad36c51d5b2cb432e85fe214a25b7582cd211e70bf7a7c3c1a7eb969f01d974a';shutil.copy2(runner,out/'rrt-takt-ic')
 server=base/'ver1/tmp/pocketic16/pocket-ic'
 with tempfile.TemporaryDirectory(prefix='takt-',dir=out) as temp:
  port=Path(temp)/'port'
  with (out/'server.log').open('wb') as log:
   proc=subprocess.Popen([str(server),'--port-file',str(port),'--ttl','600'],stdout=log,stderr=subprocess.STDOUT)
   try:
    for _ in range(200):
     if port.exists() and port.read_text().strip():break
     if proc.poll() is not None:raise RuntimeError('PocketIC exited before port')
     time.sleep(.1)
    assert port.exists() and port.read_text().strip()
    env={**os.environ,'POCKET_IC_BIN':str(server),'POCKET_IC_URL':'http://127.0.0.1:'+port.read_text().strip()}
    run([str(out/'rrt-takt-ic')]+[a['path'] for a in artifacts]+[str(out/'build-receipt.json'),str(out/'results.json')],'run',env)
   finally:
    proc.terminate()
    try:proc.wait(timeout=15)
    except subprocess.TimeoutExpired:proc.kill();proc.wait()
 write(out/'source-after.json',{p:sha(root/p) for p in inputs});assert not changed()
 receipt.update(status='pass',source_unchanged=True,artifacts=artifacts,runner_sha256=sha(out/'rrt-takt-ic'),results_sha256=sha(out/'results.json'),seconds=time.monotonic()-started,server_reaped=True)
except BaseException as e:
 receipt.update(status='failed',error=repr(e),seconds=time.monotonic()-started);raise
finally:
 receipt['changed_inputs']=changed();write(out/'receipt.json',receipt);print(json.dumps(receipt,indent=2),flush=True)
