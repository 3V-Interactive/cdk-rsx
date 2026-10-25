import hashlib,json,os,shutil,signal,subprocess,sys,time
from pathlib import Path
root=Path(sys.argv[1]).resolve(); archive=Path(sys.argv[2]).resolve(); output=Path(sys.argv[3]).resolve()
assert not output.exists(), 'fresh output path required'
output.mkdir(parents=True)
server=Path('/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic')
prior=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round9/shared-pages-lifecycle/previous-format/async-probe-v1.wasm')
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
assert (archive/'source-before-build.sha256').read_bytes()==(archive/'source-after-build.sha256').read_bytes()
artifacts=[p for p in archive.iterdir() if p.is_file() and p.suffix not in ['.lock']]
target=root/'ver1/target/ic-apps';target.mkdir(parents=True,exist_ok=True)
for p in artifacts:shutil.copy2(p,target/p.name)
public=[p for p in artifacts if p.name.startswith(('async-probe-v','memory-demo-v')) or p.name=='toolchain.txt']
manifest=''.join(f'{sha(p)}  target/ic-apps/{p.name}\n' for p in sorted(public))
(target/'SHA256SUMS').write_text(manifest)
(archive/'SHA256SUMS').write_text(manifest)
sourcefiles=[root/'ver1'/line.split('  ',1)[1] for line in (archive/'source-before-build.sha256').read_text().splitlines()]
hostfiles=[root/'ver1/tests/apps/src'/f for f in ['main.rs','async_probe.rs','codec_probe.rs','wire_client.rs']]+[root/'ver1/tests/ic/src/bin/runtime_heap.rs',root/'ver1/tests/ic/src/physical_high.rs']
hostfiles += [root/'ver1/tests'/suite/name for suite in ['apps','ic'] for name in ['Cargo.toml','Cargo.lock']]
inputs=sourcefiles+hostfiles+artifacts+[archive/'SHA256SUMS',server,prior,Path(__file__).resolve(),Path(__file__).with_name('build.sh')]
before={str(p):sha(p) for p in inputs};(output/'inputs-before.json').write_text(json.dumps(before,indent=2)+'\n')
short=Path('/srv/shared/code/icrustmem/rrt/tmp/p9-shared-run');short.mkdir(exist_ok=True)
env=os.environ|{'POCKET_IC_BIN':str(server),'TMPDIR':str(short)}
commands=[('codec',[str(archive/'codec-runner'),'--source-root',str(root),'--codec-only']),('runtime',[str(archive/'runtime-heap-runner'),str(root),str(archive),str(prior),str(output/'runtime-result.json')])]
executions=[];cleanup=[]
def owned_servers(pid):
 needle=str(short/f'pocket_ic_{pid}.port').encode()
 out=[]
 for path in Path('/proc').glob('[0-9]*/cmdline'):
  try:
   cmd=path.read_bytes()
   if needle in cmd and str(server).encode() in cmd:out.append(int(path.parent.name))
  except OSError:pass
 return out
for name,command in commands:
 start=time.time();observed=set()
 with (output/f'{name}.log').open('w') as log:
  proc=subprocess.Popen(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
  while proc.poll() is None:
   observed.update(owned_servers(proc.pid));time.sleep(.25)
  observed.update(owned_servers(proc.pid))
  record={'name':name,'command':command,'pid':proc.pid,'returncode':proc.returncode,'seconds':time.time()-start,'server_pids':sorted(observed)}
  executions.append(record)
 for pid in observed:
  try:os.kill(pid,signal.SIGTERM)
  except ProcessLookupError:pass
 deadline=time.time()+10
 while time.time()<deadline and owned_servers(proc.pid):time.sleep(.1)
 for pid in owned_servers(proc.pid):
  try:os.kill(pid,signal.SIGKILL)
  except ProcessLookupError:pass
 remaining=owned_servers(proc.pid)
 cleanup.append({'runner_pid':proc.pid,'owned_server_pids':sorted(observed),'remaining_pids':remaining,'all_terminated':not remaining})
 (output/'cleanup.json').write_text(json.dumps(cleanup,indent=2)+'\n')
 (output/'execution.json').write_text(json.dumps(executions,indent=2)+'\n')
 if proc.returncode:break
 if name=='codec':shutil.copy2(root/'ver1/tests/apps/codec-report.json',output/'codec-result.json')
after={str(p):sha(p) for p in inputs};(output/'inputs-after.json').write_text(json.dumps(after,indent=2)+'\n')
assert before==after,'frozen inputs changed'
assert all(x['all_terminated'] for x in cleanup),'server cleanup failed'
assert len(executions)==2 and all(x['returncode']==0 for x in executions),executions
print(json.dumps({'passed':True,'inputs':len(inputs),'executions':executions,'all_servers_terminated':True},indent=2))
