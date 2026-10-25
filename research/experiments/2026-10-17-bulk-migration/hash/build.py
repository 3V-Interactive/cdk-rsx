#!/usr/bin/env python3
"""Matched canonical builds; restore only this lane's SDK files in finally."""
import json
from pathlib import Path
import subprocess
import sys
import fingerprint
HERE=fingerprint.HERE
ROOT=fingerprint.ROOT
BASE='1eadee26811bbee62521ae24abee52154adda695'
RUNTIME=[
 'ver1/crates/cdk-rsx-collections/src/hash_map.rs',
 'ver1/crates/cdk-rsx-collections/src/hash_map/bulk.rs',
 'ver1/crates/cdk-rsx-collections/src/hash_map/upgrade_scan.rs',
 'ver1/crates/cdk-rsx-collections/src/upgrade.rs',
 'ver1/crates/cdk-rsx-collections/src/binding/hash.rs',
 'ver1/crates/cdk-rsx-collections/src/binding/hash_set.rs']
variant=sys.argv[1]
assert variant in ['controls','candidate','candidate-narrow','candidate-profile','candidate-private','candidate-fail','wide-control','wide-grouped','wide-control-private','wide-grouped-private','candidate-ordinary','candidate-fail-ordinary','wide-control-ordinary','wide-grouped-ordinary']
original={p:(ROOT/p).read_bytes() for p in RUNTIME}
initial=fingerprint.sources()
def build(label,features,probe="canister"):
    out=HERE/'evidence/artifacts'/label
    out.mkdir(parents=True,exist_ok=True)
    assert not (out/'hash.SHA256SUMS').exists(),'do not overwrite frozen artifacts'
    before=fingerprint.sources()
    (out/'sources.json').write_text(json.dumps(before,indent=2)+'\n')
    command=['python3',str(ROOT/'ver1/tools/build-app.py'),'--manifest-path',str(HERE/probe/'Cargo.toml'),
      '--offline','--locked','--out-dir',str(out),'--name','hash']
    if features:command+=['--features',features]
    (out/'invocation.json').write_text(json.dumps({'command':command,'sdk_control':BASE if label in ['v1','baseline'] else subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'features':features},indent=2)+'\n')
    with (out/'build.log').open('xb') as log:subprocess.run(command,cwd=ROOT,check=True,stdout=log,stderr=subprocess.STDOUT)
    assert fingerprint.sources()==before,'inputs changed during canonical build'
try:
    if variant=='controls':
        for path in RUNTIME:
            old=subprocess.run(['git','show',f'{BASE}:{path}'],cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            if old.returncode==0:(ROOT/path).write_bytes(old.stdout)
            else:
                assert path.endswith(('bulk.rs','upgrade_scan.rs'))
                (ROOT/path).unlink()
        build('v1','')
        build('baseline','revision-two')
    elif variant.startswith('wide-'):build(variant,'grouped' if variant.startswith('wide-grouped') else '',probe='wide-canister')
    elif variant in ['candidate','candidate-narrow','candidate-profile','candidate-private','candidate-ordinary']:build(variant,'revision-two,grouped')
    else:build(variant,'revision-two,grouped,fail-after-conversion')
finally:
    for path,data in original.items():(ROOT/path).write_bytes(data)
    assert fingerprint.sources()==initial,'failed to restore original qualification bytes'
