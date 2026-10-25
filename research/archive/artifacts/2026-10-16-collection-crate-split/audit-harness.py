#!/usr/bin/env python3
"""Prove timed application bodies/traces unchanged by the collection import move."""
from pathlib import Path
import hashlib,json,re,subprocess,tomllib
out=Path(__file__).resolve().parent
repo=next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
commit='dac7bd2e38f08d824362a590ad24fd38bdd62c9d'
paths=subprocess.check_output(['git','ls-tree','-r','--name-only',commit,'bench'],cwd=repo,text=True).splitlines()
checked={}

def norm_rs(source):
    source=source.replace('cdk_rsx_store::collections','cdk_rsx_collections')
    imports=re.findall(r'^use\s.*?;',source,re.M|re.S)
    body=re.sub(r'^use\s.*?;\n?', '',source,flags=re.M|re.S)
    return (sorted(imports),body)

for path in paths:
    p=repo/path
    if any(part in {'reference','artifacts','results','target','tmp'} for part in Path(path).parts):continue
    if p.suffix not in {'.rs','.toml','.lock','.sh','.py'}:continue
    old=subprocess.check_output(['git','show',f'{commit}:{path}'],cwd=repo)
    new=p.read_bytes()
    if p.suffix=='.rs':assert norm_rs(old.decode())==norm_rs(new.decode()),path
    elif p.name=='Cargo.toml':
        a,b=tomllib.loads(old.decode()),tomllib.loads(new.decode())
        if 'dependencies' in b:b['dependencies'].pop('cdk-rsx-collections',None)
        assert a==b,path
    elif p.name=='Cargo.lock':
        a,b=tomllib.loads(old.decode()),tomllib.loads(new.decode())
        b['package']=[v for v in b['package'] if v['name']!='cdk-rsx-collections']
        for v in b['package']:
            if 'dependencies' in v:v['dependencies']=[d for d in v['dependencies'] if d!='cdk-rsx-collections']
        assert a==b,path
    else:assert old==new,path
    checked[path]={'before':hashlib.sha256(old).hexdigest(),'after':hashlib.sha256(new).hexdigest(),'identical':old==new}
(out/'harness-parity.json').write_text(json.dumps({'baseline_commit':commit,'normalization':'Only cdk_rsx_store::collections to cdk_rsx_collections paths, top-level import ordering, added local dependency/package; all other timed bodies, runners, protocols, scripts and build settings identical.','files':checked},indent=2)+'\n')
print('PASS:',len(checked),'bench inputs; app bodies and runners unchanged')
