from pathlib import Path
import concurrent.futures,datetime,hashlib,json,os,subprocess,tempfile,time
root=Path.cwd();base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round3'
server=base/'ver1/tmp/pocketic16/pocket-ic';hosts=folder/'saved-completion-host-runners'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
rec=lambda p:{'path':str(Path(p).resolve()),'bytes':Path(p).stat().st_size,'sha256':sha(p)}
write=lambda p,v:Path(p).write_text(json.dumps(v,indent=2)+'\n')
hostreceipt=json.loads((hosts/'receipt.json').read_text())
assert hostreceipt['returncode']==0
for name in ['rrt-reactor-ic','rrt-takt-ic']:assert sha(hosts/name)==hostreceipt[name]['sha256']
def run(family,labels):
 built=folder/f'saved-completion-{family}-lifecycle';out=built/'ic';out.mkdir(exist_ok=False)
 guard=json.loads((built/'build-receipt.json').read_text());inputs=guard['source_hashes']
 assert all(sha(root/p)==h for p,h in inputs.items())
 artifacts=[]
 for label in labels:
  stem=built/label/f'rrt-{family}-probe'
  for line in stem.with_suffix('.SHA256SUMS').read_text().strip().splitlines():
   digest,name=line.split('  ');assert sha(stem.parent/name)==digest
  artifacts.append({'fixture':label,**rec(stem.with_suffix('.wasm'))})
 receipt={'source_unchanged_during_build':True,'source_files':len(inputs),'canonical_marker_files_verified':6*len(labels),'artifacts':artifacts,'parallel_build_receipt':rec(built/'build-receipt.json'),'production':'1ee070bf','fixture':'9c3661ce','scope':'Fresh native DID and raw-Wasm canonical builds, all original source inputs unchanged.'}
 write(built/'runner-build-receipt.json',receipt)
 command=[str(hosts/f'rrt-{family}-ic')]+[a['path'] for a in artifacts]
 if family=='takt':command.append(str(built/'runner-build-receipt.json'))
 command.append(str(out/'results.json'))
 launch={'command':command,'cwd':str(root),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'runner':rec(command[0]),'server':rec(server),'artifacts':artifacts,'source_guarded':len(inputs),'runtime':'1ee070bf','fixture':'9c3661ce'}
 write(out/'launch.json',launch);t=time.monotonic();status=None
 with tempfile.TemporaryDirectory(prefix=f'{family}-saved-',dir=out) as temp:
  port=Path(temp)/'port'
  with (out/'server.log').open('wb') as log:
   process=subprocess.Popen([str(server),'--port-file',str(port),'--ttl','600'],stdout=log,stderr=subprocess.STDOUT)
   try:
    for _ in range(200):
     if port.exists() and port.read_text().strip():break
     if process.poll() is not None:raise RuntimeError('PocketIC exited before port')
     time.sleep(.1)
    assert port.exists() and port.read_text().strip()
    env={**os.environ,'POCKET_IC_BIN':str(server),'POCKET_IC_URL':'http://127.0.0.1:'+port.read_text().strip()}
    with (out/'run.log').open('wb') as runlog:status=subprocess.run(command,cwd=root,env=env,stdout=runlog,stderr=subprocess.STDOUT).returncode
   finally:
    process.terminate()
    try:process.wait(timeout=15)
    except subprocess.TimeoutExpired:process.kill();process.wait()
 changed=[p for p,h in inputs.items() if sha(root/p)!=h]
 result={**launch,'returncode':status,'wall_seconds':time.monotonic()-t,'changed_inputs':changed,'server_reaped':True}
 if (out/'results.json').exists():result['results']=rec(out/'results.json')
 write(out/'process-receipt.json',result);print(json.dumps({'finished':family,**result}),flush=True)
 assert status==0 and not changed,result
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
 futures=[pool.submit(run,'reactor',['v1','v2']),pool.submit(run,'takt',['v1','v2','bad','changed'])]
 for future in concurrent.futures.as_completed(futures):future.result()
