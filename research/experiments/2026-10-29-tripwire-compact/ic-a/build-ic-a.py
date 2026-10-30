import hashlib, json, os, subprocess, time
from pathlib import Path

source=Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/integration')
evidence=Path('/srv/shared/code/newstack/research/experiments/2026-10-29-tripwire-compact/ic-a')
callback_source=Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/fixtures')
artifacts=source/'rrt/tmp/tripwire-compact-ic-a'
server=Path('/srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic')

def digest(path):
    raw=path.read_bytes()
    return {'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}

def snapshot():
    result={}
    for owner,root in [('factory',source),('sdk',source/'cdk-rsx'),('callback-factory',callback_source),('callback-sdk',callback_source/'cdk-rsx')]:
        names=subprocess.check_output(['git','ls-files','-z'],cwd=root).decode().split('\0')
        for name in names:
            path=root/name
            if name and path.is_file(): result[f'{owner}/{name}']=digest(path)
        result[f'{owner}/HEAD']=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
        result[f'{owner}/STATUS']=subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True)
    for label,root in [('generated',source),('callback-generated',callback_source)]:
        for path in sorted((root/'tests/pocketic/.generated').glob('*')):
            if path.is_file(): result[label+'/'+path.name]=digest(path)
    return result

def save(name,value):
    (evidence/name).write_text(json.dumps(value,indent=2)+'\n')

before=snapshot();save('build-source-before.json',before)
assert before['factory/HEAD']=='98534b453104890c534132b38c8785d20baa0eb0'
assert before['sdk/HEAD']=='4847007fcd6bd95c41b98a179f3affe77cf065d4'
assert before['callback-factory/HEAD']=='3e049b85c4621ef7291e3e2d2482367ecdcd4e92'
assert before['callback-sdk/HEAD']==before['sdk/HEAD']
rows=[]
def run(name,command,stdout=None):
    started=time.time()
    print('START '+name,flush=True)
    with (evidence/(name+'.log')).open('w') as log:
        result=subprocess.run(command,cwd=source,stdout=log,stderr=subprocess.STDOUT)
    row={'name':name,'command':list(map(str,command)),'exit_code':result.returncode,'seconds':time.time()-started}
    rows.append(row);save('build-commands.json',rows)
    print('END '+name+' '+str(result.returncode),flush=True)
    result.check_returncode()

try:
    run('callback-build',['python3',str(callback_source/'rrt/tools/build.py'),'--app','callback-probe','--features','tripwire','--output',str(callback_source/'rrt/tmp/tripwire-compact-ic-a/callback'),'--target-dir',os.environ['CARGO_TARGET_DIR'],'--pocket-ic',str(server)])
    for family in ['path','storage','20']:
        manifest=source/f'bench/protocols/tripwire-{family}/Cargo.toml'
        run(f'{family}-build',['python3',str(source/'cdk-rsx/ver1/tools/build-app.py'),'--manifest-path',str(manifest),'--name',f'tripwire_{family}','--features','tripwire','--out-dir',str(artifacts/family),'--offline','--locked'])
        started=time.time()
        command=['cargo','run','--manifest-path',str(manifest),'--release','--features','tripwire','--bin','layout','--locked','--offline']
        print('START '+family+'-layout',flush=True)
        with (evidence/(family+'-layout.json')).open('w') as output, (evidence/(family+'-layout.log')).open('w') as log:
            result=subprocess.run(command,cwd=source,stdout=output,stderr=log)
        rows.append({'name':family+'-layout','command':command,'exit_code':result.returncode,'seconds':time.time()-started});save('build-commands.json',rows)
        result.check_returncode();json.loads((evidence/(family+'-layout.json')).read_text())
        print('END '+family+'-layout 0',flush=True)
finally:
    after=snapshot();save('build-source-after.json',after)
    save('build-source-preservation.json',{'unchanged':before==after,'changed':[key for key in before.keys()|after.keys() if before.get(key)!=after.get(key)]})
    assert before==after,'frozen source or shared generated runtime changed'
