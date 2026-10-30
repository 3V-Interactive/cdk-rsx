import hashlib,json,subprocess,time,os
from pathlib import Path
source=Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/methods')
sdk=source/'cdk-rsx'
evidence=Path('/srv/shared/code/newstack/research/experiments/2026-10-29-tripwire-compact/methods-100')
storage=Path('/dev/shm/twm100-20261029')
revision='5c9a67f287aacdf8159aa5cc5505b3ce846e8074'
base='4847007fcd6bd95c41b98a179f3affe77cf065d4'
label='best-100'
def git(root,*args):return subprocess.check_output(['git',*args],cwd=root,text=True).strip()
def digest(path):
 raw=path.read_bytes();return {'path':str(path),'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}
def snapshot():
 value={}
 for owner,root in [('factory',source),('sdk',sdk)]:
  value[owner+'/HEAD']=git(root,'rev-parse','HEAD');value[owner+'/status']=git(root,'status','--porcelain')
  for name in subprocess.check_output(['git','ls-files','-z'],cwd=root).decode().split('\0'):
   path=root/name
   if name and path.is_file():value[owner+'/'+name]=digest(path)
 return value
def save(name,value):(evidence/name).write_text(json.dumps(value,indent=2)+'\n')
receipts=[]
def run(name,argv,stdout=None):
 started=time.time();log=storage/'logs'/f'{name}.log';print('START '+name,flush=True)
 with log.open('w') as output:
  if stdout:
   with stdout.open('w') as result:call=subprocess.run(argv,cwd=source,stdout=result,stderr=output)
  else:call=subprocess.run(argv,cwd=source,stdout=output,stderr=subprocess.STDOUT)
 receipts.append({'name':name,'argv':list(map(str,argv)),'exitCode':call.returncode,'seconds':time.time()-started,'log':digest(log)});save('best-commands.json',receipts)
 call.check_returncode();print('END '+name+' 0',flush=True)
assert git(source,'rev-parse','HEAD')=='092802e09de34f1f362a6b28bb036bd12427d6e2'
assert git(sdk,'status','--porcelain')==''
subprocess.run(['git','switch','--detach',revision],cwd=sdk,check=True)
try:
 before=snapshot();save('best-100.source-before.json',before)
 output=storage/'artifacts'/label;layout=storage/'layouts'/f'{label}.json'
 run('best-100-canonical',['python3',str(sdk/'ver1/tools/build-app.py'),'--manifest-path',str(source/'bench/protocols/tripwire-methods/Cargo.toml'),'--name','tripwire_methods','--out-dir',str(output),'--features','methods-100','--offline','--locked'])
 run('best-100-layout',['cargo','run','--manifest-path',str(source/'bench/protocols/tripwire-methods/Cargo.toml'),'--release','--bin','layout','--features','methods-100','--offline','--locked'],layout)
 after=snapshot();save('best-100.source-after.json',after);assert before==after
 manifest=output/'tripwire_methods.manifest.json';body=json.loads(manifest.read_text());assert body['sourceUnchangedDuringBuild'] is True
 generator=[row for row in body['sources'] if row['path'].endswith('/tripwire-methods/build.rs')];assert len(generator)==1 and generator[0]==digest(source/'bench/protocols/tripwire-methods/build.rs')
 row={'label':label,'manifest':str(manifest),'layout':str(layout),'sdkCommit':revision,'generator':generator[0],'factoryCommit':before['factory/HEAD'],'sourceUnchanged':True,'preparedWasm':digest(output/'tripwire_methods.wasm'),'rawWasm':digest(output/'tripwire_methods.raw.wasm')}
 save('inputs-best.json',[row])
 old=json.loads((evidence/'inputs.json').read_text());assert not any(item['label']==label for item in old);save('inputs-all.json',[*old,row])
finally:
 subprocess.run(['git','switch','--detach',base],cwd=sdk,check=True)
