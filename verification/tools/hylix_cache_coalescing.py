#!/usr/bin/env python3
"""Source-exact Hylix cache invalidation with separate coalescing research."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, subprocess, sys, tomllib, uuid
import checkpoint_seal, kani, native_sdk, native_witness, run_receipt
import hylix_histories as prior
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/hylix-cache-coalescing'
PIN = Path(__file__).with_suffix('.toml')
METHODS = (*prior.METHODS, 'fn release_slab(', 'fn remove_list(', 'fn insert_list(', 'fn free_bin(',
    'fn address(', 'fn descriptor(', 'fn admitted_class(')
OWNER = prior.PROOFS / 'kani/support.rs'
OWNER_ITEMS = ('struct Image {', 'unsafe impl Memory for Image', 'fn same(', 'fn disk(')
SUITES = {
    'prefix': ('positive.rs', {'arena::proofs::actual_one_write_invalidation_refuses_old_token_while_backing_is_live'}),
    'negative': ('negative.rs', {'arena::proofs::unpublished_release_invalidation_cannot_admit_old_token'}),
    'wide-prefix-research': ('frontier_prefix.rs', {'arena::proofs::actual_release_invalidation_prefix_collision_publication_and_token_boundary'}),
    'byte-frame-research': ('frame.rs', {'arena::proofs::supplied_owning_image_write_frames_every_exterior_byte'}),
}
QUALIFICATION_SUITES = ('prefix','negative')
FRONTIERS = ('wide-prefix-research','byte-frame-research')
NEGATIVE = 'NEGATIVE_UNPUBLISHED_INVALIDATION_ADMITS_OLD_TOKEN'
SCOPE = ('native64 actual Arena/cache16 and source-exact release_slab invalidation prefix before first neighbor branch, '
    'method name specialized only; actual save_slab/flush_slab/slab/admitted_class/address/descriptor/validate_slab; '
    'fixed counters7/11, supplied coherent initialized8KiB owner and writable IO frame, dirty canonical left key4096 '
    'colliding with released key5120; pre-effect token admission, backing descriptor first==11 and dirty_slabs==1 '
    'after the prefix, then canonical old-token refusal only; no exact write-trace/full-descriptor equality, publication, '
    'full counters, arbitrary-byte frame, coalescing, production WorkingSet, allocation origin '
    'or compiler/VM/IC/rollback theorem')
NATIVE_SCOPE = ('32768 finite source-selected complete actual Arena release/coalescing/cache/list/retirement scenarios '
    'over8192 byte positions and four counter cases, plus4 distinct prefix scenarios; supplied owning initialized8KiB '
    'image and IO seam; exact graph/write-trace/live-byte/foreign-owner/token checks, not production WorkingSet or '
    'universal formal physical/coalescing/history/IC/rollback theorem')
SCOPES = {'prefix':SCOPE,'negative':SCOPE,
    'wide-prefix-research':'UNQUALIFIED EXPERIMENT: actual invalidation prefix plus publication and full24-bit counters; supplied owning8KiB image; no formal export',
    'byte-frame-research':'UNQUALIFIED EXPERIMENT: actual supplied Image::write with arbitrary64-byte input and observed position/value in otherwise zero8KiB image; no formal export'}
NATIVE_SENTINEL = b'HYLIX_CACHE_COALESCING_NATIVE_32772\n'


def require(ok, message): kani.require(ok, 'Hylix cache coalescing: ' + message)


def inputs():
    return list(dict.fromkeys([*prior.inputs(), OWNER, *sorted(PROOFS.glob('*.rs'))]))


def snapshot(): return prior.snapshot(inputs())


def manifest():
    data = tomllib.loads(PIN.read_text())
    files = [*sorted(PROOFS.glob('*.rs')), OWNER, prior.PROOFS/'kani/provider.rs']
    require(data['files'] == {p.relative_to(ROOT/'verification/proofs').as_posix():kani.sha(p) for p in files},
            'complete proof/provider inventory changed')
    for p in files: prior.regular_parents(p, ROOT/'verification/proofs')
    return data


def selected():
    source = prior.ARENA.read_text()
    parts = {m:complete_item(source,m) for m in (*prior.DECLARATIONS,*METHODS)}
    prior.selected_arena() # Also checks actual cache geometry.
    start = source.index('const MAGIC:'); end = source.index('#[derive(Clone, Copy)]\nstruct Header')
    parts['constants'] = source[start:end]
    release=parts['fn release_slab('];boundary='        if slab.before != 0 {'
    require(release.count(boundary)==2,'release neighbor/tail branch population differs')
    parts['release-prefix']=release[:release.index(boundary)]+'    }'
    parts.update({'owner:'+m:complete_item(OWNER.read_text(),m) for m in OWNER_ITEMS})
    data = manifest()
    require(data['product_sha256']==kani.sha(prior.ARENA)
        and data['fragments']=={n:hashlib.sha256(v.encode()).hexdigest() for n,v in parts.items()},
        'actual source/owning lower kernel changed')
    return parts


def sources(suite):
    require(suite in (*SUITES,'native'), 'unknown suite')
    parts = selected()
    arena = ('use crate::{Error,Result};use crate::memory::Memory;use core::cell::{Cell,RefCell};\n'
        + '\n'.join(parts[m] for m in prior.DECLARATIONS) + '\n' + parts['constants']
        + '\nimpl<M:Memory> Arena<M> {\n' + '\n'.join(parts[m] for m in METHODS if m!='fn release_slab(')
        + '\n'+(parts['fn release_slab('] if suite=='native' else '')
        + '\n'+parts['release-prefix'].replace('fn release_slab(', 'fn release_invalidation_prefix(')+'\n}\n'
        + '\nmod proofs {use super::*;\n' + '\n'.join(parts['owner:'+m] for m in OWNER_ITEMS)
        + '\ninclude!(' + json.dumps(str(PROOFS/'support.rs')) + ');\n')
    if suite=='native': arena += 'include!('+json.dumps(str(PROOFS/'native_checks.rs'))+');\n'
    if suite in ('wide-prefix-research','native'):arena += 'include!('+json.dumps(str(PROOFS/'prefix.rs'))+');\n'
    arena += 'include!('+json.dumps(str(PROOFS/('native.rs' if suite=='native' else SUITES[suite][0])))+');\n}\n'
    if suite=='native': arena+='pub fn run(){proofs::run()}\n'
    constant = next(l for l in prior.LIB.read_text().splitlines() if l.startswith('pub const HYLIX_FORMAT:'))
    files = {'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
        'extern crate self as cdk_rsx_platform;pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
        'mod working_set;mod arena;\n'+constant+'\nfn main(){'+('arena::run();' if suite=='native' else '')+'}\n').encode(),
        'arena.rs':arena.encode(), 'working_set.rs':(prior.PROOFS/'kani/provider.rs').read_bytes(),
        'memory.rs':prior.MEMORY[0].read_bytes()}
    for p in prior.MEMORY[1:]:files['memory/'+p.name]=p.read_bytes()
    return files


def stage(out,suite):
    files=sources(suite)
    for n,b in files.items():
        p=out/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b)
    return {n:kani.sha(out/n) for n in files}


def verify_stage(out,suite):
    files=sources(suite)
    require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in files.items()),'canonical source differs')
    authored={n for n in files}; generated={'inputs.json','checkpoint-seal.json','result.json','run.exit','run.log','native.json','witness'}
    for label in ('run','compile'):
        generated.update(label+'.'+s for s in ('stdout','stderr','exit','log','process.json'))
    for p in out.rglob('*'):
        n=p.relative_to(out).as_posix();top=n.split('/')[0]
        if top in ('target','temp'):
            require(not (out/top).is_symlink(),'symlinked generated directory');continue
        if p.is_dir():require(not p.is_symlink() and any(x.startswith(n+'/') for x in authored),'unlisted authored directory')
        else:require(n in authored or n in generated,'unlisted authored/build/config input: '+n);prior.regular_parents(p,out)


def directory(label):
    out=kani.TEMP/('hylix-cache-coalescing-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8])
    out.mkdir();(out/'temp').mkdir();return out


def register():
    for s,(_,hs) in SUITES.items():kani.EXPECTED_HARNESSES['hylix-cache-coalescing-'+s]=hs
    kani.NEGATIVE_CONTROLS['hylix-cache-coalescing-negative']=NEGATIVE


def command(out,suite):
    argv=list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']))
    for h in sorted(SUITES[suite][1]):argv+=['--harness',h]
    return argv


def validate_report(report,suite,code):
    data=manifest();summary=kani.validate_report(report,'hylix-cache-coalescing-'+suite,code,manifest=data)
    if suite=='negative':
        rows=kani.kani_obligations.required('hylix-cache-coalescing-'+suite,SUITES[suite][1],manifest=data)
        expected=[o for rs in rows.values() for o in rs if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVE))]
        failed=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
        require(len(expected)==len(failed)==1 and kani.kani_obligations.check_identity(failed[0])==expected[0],'negative failed outside exact designated assertion')
    return summary


def validate_declaration(metadata,out,suite):
    require(metadata['command']==command(out,suite) and metadata['environment']==prior.proof_environment(out)[1]
        and metadata['cwd']==str(out) and metadata['scope']==SCOPES[suite] and metadata['manifest_sha256']==kani.sha(PIN)
        and metadata['helper_environment']==prior.BASE_ENVIRONMENT and metadata['budgets']=={'harness':90,'outer':180},
        'proof command/environment/scope/budget differs')


def proof_qualification(suite,summary):
    return {'suite':suite,'status':kani.result_status('hylix-cache-coalescing-'+suite),'summary':summary}


@prior.controlled_helpers
def run(suite):
    register();original=run_receipt.checkout(ROOT);before=snapshot();data=manifest()
    inventory=kani.kani_obligations.required('hylix-cache-coalescing-'+suite,SUITES[suite][1],manifest=data)
    tools=kani.kani_install.capture(kani.TEMP);out=directory(suite);files=stage(out,suite);env,settings=prior.proof_environment(out);argv=command(out,suite)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':tools,'scope':SCOPES[suite],'suite':suite,
        'command':argv,'cwd':str(out),'environment':settings,'helper_environment':prior.BASE_ENVIRONMENT,
        'manifest_sha256':kani.sha(PIN),'budgets':{'harness':90,'outer':180},
        'inventory':{h:[o.check() for o in rs] for h,rs in inventory.items()}})
    print('HYLIX_CACHE_COALESCING_RUN',suite,out,flush=True)
    code,capped=prior.process(out,'run',argv,env,180)
    require(not capped,'outer Kani process capped');receipt.verify();require(snapshot()==before,'source changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
    summary=validate_report(json.loads((out/'result.json').read_text()),suite,code)
    status=kani.result_status('hylix-cache-coalescing-'+suite)
    seal=checkpoint_seal.capture(out,kind='hylix-cache-coalescing-kani',qualification=proof_qualification(suite,summary))
    print('HYLIX_CACHE_COALESCING_RESULT',suite,status,out,seal,flush=True);return out,seal


@prior.controlled_helpers
def body_control():
    original=run_receipt.checkout(ROOT);before=snapshot();out=directory('body-control');files=stage(out,'prefix')
    p=out/'arena.rs';text=p.read_text();anchor='self.flush_slab(slot);';require(text.count(anchor)==1,'collision control anchor differs')
    p.write_text(text.replace(anchor,'let _ = slot;'));files['arena.rs']=kani.sha(p)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':{},'control':'removed collision writeback'})
    try:verify_stage(out,'prefix')
    except RuntimeError as e:
        require(str(e)=='Hylix cache coalescing: canonical source differs','unrelated source rejection')
        receipt.verify();require(snapshot()==before,'control input changed')
        seal=checkpoint_seal.capture(out,kind='hylix-cache-coalescing-source-control',qualification={'status':'EXPECTED_REJECTION'})
        print('HYLIX_CACHE_COALESCING_BODY_REJECTED',out,seal,flush=True);return out,seal
    raise RuntimeError('Missing actual collision flush admitted')


def native_commands(out,compiler):
    return ([str(compiler),'--edition=2024','--target',kani.PIN['target'],'-Cpanic=unwind',str(out/'main.rs'),'-o',str(out/'witness')], [str(out/'witness')])


@prior.controlled_helpers
def native():
    original=run_receipt.checkout(ROOT);before=snapshot();manifest();compiler=native_witness.compiler_identity();out=directory('native');files=stage(out,'native')
    env,external=native_sdk.native_environment(out,Path(compiler['path']));commands=native_commands(out,Path(compiler['path']))
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':{'compiler':compiler},'native':True,'scope':NATIVE_SCOPE,
        'commands':list(commands),'environment':env,'externalEnvironment':external,'cwd':str(out),'budgets':{'compile':120,'run':30},'helper_environment':prior.BASE_ENVIRONMENT})
    print('HYLIX_CACHE_COALESCING_NATIVE',out,flush=True)
    for label,argv,cap in (('compile',commands[0],120),('run',commands[1],30)):
        code,capped=prior.process(out,label,argv,env,cap);require(not capped and code==0,'native '+label+' failed')
        receipt.verify();require(snapshot()==before and native_witness.compiler_identity()==compiler,'native inputs changed');verify_stage(out,'native')
    require((out/'run.stdout').read_bytes()==NATIVE_SENTINEL and not (out/'run.stderr').read_bytes(),'native nonempty population differs')
    binary=native_witness.executable_hash(out/'witness');(out/'native.json').write_text(json.dumps({'executable_sha256':binary})+'\n')
    seal=checkpoint_seal.capture(out,kind='hylix-cache-coalescing-native',qualification={'scenarios':32772},external={**external,compiler['path']:compiler['sha256']})
    print('HYLIX_CACHE_COALESCING_NATIVE_PASS',out,seal,flush=True);return out,seal


@prior.controlled_helpers
def audit(out,seal):
    out=Path(out).resolve();metadata=json.loads((out/'inputs.json').read_text())
    if 'tests' in metadata:prior.audit(out,seal);return
    original=run_receipt.checkout(ROOT);register();require(metadata['sources']==snapshot(),'audited source differs')
    record=checkpoint_seal.verify(out,seal,factory=original['factory'],sdk=original['sdk'],tools=metadata['binaries'])
    if metadata.get('control'):
        expected=sources('prefix');expected['arena.rs']=expected['arena.rs'].replace(b'self.flush_slab(slot);',b'let _ = slot;')
        require(metadata['control']=='removed collision writeback' and all((out/n).read_bytes()==b for n,b in expected.items())
            and record['kind']=='hylix-cache-coalescing-source-control' and record['qualification']=={'status':'EXPECTED_REJECTION'},'canonical source control differs')
    elif metadata.get('native'):
        verify_stage(out,'native');compiler=native_witness.compiler_identity();env,external=native_sdk.native_environment(out,Path(compiler['path']));commands=native_commands(out,Path(compiler['path']))
        require(metadata['commands']==list(commands) and metadata['environment']==env and metadata['externalEnvironment']==external
            and metadata['binaries']=={'compiler':compiler} and metadata['cwd']==str(out) and metadata['scope']==NATIVE_SCOPE
            and metadata['budgets']=={'compile':120,'run':30} and metadata['helper_environment']==prior.BASE_ENVIRONMENT,
            'native canonical declaration differs')
        for label,argv,cap in (('compile',commands[0],120),('run',commands[1],30)):prior.process_record(out,label,argv,env,cap)
        require((out/'run.stdout').read_bytes()==NATIVE_SENTINEL and not (out/'run.stderr').read_bytes()
            and json.loads((out/'native.json').read_text())=={'executable_sha256':native_witness.executable_hash(out/'witness')}
            and record['kind']=='hylix-cache-coalescing-native' and record['qualification']=={'scenarios':32772}
            and record['external']=={**external,compiler['path']:compiler['sha256']},'native qualification differs')
    else:
        suite=metadata['suite'];tools=kani.kani_install.capture(kani.TEMP);require(metadata['binaries']==tools,'Kani tools changed')
        verify_stage(out,suite);validate_declaration(metadata,out,suite)
        code=int((out/'run.exit').read_text());prior.process_record(out,'run',command(out,suite),prior.proof_environment(out)[0],180,expected=code)
        summary=validate_report(json.loads((out/'result.json').read_text()),suite,code)
        require(record['kind']=='hylix-cache-coalescing-kani' and record['qualification']==proof_qualification(suite,summary),'Kani qualification differs')
    require(snapshot()==metadata['sources'] and run_receipt.checkout(ROOT)==original,'audit inputs changed')
    print('HYLIX_CACHE_COALESCING_AUDIT_PASS',out,seal,flush=True)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=('all','audit','native','sdk-native','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.hylix-cache-coalescing.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.action=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output/seal');audit(a.output,a.seal_sha256);return
        outputs=[]
        if a.action in ('all','body-control'):outputs.append(body_control())
        if a.action in ('all','native'):outputs.append(native())
        if a.action in ('all','sdk-native'):outputs.append(prior.native())
        for s in QUALIFICATION_SUITES if a.action=='all' else (() if a.action not in SUITES else (a.action,)):outputs.append(run(s))
        if a.action=='all':
            out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(p),'seal_sha256':s} for p,s in outputs]},indent=2)+'\n')
            print('HYLIX_CACHE_COALESCING_COHORT',path,kani.sha(path),flush=True)


if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:
        print('Hylix cache coalescing refused:',error,file=sys.stderr);sys.exit(1)
