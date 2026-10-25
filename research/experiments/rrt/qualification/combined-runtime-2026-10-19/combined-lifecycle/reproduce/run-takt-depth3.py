from pathlib import Path
import datetime,hashlib,json,os,shutil,subprocess,tempfile,time
base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round8/combined-candid-wire-admission'
root=base/'rrt/tmp/perf-round8/worktrees/takt-wire-lifecycle-depth';out=folder/'lifecycle-host-depth3';built=folder/'lifecycle'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,d):p.write_text(json.dumps(d,indent=2)+'\n')
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip();assert head.startswith('4545c53c')
assert subprocess.check_output(['git','diff','--name-only','5c5ca0b7','HEAD'],cwd=root,text=True).splitlines()==['rrt/tests/takt-ic/src/main.rs']
old=json.loads((folder/'source-freeze.json').read_text());inputs={p:sha(root/p) for p in old['source_hashes'] if (root/p).is_file()}
assert all(h==old['source_hashes'][p] or p=='rrt/tests/takt-ic/src/main.rs' for p,h in inputs.items())
write(out/'source-before.json',inputs)
receipt={'host_source':head,'canister_source':'5c5ca0b725e6d7a733cecfcb914f40a1fdd11a3f','test_only_change':'Expected u64 Wire encoding depth2→3; encoder/root production bounds unchanged.','target':os.environ['CARGO_TARGET_DIR'],'source_files':len(inputs),'first_failure':str(built/'run-takt.log'),'commands':[],'status':'running'}
write(out/'receipt.json',receipt);started=time.monotonic()
def run(cmd,name,env=None):
 at=time.monotonic();job={'label':name,'command':list(map(str,cmd)),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat()};receipt['commands'].append(job);write(out/'receipt.json',receipt)
 with (out/(name+'.log')).open('wb') as log:p=subprocess.run(job['command'],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
 job.update(returncode=p.returncode,seconds=time.monotonic()-at);write(out/'receipt.json',receipt);assert p.returncode==0,job
try:
 for manifest in ['ver1/Cargo.toml','rrt/Cargo.toml']:
  for platform in [os.environ['ICRUSTMEM_HOST_TARGET'],'wasm64-unknown-unknown']:
   run(['cargo','metadata','--manifest-path',str(root/manifest),'--locked','--offline','--format-version','1','--filter-platform',platform],manifest.split('/')[0]+'-'+platform+'-metadata')
 run(['cargo','build','--manifest-path',str(root/'rrt/Cargo.toml'),'--release','--locked','--offline','-p','rrt-takt-ic'],'build-host')
 exe=Path(os.environ['CARGO_TARGET_DIR'])/os.environ['ICRUSTMEM_HOST_TARGET']/'release/rrt-takt-ic';shutil.copy2(exe,out/'rrt-takt-ic')
 guard=json.loads((built/'takt/build-receipt.json').read_text());artifacts=guard['artifacts']
 assert all(sha(a['path'])==a['sha256'] for a in artifacts)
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
    cmd=[str(out/'rrt-takt-ic')]+[a['path'] for a in artifacts]+[str(built/'takt/build-receipt.json'),str(out/'results.json')]
    run(cmd,'run',env)
   finally:
    proc.terminate()
    try:proc.wait(timeout=15)
    except subprocess.TimeoutExpired:proc.kill();proc.wait()
 after={p:sha(root/p) for p in inputs};write(out/'source-after.json',after);assert after==inputs
 receipt.update(status='pass',source_unchanged=True,seconds=time.monotonic()-started,runner_sha256=sha(out/'rrt-takt-ic'),host_fixture_sha256=sha(root/'rrt/tests/takt-ic/src/main.rs'),artifacts=artifacts,results_sha256=sha(out/'results.json'),server_reaped=True)
except BaseException as e:
 receipt.update(status='failed',error=repr(e),seconds=time.monotonic()-started);raise
finally:
 write(out/'receipt.json',receipt);print(json.dumps(receipt,indent=2),flush=True)
