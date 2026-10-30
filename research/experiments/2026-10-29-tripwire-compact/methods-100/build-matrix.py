import hashlib,json,os,subprocess,time,gzip
from pathlib import Path
source=Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/methods')
evidence=Path('/srv/shared/code/newstack/research/experiments/2026-10-29-tripwire-compact/methods-100')
storage=Path('/dev/shm/twm100-20261029')
sdk=source/'cdk-rsx'
base='4847007fcd6bd95c41b98a179f3affe77cf065d4'
rows=[('compact-0',base,0),('compact-1',base,1),('compact-10',base,10),('compact-100',base,100),
 ('old-100','09e68c714fa7966704d2d776df4d7e89a9091efc',100),
 ('sizing-100','f8c256396ade397d1ae4df78d290c2a23ac936d0',100),
 ('cold-error-100','3e7d327775f7e62a329dfebc883a56aab2905b8c',100),
 ('control-init-100','489b69a9f55d4309a3bf7fe641d2a0dfce21769d',100)]

def digest(path):
 raw=path.read_bytes();return {'path':str(path),'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}
def save(name,value): (evidence/name).write_text(json.dumps(value,indent=2)+'\n')
def git(root,*args):return subprocess.check_output(['git',*args],cwd=root,text=True).strip()
def snapshot():
 value={}
 for label,root in [('factory',source),('sdk',sdk)]:
  value[label+'/HEAD']=git(root,'rev-parse','HEAD');value[label+'/status']=git(root,'status','--porcelain')
  for name in subprocess.check_output(['git','ls-files','-z'],cwd=root).decode().split('\0'):
   path=root/name
   if name and path.is_file():value[label+'/'+name]=digest(path)
 return value

def command(name,argv,output=None):
 started=time.time();log=storage/'logs'/f'{name}.log'
 print('START '+name,flush=True)
 with log.open('w') as diagnostics:
  if output:
   with output.open('w') as destination:result=subprocess.run(argv,cwd=source,stdout=destination,stderr=diagnostics)
  else:result=subprocess.run(argv,cwd=source,stdout=diagnostics,stderr=subprocess.STDOUT)
 receipt={'name':name,'argv':list(map(str,argv)),'exitCode':result.returncode,'seconds':time.time()-started,'log':digest(log)}
 receipts.append(receipt);save('commands.json',receipts)
 print('END '+name+' '+str(result.returncode),flush=True);result.check_returncode()
 return receipt

assert git(source,'rev-parse','HEAD')=='092802e09de34f1f362a6b28bb036bd12427d6e2'
assert git(sdk,'status','--porcelain')==''
receipts=[];inputs=[]
try:
 for label,revision,count in rows:
  if git(sdk,'rev-parse','HEAD')!=revision:subprocess.run(['git','switch','--detach',revision],cwd=sdk,check=True)
  before=snapshot();save(label+'.source-before.json',before)
  output=storage/'artifacts'/label
  features=[] if count==0 else ['--features',f'methods-{count}']
  canonical=['python3',str(sdk/'ver1/tools/build-app.py'),'--manifest-path',str(source/'bench/protocols/tripwire-methods/Cargo.toml'),'--name','tripwire_methods','--out-dir',str(output),'--locked','--offline',*features]
  command(label+'-canonical',canonical)
  layout=storage/'layouts'/f'{label}.json'
  command(label+'-layout',['cargo','run','--manifest-path',str(source/'bench/protocols/tripwire-methods/Cargo.toml'),'--release','--bin','layout','--locked','--offline',*features],layout)
  native=json.loads(layout.read_text());assert native['method_count']==count
  after=snapshot();save(label+'.source-after.json',after);assert before==after,'source changed during canonical build/layout export'
  manifest=output/'tripwire_methods.manifest.json'
  body=json.loads(manifest.read_text());assert body['sourceUnchangedDuringBuild'] is True
  generator=[row for row in body['sources'] if row['path'].endswith('/tripwire-methods/build.rs')];assert len(generator)==1
  assert generator[0]==digest(source/'bench/protocols/tripwire-methods/build.rs')
  row={'label':label,'manifest':str(manifest),'layout':str(layout),'sdkCommit':revision,'generator':generator[0],
       'factoryCommit':before['factory/HEAD'],'sourceUnchanged':True,'preparedWasm':digest(output/'tripwire_methods.wasm'),'rawWasm':digest(output/'tripwire_methods.raw.wasm')}
  inputs.append(row);save('inputs.json',inputs)
  if count==100:
   for variant,name in [('raw','tripwire_methods.raw.wasm'),('prepared','tripwire_methods.wasm')]:
    wat=subprocess.check_output(['/home/devbox/.nix-profile/bin/wasm2wat','--enable-all',str(output/name)])
    target=storage/'wat'/f'{label}-{variant}.wat.gz';target.write_bytes(gzip.compress(wat,mtime=0))
   print('WAT_READY '+str(storage/'wat'/f'{label}-raw.wat.gz'),flush=True)
  if label=='compact-100':
   macro=Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/macro-sdk')
   assert git(macro,'rev-parse','HEAD')=='489b69a9f55d4309a3bf7fe641d2a0dfce21769d'
   assert git(macro,'status','--porcelain')==''
   macro_before={name:digest(macro/name) for name in subprocess.check_output(['git','ls-files','-z'],cwd=macro).decode().split('\0') if name and (macro/name).is_file()}
   save('macro-native-source-before.json',macro_before)
   for name,flags in [('native-candidates-tests',['-p','cdk-rsx-tripwire','-p','cdk-rsx-tripwire-derive','-p','cdk-rsx-macros','-p','cdk-rsx-executor']),('native-facade-tests',['-p','cdk-rsx','--test','tripwire']),('native-facade-doctests',['-p','cdk-rsx','--doc'])]:
    command(name,['cargo','test','--manifest-path',str(macro/'ver1/Cargo.toml'),*flags,'--offline','--locked'])
    destination=evidence.parent/'macro-codegen'/f'{name}.log'
    if not destination.exists():destination.symlink_to(storage/'logs'/f'{name}.log')
   macro_after={name:digest(macro/name) for name in macro_before};assert macro_before==macro_after
   save('macro-native-source-preservation.json',{'unchanged':True,'sdkCommit':git(macro,'rev-parse','HEAD')})
finally:
 if git(sdk,'rev-parse','HEAD')!=base:subprocess.run(['git','switch','--detach',base],cwd=sdk,check=True)
 save('build-summary.json',{'completed':len(inputs),'intended':len(rows),'sourceFactory':git(source,'rev-parse','HEAD'),'restoredSdk':git(sdk,'rev-parse','HEAD'),'rows':inputs})
