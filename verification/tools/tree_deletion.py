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
POSITIVES={'open_branch_front_wide','open_branch_middle_zero','open_leaf_end_zero','close_branch_last_wide','close_branch_front_zero','close_empty_parent_branch','phase_reachable'}
SUITES={'proof':POSITIVES,'negative':{'opening_does_not_preserve_old_slot_one'}}
NEGATIVE='NEGATIVE_OPEN_SKIPS_KEY_SHIFT'
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
SCOPE=('native64 little-endian; unchanged complete Hylix open_entry/close_entry and original geometry/offset helpers; '
       'actual source CAPACITY/DEGREE, K/V layouts2/3 and3/0, capacity31; open count15 at0/7/15, close count16 at15/0 and count1 at0; '
       'symbolic independent payload/header bytes and universally quantified in-bounds byte-plane observations, one independent actual Global Box neighbor; '
       'no assumed output images, complete strengthen/remove_from composition, arbitrary layout/count/history, physical codec/Arena authority, nested-owner permission or IC theorem')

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
    authored={p.relative_to(ROOT/'verification/proofs').as_posix():kani.sha(p) for p in PROOFS.rglob('*.rs')}
    require(authored==cfg['files'],'authored proof/native file pins changed')
    return result

def sources(suite):
    require(suite in (*SUITES,'native'),'unknown staged suite')
    f=fragments()
    support=(PROOFS/'support.rs').read_text()
    header='#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
    body='\n'.join(f[n] for n in METHODS)
    code=header+'include!('+json.dumps(str(PROOFS/'support.rs'))+');\n#[derive(Clone)]\n'+f['node']+'\n'+f['target']+'\nimpl<K:Width,V:Width> Map<K,V> {\n'+f['geometry']+body+'\n}\n'
    name='negative.rs' if suite=='negative' else 'native.rs' if suite=='native' else 'phases.rs'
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
def command(out,suite):
    argv=list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']))
    for h in sorted(SUITES[suite]):argv+=['--harness',h]
    return argv+['--cbmc-args','--unwindset','memcmp.0:17']
def artifacts(out):
    files=[p for p in out.rglob('*') if p.is_file() and 'target' not in p.relative_to(out).parts and 'cargo-home' not in p.relative_to(out).parts and p.name!='result-seal.json']
    require(all(run_receipt.regular(p) for p in files),'nonregular sealed artifact')
    return {str(p.relative_to(out)):kani.sha(p) for p in files}
def seal(out,metadata):
    (out/'result-seal.json').write_text(json.dumps({**metadata,'artifacts':artifacts(out)},indent=2)+'\n');return out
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
    # Every observation compares at most one sixteen-byte Block. Retain the
    # original unwinding assertion with its sufficient bound, rather than
    # unwinding each dynamic slice comparison to the global memmove bound.
    argv=command(out,suite)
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
def native():
    identity=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths)
    compiler=native_witness.compiler_identity();out=directory('native');staged=stage(out,'native')
    env=native_environment(compiler)
    argv=[compiler['path'],'--edition=2024',str(out/'main.rs'),'-o',str(out/'witness')]
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'compiler':compiler,'environment':env,'compileCommand':argv,'scope':'finite actual full-helper native composition under supplied decoder/four-slot byte Storage; no complete remove_from/search, nested-owner authority or IC theorem'})
    with (out/'compile.stdout').open('w') as stdout,(out/'compile.stderr').open('w') as stderr:
        compiled=subprocess.run(argv,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=90)
    (out/'compile-process.json').write_text(json.dumps({'command':argv,'returncode':compiled.returncode})+'\n')
    receipt.verify();require(snapshot(paths)==before and native_witness.compiler_identity()==compiler,'native source/compiler changed')
    require(compiled.returncode==0,'native compilation failed');verify_stage(out,'native')
    binary=native_witness.executable_hash(out/'witness');run_argv=[str(out/'witness')]
    with (out/'run.stdout').open('w') as stdout,(out/'run.stderr').open('w') as stderr:
        executed=subprocess.run(run_argv,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
    (out/'run-process.json').write_text(json.dumps({'command':run_argv,'returncode':executed.returncode})+'\n')
    receipt.verify();require(snapshot(paths)==before and run_receipt.checkout(ROOT)==identity and native_witness.compiler_identity()==compiler,'native completion changed')
    require(executed.returncode==0 and (out/'run.stdout').read_bytes()==b'TREE_DELETION_NATIVE_PASS\n' and not (out/'run.stderr').read_bytes(),'native assertion/sentinel failed')
    native_witness.executable_hash(out/'witness',binary)
    return seal(out,{'suite':'native','status':'FINITE_NATIVE_PASS','compiler':compiler,'binary':binary})
def native_environment(compiler):
    # Rustc is invoked directly; no Cargo cache or inherited Rust loader/flags.
    return {'RUSTC':compiler['path'],'RUSTUP_AUTO_INSTALL':'0','PATH':str(Path(compiler['path']).parent)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC'}
def body_control():
    run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);out=directory('body-control');files=stage(out,'proof')
    path=out/'main.rs';source=path.read_text();anchor='Self::key_offset(index)..Self::key_offset(old),\n            Self::key_offset(index + 1),'
    require(source.count(anchor)==1,'opening shift control anchor changed')
    path.write_text(source.replace(anchor,'Self::key_offset(index)..Self::key_offset(old),\n            Self::key_offset(index),'))
    files['main.rs']=kani.sha(path)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'scope':SCOPE,'control':'omitted actual opening key shift'})
    try:verify_stage(out,'proof')
    except RuntimeError as error:
        require(str(error)=='Tree deletion: actual selected source differs','unrelated source-control rejection')
        receipt.verify();require(snapshot(paths)==before,'control source changed')
        (out/'process.json').write_text(json.dumps({'designation':'actual opening key shift omitted','status':'EXPECTED_SOURCE_REJECTION'})+'\n')
        return seal(out,{'suite':'body-control','status':'EXPECTED_SOURCE_REJECTION'})
    raise RuntimeError('Modified actual opening shift admitted')
def audit(out,expected):
    out=out.resolve();record=out/'result-seal.json';require(run_receipt.regular(record) and kani.sha(record)==expected,'seal differs')
    sealed=json.loads(record.read_text());raw=(out/'inputs.json').read_bytes();data=json.loads(raw);receipt=run_receipt.Receipt(ROOT,out,raw,tuple((n,data[n]) for n in ('factory','sdk','factory_status','sdk_status')),tuple(data['staged'].items()));receipt.verify()
    require(data['sources']==snapshot(inputs()),'audited source differs');suite=sealed['suite']
    require(sealed['artifacts']==artifacts(out),'sealed artifact inventory/content differs')
    if suite in SUITES:
        register();verify_stage(out,suite);kani.kani_install.verify(data['toolIdentity'],kani.TEMP)
        require(data['environment']==environment(out),'invocation environment differs')
        process=json.loads((out/'process.json').read_text());require(process['command']==data['command']==command(out,suite) and process['returncode']==sealed['child_exit'],'actual process differs')
        kani.validate_diagnostics((out/'run.log').read_text())
        require(validate(json.loads((out/'result.json').read_text()),suite,process['returncode'],tomllib.loads(PIN.read_text()))==sealed['summary'] and sealed['status']==kani.result_status('tree-deletion-'+suite),'audited summary/status differs')
    elif suite=='body-control':
        expected_source=sources('proof')['main.rs'].decode().replace('Self::key_offset(index)..Self::key_offset(old),\n            Self::key_offset(index + 1),','Self::key_offset(index)..Self::key_offset(old),\n            Self::key_offset(index),').encode()
        require((out/'main.rs').read_bytes()==expected_source and sealed['status']=='EXPECTED_SOURCE_REJECTION','source control differs')
    elif suite=='native':
        verify_stage(out,'native');require(data['compiler']==sealed['compiler']==native_witness.compiler_identity(),'native compiler differs')
        require(data['environment']==native_environment(data['compiler']),'native environment differs')
        native_witness.executable_hash(out/'witness',sealed['binary'])
        compile_argv=[data['compiler']['path'],'--edition=2024',str(out/'main.rs'),'-o',str(out/'witness')]
        require(data['compileCommand']==compile_argv and json.loads((out/'compile-process.json').read_text())=={'command':compile_argv,'returncode':0},'native compile process differs')
        require(json.loads((out/'run-process.json').read_text())=={'command':[str(out/'witness')],'returncode':0} and (out/'run.stdout').read_bytes()==b'TREE_DELETION_NATIVE_PASS\n' and not (out/'run.stderr').read_bytes() and sealed['status']=='FINITE_NATIVE_PASS','native execution differs')
    else:raise RuntimeError('Unknown sealed suite')
    receipt.verify();require(kani.sha(record)==expected,'seal changed during audit');print('TREE_DELETION_AUDIT_PASS',suite,out,flush=True);return sealed
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','native','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.tree-deletion.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original path/seal');audit(a.output,a.seal_sha256);return
        outputs=[body_control()] if a.suite in ('all','body-control') else []
        if a.suite in ('all','native'):outputs.append(native())
        for suite in SUITES if a.suite=='all' else (() if a.suite in ('body-control','native') else (a.suite,)):outputs.append(run(suite))
        if a.suite=='all':
            out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(d),'suite':json.loads((d/'result-seal.json').read_text())['suite'],'seal_sha256':kani.sha(d/'result-seal.json')} for d in outputs]},indent=2)+'\n');print('TREE_DELETION_COHORT',path,kani.sha(path),flush=True)
if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:print('Tree deletion refused:',e,file=sys.stderr);sys.exit(1)
