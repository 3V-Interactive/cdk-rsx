#!/usr/bin/env python3
"""Actual Nyxus intrusive slab headers and supplied-span slot ownership joins."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,subprocess,sys,tomllib,uuid
import kani,kani_obligations,checkpoint_seal,run_receipt,nyxus_histories,minima_wrappers,native_witness,slab_release_fragment,slab_allocation_fragment

ROOT=kani.ROOT;SOURCE=kani.PLATFORM/'transient.rs';ALLOCATION=SOURCE.with_name('allocation.rs')
PROOFS=ROOT/'verification/proofs/nyxus-slabs';MANIFEST=Path(__file__).with_suffix('.toml')
SUITES={
    'link-heap':('heap_prepend_actual_populated_header','prepend'),
    'link-hinted':('hinted_prepend_actual_populated_header','prepend'),
    'unlink-heap':('heap_unlink_actual_head_middle_tail','unlink'),
    'unlink-hinted':('hinted_unlink_actual_head_middle_tail','unlink'),
    'head-negative':('negative_prepend_forgets_existing_head','prepend'),
    'middle-negative':('negative_unlink_retains_middle_edge','unlink'),
    'owned-heap':('heap_full_partial_reuse_actual_owned_slot','owned_cycle'),
    'owned-hinted':('hinted_full_partial_reuse_actual_owned_slot','owned_cycle'),
    'owned-negative':('negative_full_partial_keeps_prior_head','owned_cycle'),
}
NEGATIVES={'head-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_OLD_HEAD','middle-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_MIDDLE_EDGE',
    'owned-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_FULL_PARTIAL_HEAD'}
SCOPE=('native64 actual unchanged production Heap/HintedHeap link_slab/unlink_slab; four real distinct owned typed headers, '
    'arbitrary framed payload fields, all77 classes, ordinary domain0/all3 hinted domains, '
    'empty/populated prepend and singleton/head/middle/tail removal; symbolic queried exterior bins/reserved bytes; '
    'structural local header theorem, not a valid whole-Heap/page/slot census, physical span authority, arbitrary history, Rust alias or Wasm theorem')
OWNED_SCOPE=('native64 little-endian supplied actual256-byte aligned class0 span and disjoint live-complement/eight-byte slot loans; '
    'initial full28-slot header supplied, queried byte initialized while all other payload bytes may remain uninitialized; '
    'actual span_base recovery checked against this typed header; exact source nonfinal-decrement/guard/tail and complete partial-allocation fragments, '
    'actual populated link/unlink; ordinary domain0/all3 hinted domains, all28 slot indexes and224 queried payload positions; '
    'full public entry capped/open, no authoritative span/ticket census, PageSource construction/final return, universal Rust alias or Wasm theorem')
NATIVE_SCOPE='finite exact product-compiler header cases and complete public release/allocate owning comparisons; no rollback/physical provider theorem'

def scope(suite):return OWNED_SCOPE if SUITES[suite][1]=='owned_cycle' else SCOPE

def register():
    for suite,(name,_) in SUITES.items():kani.EXPECTED_HARNESSES['nyxus-slabs-'+suite]={'transient::proofs::'+name}
    for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['nyxus-slabs-'+suite]=marker

def manifest():
    data=tomllib.loads(MANIFEST.read_text())
    files={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.glob('*.rs')}
    kani.require(set(data['files'])==set(files),'slab authored file membership changed')
    for name,path in files.items():
        kani.require(kani.sha(path)==data['files'][name],'slab authored file changed: '+name)
        kani.require(not any(t in path.read_text() for t in ('kani::assume','kani::stub','#[trusted]','#[ignore]','external_body','admit!')),'unchecked slab proof premise')
    return data

def inputs():
    return list(dict.fromkeys([SOURCE,ALLOCATION,MANIFEST,*[p for p in PROOFS.glob('*.rs')],
        *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')]]))

def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}

def sources(action='proof'):
    original=SOURCE.read_bytes();released,_=slab_release_fragment.nonfinal(original);allocated,_=slab_allocation_fragment.stage(original)
    tail=('\npub mod proofs { use super::*;\ninclude!('+json.dumps(str(PROOFS/'headers.rs'))+');\n'
        'include!('+json.dumps(str(PROOFS/'owned.rs'))+');\n'
        '#[cfg(kani)] include!('+json.dumps(str(PROOFS/'kani.rs'))+');\n'
        '#[cfg(not(kani))] include!('+json.dumps(str(PROOFS/'native.rs'))+');\n'
        +('include!('+json.dumps(str(PROOFS/'move.rs'))+');\n' if action=='move' else '')+'}\n')
    main=('#![allow(dead_code,unexpected_cfgs,unused_variables)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian scope");\n'
        'extern crate core;mod allocation;mod transient;fn main(){#[cfg(not(kani))] transient::proofs::native_run();}\n')
    return {'main.rs':main.encode(),
        'allocation.rs':ALLOCATION.read_bytes(),'transient.rs':original+released+allocated+tail.encode()}

def verify_stage(output,action='proof'):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data for name,data in sources(action).items()),'Nyxus slab canonical complete source changed')

def output_dir(action):
    out=kani.TEMP/('nyxus-slabs-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+action+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def environment(output):
    base=kani.environment();env=dict(minima_wrappers.BASE_ENVIRONMENT)
    env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
    env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+minima_wrappers.BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(kani.TEMP/'nyxus-slabs-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',TMPDIR=str(output/'temp'),CARGO_NET_OFFLINE='true')
    return env

def command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','transient::proofs::'+SUITES[suite][0]]))

@minima_wrappers.controlled_helpers
def run(suite):
    register();original=run_receipt.checkout(ROOT);spec=manifest();before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    kani_obligations.required('nyxus-slabs-'+suite,{'transient::proofs::'+SUITES[suite][0]},manifest=spec)
    output=output_dir(suite);files=sources()
    for name,data in files.items():(output/name).write_bytes(data)
    (output/'temp').mkdir();env=environment(output);cmd=command(output,suite)
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':tools,'suite':suite,'scope':scope(suite),'command':cmd,'environment':env,'cwd':str(output),
        'helper_environment':minima_wrappers.BASE_ENVIRONMENT})
    print('NYXUS_SLABS_RUN',suite,output,flush=True)
    code=minima_wrappers.process(output,'run',cmd,env,120)
    receipt.verify();verify_stage(output);kani.require(snapshot()==before,'slab input drift');kani.kani_install.verify(tools,kani.TEMP)
    summary=kani.validate_run(output,'nyxus-slabs-'+suite,code,manifest=spec)
    seal=checkpoint_seal.capture(output,kind='nyxus-slabs',qualification={'suite':suite,'summary':summary,'actual_exit':code})
    print('NYXUS_SLABS_PASS',output,seal,json.dumps(summary),flush=True);return output,seal

@minima_wrappers.controlled_helpers
def source_control():
    original=run_receipt.checkout(ROOT);manifest();before=snapshot();output=output_dir('source-control')
    files=sources()
    for name,content in files.items():(output/name).write_bytes(content)
    path=output/'transient.rs';text=path.read_text();needle='            *head = slab;'
    kani.require(text.count(needle)==1,'slab source-control anchor changed');path.write_text(text.replace(needle,'            *head = ptr::null_mut();'))
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':{},'source_control':True,'helper_environment':minima_wrappers.BASE_ENVIRONMENT,'cwd':str(ROOT)})
    try:verify_stage(output)
    except RuntimeError as error:
        kani.require(str(error)=='Nyxus slab canonical complete source changed','unrelated slab source rejection')
        receipt.verify();kani.require(snapshot()==before,'slab source-control input drift')
        seal=checkpoint_seal.capture(output,kind='nyxus-slabs-source-control',qualification={'status':'EXPECTED_SOURCE_REJECTION'})
        print('NYXUS_SLABS_SOURCE_REJECTED',output,seal,flush=True);return output,seal
    raise RuntimeError('altered actual slab head publication admitted')

def native_environment(output,compiler):
    env=native_witness.environment(compiler);env.update(TMPDIR=str(output/'temp'));return env

def native_commands(output,compiler,action):
    argv=[str(compiler),'--edition=2024','--target',kani.PIN['target'],str(output/'main.rs'),'-o',str(output/'witness'),
        '-C','panic=unwind','--check-cfg','cfg(kani)']
    if action=='move':argv+=['--error-format=json']
    return [argv]+([] if action=='move' else [[str(output/'witness')]])

def validate_native(output,action,code):
    if action=='move':
        errors=[json.loads(line) for line in (output/'compile.stderr').read_text().splitlines() if line.startswith('{')]
        real=[row for row in errors if row.get('level')=='error' and row.get('code')]
        expected_line=next(i for i,line in enumerate((PROOFS/'move.rs').read_text().splitlines(),1) if 'let _duplicate=' in line)
        kani.require(code==1 and len(real)==1 and real[0]['code']['code']=='E0382' and real[0]['message']=='use of moved value: `live`'
            and any(s['is_primary'] and s['file_name']==str(PROOFS/'move.rs') and s['line_start']==expected_line for s in real[0]['spans']),
            'slab move control did not reject exactly the duplicate owned cell')
        kani.require(all(r.get('code') or r.get('message')=='aborting due to 1 previous error' for r in errors if r.get('level')=='error'),
            'unrelated slab move compiler rejection')
    else:
        kani.require(code==0 and (output/'run.stdout').read_text()=='NYXUS_SLABS_NATIVE_OK 1848 headers 288 owning joins\n'
            and not (output/'run.stderr').read_bytes(),'slab native source comparison failed')

@minima_wrappers.controlled_helpers
def native(action='native'):
    original=run_receipt.checkout(ROOT);manifest();before=snapshot();compiler=native_witness.compiler_identity();binary=Path(compiler['path'])
    output=output_dir(action);files=sources(action)
    for name,content in files.items():(output/name).write_bytes(content)
    (output/'temp').mkdir();env=native_environment(output,binary);cmds=native_commands(output,binary,action)
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':compiler,'native':action,'scope':NATIVE_SCOPE,
        'commands':cmds,'environment':env,'helper_environment':minima_wrappers.BASE_ENVIRONMENT,'cwd':str(output)})
    print('NYXUS_SLABS_NATIVE_RUN',action,output,flush=True)
    code=minima_wrappers.process(output,'compile',cmds[0],env,180)
    receipt.verify();verify_stage(output,action);kani.require(snapshot()==before,'slab native input drift')
    if action=='native':
        kani.require(code==0,'slab native compile failed')
        code=minima_wrappers.process(output,'run',cmds[1],env,30)
    validate_native(output,action,code);receipt.verify();verify_stage(output,action)
    kani.require(snapshot()==before and native_witness.compiler_identity()==compiler,'slab native source/compiler drift')
    seal=checkpoint_seal.capture(output,kind='nyxus-slabs-native',qualification={'action':action,'actual_exit':code},external={compiler['path']:compiler['sha256']})
    print('NYXUS_SLABS_NATIVE_PASS',action,output,seal,flush=True);return output,seal

@minima_wrappers.controlled_helpers
def audit(output,seal):
    register();original=run_receipt.checkout(ROOT);spec=manifest();output=Path(output).resolve();metadata=json.loads((output/'inputs.json').read_text())
    if metadata.get('source_control'):
        record=checkpoint_seal.verify(output,seal,factory=original['factory'],sdk=original['sdk'],tools={})
        expected=sources();needle=b'            *head = slab;';expected['transient.rs']=expected['transient.rs'].replace(needle,b'            *head = ptr::null_mut();')
        kani.require(record['kind']=='nyxus-slabs-source-control' and metadata['sources']==snapshot()
            and metadata['helper_environment']==minima_wrappers.BASE_ENVIRONMENT and metadata['cwd']==str(ROOT)
            and all((output/name).read_bytes()==content for name,content in expected.items())
            and record['qualification']=={'status':'EXPECTED_SOURCE_REJECTION'},'slab source-control drift')
        try:verify_stage(output)
        except RuntimeError as error:kani.require(str(error)=='Nyxus slab canonical complete source changed','wrong slab source rejection')
        else:raise RuntimeError('slab source mutation admitted')
    elif 'native' in metadata:
        compiler=native_witness.compiler_identity();record=checkpoint_seal.verify(output,seal,factory=original['factory'],sdk=original['sdk'],tools=compiler)
        action=metadata['native'];cmds=native_commands(output,Path(compiler['path']),action);env=native_environment(output,Path(compiler['path']))
        kani.require(record['kind']=='nyxus-slabs-native' and metadata['sources']==snapshot() and metadata['commands']==cmds
            and metadata['environment']==env and metadata['helper_environment']==minima_wrappers.BASE_ENVIRONMENT and metadata['cwd']==str(output)
            and metadata['scope']==NATIVE_SCOPE and action in ('native','move')
            and record['external']=={compiler['path']:compiler['sha256']},'slab native declaration drift')
        verify_stage(output,action);code=minima_wrappers.process_record(output,'compile',cmds[0],180,env)
        if action=='native':
            kani.require(code==0,'slab native compile exit drift');code=minima_wrappers.process_record(output,'run',cmds[1],30,env)
        validate_native(output,action,code)
        kani.require(record['qualification']=={'action':action,'actual_exit':code},'slab native qualification drift')
    else:
        tools=kani.kani_install.capture(kani.TEMP);record=checkpoint_seal.verify(output,seal,factory=original['factory'],sdk=original['sdk'],tools=tools)
        suite=metadata['suite'];env=environment(output);cmd=command(output,suite)
        kani.require(record['kind']=='nyxus-slabs' and metadata['sources']==snapshot() and metadata['command']==cmd and metadata['environment']==env
            and metadata['scope']==scope(suite) and metadata['cwd']==str(output) and metadata['helper_environment']==minima_wrappers.BASE_ENVIRONMENT,
            'slab proof declaration drift')
        verify_stage(output);code=minima_wrappers.process_record(output,'run',cmd,120,env)
        summary=kani.validate_run(output,'nyxus-slabs-'+suite,code,manifest=spec)
        kani.require(record['qualification']=={'suite':suite,'summary':summary,'actual_exit':code},'slab proof qualification drift')
    print('NYXUS_SLABS_AUDIT_PASS',output,seal,flush=True)

def main(argv=None):
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=tuple(SUITES)+('all','native','move','source-control','audit'))
    p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');args=p.parse_args(argv)
    with (kani.TEMP/'.nyxus-slabs.lock').open('a') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='all':
            source_control();native();native('move')
            for suite in SUITES:run(suite)
        elif args.action in ('native','move'):native(args.action)
        elif args.action=='source-control':source_control()
        elif args.action=='audit':
            kani.require(args.output is not None and args.seal_sha256 is not None,'slab audit requires original output and reviewed seal')
            audit(args.output,args.seal_sha256)
        else:run(args.action)

if __name__=='__main__':
    try:main()
    except (RuntimeError,OSError,subprocess.CalledProcessError) as error:print(error,file=sys.stderr);sys.exit(1)
