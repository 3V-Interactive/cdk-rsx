#!/usr/bin/env python3
"""Actual packed deletion transitions under a bounded successful byte image."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, os, subprocess, sys, tomllib, uuid
import kani, native_witness, run_receipt
from provider_resource import complete_item

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/tree-deletion'
PRODUCT=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/map.rs'
PIN=Path(__file__).with_suffix('.toml')
METHODS=('children_at','encoded_size','key_offset','value_offset','open_entry','close_entry','copy_entry','copy_child','merge_encoded','write_encoded','strengthen_child','collapse_root')
POSITIVES={'rotation_branch_wide','rotation_leaf_zero_value','merge_branch_right_collapse','merge_branch_left_collapse','merge_leaf_collapse','reachable_branch_rotation'}
SUITES={'proof':POSITIVES,'negative':{'old_first_child_does_not_stay_at_zero'}}
NEGATIVE='NEGATIVE_ROTATION_FIRST_CHILD_STAYS_ZERO'
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
SCOPE=('native64 little-endian; unchanged complete packed Hylix strengthen_child/collapse_root and movement helpers; '
       'actual source CAPACITY/DEGREE, K/V byte layouts 2/3 and 3/0, capacity31 minimum15; '
       'symbolic payload/header bytes; successful supplied four-slot decoded byte Storage and Block projection; '
       'branch-left rotation and both merge directions/root-collapse composition; '
       'no complete remove_from/search, arbitrary layout/count/history, physical codec/Arena authority, actual nested owners or IC theorem')

def digest(value):return hashlib.sha256(value.encode()).hexdigest()
def require(ok,message):kani.require(ok,'Tree deletion: '+message)
def fragments():
    source=PRODUCT.read_text()
    result={n:complete_item(source,'fn '+n+'(') for n in METHODS}
    result['node']=complete_item(source,'struct EncodedNode {')
    start=source.index('    const CAPACITY: usize =');end=source.index('    const NODE_SIZE:',start)
    result['geometry']=source[start:end]
    result['target']=next(line for line in source.splitlines() if line.startswith('const TARGET_NODE:'))
    cfg=tomllib.loads(PIN.read_text())
    require(kani.sha(PRODUCT)==cfg['product_sha256'] and {n:digest(v) for n,v in result.items()}==cfg['fragments'],'selected product bodies changed')
    return result

def sources(suite):
    f=fragments()
    support=(PROOFS/'support.rs').read_text()
    header='#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
    body='\n'.join(f[n] for n in METHODS)
    code=header+'include!('+json.dumps(str(PROOFS/'support.rs'))+');\n#[derive(Clone)]\n'+f['node']+'\n'+f['target']+'\nimpl<K:Width,V:Width> Map<K,V> {\n'+f['geometry']+body+'\n}\n'
    name='negative.rs' if suite=='negative' else 'proofs.rs'
    code+='include!('+json.dumps(str(PROOFS/name))+');\n'
    return {'main.rs':code.encode()}

def stage(out,suite):
    files=sources(suite)
    for name,value in files.items():(out/name).write_bytes(value)
    return {name:kani.sha(out/name) for name in files}
def verify_stage(out,suite):
    require(all(run_receipt.regular(out/name) and (out/name).read_bytes()==value for name,value in sources(suite).items()),'actual selected source differs')
def inputs():
    helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')]
    return [PRODUCT,*helpers,*sorted(PROOFS.rglob('*.rs'))]
def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
def directory(suite):
    out=kani.TEMP/('tree-deletion-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+suite+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out
def environment(out):
    prepared=kani.environment()
    keys=('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')
    env={k:prepared[k] for k in keys}
    env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+BASE_PATH,CARGO_HOME=str(out/'cargo-home'),
        CARGO_NET_OFFLINE='true',RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',LANG='C',LC_ALL='C',TZ='UTC')
    return env
def register():
    for suite,harnesses in SUITES.items():kani.EXPECTED_HARNESSES['tree-deletion-'+suite]=harnesses
    kani.NEGATIVE_CONTROLS['tree-deletion-negative']=NEGATIVE
def seal(out,metadata):
    files={str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file() and 'target' not in p.relative_to(out).parts and 'cargo-home' not in p.relative_to(out).parts and p.name!='result-seal.json'}
    (out/'result-seal.json').write_text(json.dumps({**metadata,'artifacts':files},indent=2)+'\n');return out
def validate(report,suite,code,manifest):
    summary=kani.validate_report(report,'tree-deletion-'+suite,code,manifest=manifest)
    if suite=='negative':
        failures=[c for h in report['verification_results']['results'] for c in h['checks'] if c['status']=='Failure']
        required=kani.kani_obligations.required('tree-deletion-'+suite,SUITES[suite],manifest=manifest)
        wanted=[o for rows in required.values() for o in rows if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVE))]
        require(len(wanted)==1 and len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==wanted[0],'negative failed outside designated claim')
    return summary
def run(suite):
    register();identity=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths)
    manifest=tomllib.loads(PIN.read_text());inventory=kani.kani_obligations.required('tree-deletion-'+suite,SUITES[suite],manifest=manifest)
    tool=kani.kani_install.capture(kani.TEMP);out=directory(suite);staged=stage(out,suite);env=environment(out)
    argv=list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']))
    for h in sorted(SUITES[suite]):argv+=['--harness',h]
    # Every observation compares at most one sixteen-byte Block. Retain the
    # original unwinding assertion with its sufficient bound, rather than
    # unwinding each dynamic slice comparison to the global memmove bound.
    argv+=['--cbmc-args','--unwindset','memcmp.0:17']
    settings=dict(env)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'toolIdentity':tool,'scope':SCOPE,'suite':suite,'command':argv,'environment':settings,'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}})
    print('Tree deletion',suite,out,flush=True)
    with (out/'run.log').open('w') as log:child=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    (out/'process.json').write_text(json.dumps({'command':argv,'returncode':child.returncode})+'\n')
    receipt.verify();require(snapshot(paths)==before and run_receipt.checkout(ROOT)==identity,'source changed during producer')
    verify_stage(out,suite);kani.kani_install.verify(tool,kani.TEMP)
    kani.validate_diagnostics((out/'run.log').read_text())
    require(run_receipt.regular(out/'result.json'),'missing verifier report')
    summary=validate(json.loads((out/'result.json').read_text()),suite,child.returncode,manifest)
    seal(out,{'suite':suite,'child_exit':child.returncode,'summary':summary,'status':kani.result_status('tree-deletion-'+suite)})
    print(json.dumps({'suite':suite,'summary':summary,'output':str(out)}),flush=True);return out
def body_control():
    run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);out=directory('body-control');files=stage(out,'proof')
    path=out/'main.rs';source=path.read_text();anchor='.copy_within(at..at + Block::SIZE, at + Block::SIZE);'
    require(source.count(anchor)==1,'left-child movement control anchor changed')
    path.write_text(source.replace(anchor,'.copy_within(at..at + Block::SIZE, at);'))
    files['main.rs']=kani.sha(path)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'scope':SCOPE,'control':'omitted actual left-rotation first-child shift'})
    try:verify_stage(out,'proof')
    except RuntimeError as error:
        require(str(error)=='Tree deletion: actual selected source differs','unrelated source-control rejection')
        receipt.verify();require(snapshot(paths)==before,'control source changed')
        (out/'process.json').write_text(json.dumps({'designation':'actual left-child shift omitted','status':'EXPECTED_SOURCE_REJECTION'})+'\n')
        return seal(out,{'suite':'body-control','status':'EXPECTED_SOURCE_REJECTION'})
    raise RuntimeError('Modified actual left-child movement admitted')
def audit(out,expected):
    out=out.resolve();record=out/'result-seal.json';require(run_receipt.regular(record) and kani.sha(record)==expected,'seal differs')
    sealed=json.loads(record.read_text());raw=(out/'inputs.json').read_bytes();data=json.loads(raw);receipt=run_receipt.Receipt(ROOT,out,raw,tuple((n,data[n]) for n in ('factory','sdk','factory_status','sdk_status')),tuple(data['staged'].items()));receipt.verify()
    require(data['sources']==snapshot(inputs()),'audited source differs');suite=sealed['suite']
    for name,h in sealed['artifacts'].items():require(run_receipt.regular(out/name) and kani.sha(out/name)==h,'sealed artifact differs')
    if suite in SUITES:
        register();verify_stage(out,suite);kani.kani_install.verify(data['toolIdentity'],kani.TEMP)
        require(data['environment']=={k:environment(out)[k] for k in data['environment']},'invocation environment differs')
        process=json.loads((out/'process.json').read_text());require(process['command']==data['command'] and process['returncode']==sealed['child_exit'],'actual process differs')
        kani.validate_diagnostics((out/'run.log').read_text())
        require(validate(json.loads((out/'result.json').read_text()),suite,process['returncode'],tomllib.loads(PIN.read_text()))==sealed['summary'],'audited summary differs')
    elif suite=='body-control':
        expected_source=sources('proof')['main.rs'].decode().replace('.copy_within(at..at + Block::SIZE, at + Block::SIZE);','.copy_within(at..at + Block::SIZE, at);').encode()
        require((out/'main.rs').read_bytes()==expected_source and sealed['status']=='EXPECTED_SOURCE_REJECTION','source control differs')
    else:raise RuntimeError('Unknown sealed suite')
    receipt.verify();require(kani.sha(record)==expected,'seal changed during audit');print('TREE_DELETION_AUDIT_PASS',suite,out,flush=True);return sealed
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.tree-deletion.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original path/seal');audit(a.output,a.seal_sha256);return
        outputs=[body_control()] if a.suite in ('all','body-control') else []
        for suite in SUITES if a.suite=='all' else (() if a.suite=='body-control' else (a.suite,)):outputs.append(run(suite))
        if a.suite=='all':
            out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(d),'suite':json.loads((d/'result-seal.json').read_text())['suite'],'seal_sha256':kani.sha(d/'result-seal.json')} for d in outputs]},indent=2)+'\n');print('TREE_DELETION_COHORT',path,kani.sha(path),flush=True)
if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:print('Tree deletion refused:',e,file=sys.stderr);sys.exit(1)
