#!/usr/bin/env python3
"""Source-bound ChildMap control flow over an explicit exclusive metadata projection."""
from pathlib import Path
import argparse,fcntl,hashlib,json,os,re,signal,subprocess,sys,uuid,tempfile
import creusot,creusot_report,kani,run_receipt,checkpoint_seal,native_witness,stable_authority
from provider_resource import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/store-childmap'
SOURCE=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-store/src/children.rs'
BASE_ENVIRONMENT={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}
SCOPE=('arbitrary finite ordered ChildMap clear/take_first control-flow and exact directory/pending/suffix/exterior metadata under an exclusive scalar projection; '
    'u64 key/Identity specialization, owner/borrow success and ordered pop semantics supplied by checked Vec adapters, checked scalar detach update model; '
    'source algorithm unchanged after explicit signature/generic normalization with strict normalized-body erasure; '
    'no actual BTreeMap/RefCell/Context representation refinement, owning key/child memory, constructor/retirement/provider/Nyxus/Wasm/IC theorem')
# Populated standard-map callers at 8d3c8dbf/406c90a0/961067d6 capped;
# their unproved bodies are not imported by this component.
EXPECTED={
    'owner/proof.json':'vc_owner',
    'newly_enrolled_once/proof.json':'vc_newly_enrolled_once',
    'impl_Entries/try_borrow_mut/proof.json':'vc_try_borrow_mut',
    'impl_Entries/pop_first/proof.json':'vc_pop_first',
    'impl_Context/detach/proof.json':'vc_detach',
    'impl_ChildMap/take_first/proof.json':'vc_take_first',
    'impl_ChildMap/clear/proof.json':'vc_clear',
    'two_rows_and_exterior_witness/proof.json':'vc_two_rows_and_exterior_witness',
}

def expected_goals(suite):return {**EXPECTED,**({'negative_clear_count/proof.json':'vc_negative_clear_count'} if suite=='negative' else {})}

def require(ok,message):kani.require(ok,'ChildMap: '+message)
def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
def inputs(native=False):
    base=list(dict.fromkeys([SOURCE,ROOT/'cdk-rsx/ver1/crates/cdk-rsx-store/src/scope.rs',
        *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')],
        *[p for p in PROOFS.rglob('*') if p.is_file()],
        *[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]))
    if native:
        base += [ROOT/'tools/env.sh',ROOT/'cdk-rsx/ver1/tools/env.sh',ROOT/'cdk-rsx/ver1/.cargo/config.toml']
        base += [ROOT/'cdk-rsx'/n for n in kani.git(ROOT/'cdk-rsx','ls-files','ver1').splitlines() if n.endswith(('.rs','.toml','.lock'))]
    return list(dict.fromkeys(base))
def replace_once(source,old,new):
    require(source.count(old)==1,'source normalization anchor changed: '+old);return source.replace(old,new)
def selected(name):
    impl=complete_item(SOURCE.read_text(),'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>')
    original=complete_item(impl,'    pub fn '+name)
    start=original.index('{');body=original[start:]
    normalized=replace_once(body,'scope.cx.detach::<M>','scope.cx.detach')
    require(normalized.replace('scope.cx.detach','scope.cx.detach::<M>')==body,'non-reversible generic normalization')
    ret='Result<usize>' if name=='clear' else 'Result<Option<(u64,Detached)>>'
    arg=',limit:usize' if name=='clear' else ''
    return 'fn '+name+'(&mut self,scope:&mut Scope'+arg+')->'+ret+' '+normalized

def staged(suite):
    methods=[]
    for name in ('take_first','clear'):
        method=selected(name);raw=replace_once(method,'fn '+name+'(', 'fn '+name+'_source(')
        checked=method;attrs=(PROOFS/'creusot'/(name+'.attrs')).read_text()
        if name=='clear':
            anchor='        let mut count = 0;'
            ghost='        let original_rows=snapshot!(self.entries.rows@);\n        let original_parents=snapshot!(scope.cx.parents@);\n        let original_pending=snapshot!(scope.cx.pending@);\n'
            checked=replace_once(checked,anchor,ghost+anchor)
            inv='        #[invariant(count<=limit && count@<=original_rows.len())]\n        #[invariant(valid(*self,*scope))]\n        #[invariant(effect(*original_rows,*original_parents,*original_pending,*self,*scope,count@))]\n        #[variant(limit@-count@)]\n'
            checked=replace_once(checked,'        while count < limit {',inv+'        while count < limit {')
            checked=replace_once(checked,'            scope.cx.detach(parent, id)?;',
                '            proof_assert!(id==original_rows[count@].1);\n            scope.cx.detach(parent, id)?;\n            proof_assert!(valid(*self,*scope));\n            proof_assert!(effect(*original_rows,*original_parents,*original_pending,*self,*scope,count@+1));')
            if suite=='erasure':checked=replace_once(checked,'count += 1;','count += 2;')
        methods += ['#[trusted]\n'+raw,attrs+checked]
    header='#![allow(dead_code,unused_mut)]\n#![deny(creusot::contractless_external_function)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian scope");\nuse creusot_std::{prelude::*,logic::Seq};\ninclude!("projection.rs");\nimpl ChildMap {\n'
    extra=(PROOFS/'creusot/negative.rs').read_text() if suite=='negative' else ''
    files={'src/lib.rs':(header+'\n'.join(methods)+'\n}\n'+extra).encode(),'src/projection.rs':(PROOFS/'creusot/projection.rs').read_bytes()}
    files.update({n:(creusot.PROOF_DIR/n).read_bytes() for n in ('Cargo.toml','Cargo.lock','why3find.json')})
    return files

def env(output):
    e=dict(BASE_ENVIRONMENT);identity=creusot.TOOL.resolve().name
    e.update(PATH=str(creusot.TOOL/'bin')+':'+e['PATH'],CARGO_HOME=str(creusot.INSTALL/'cargo-home'),CARGO_TARGET_DIR=str(creusot.INSTALL/'targets'/identity),XDG_CACHE_HOME=str(creusot.INSTALL/'cache'/identity),XDG_CONFIG_HOME=str(creusot.INSTALL/'config'),TMPDIR=str(output/'temp'));return e

def commands():return [[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','--','--locked','--offline','--target',kani.PIN['target']],[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','--','--locked','--offline','--target',kani.PIN['target']]]

def verify_stage(output,suite):require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==data for n,data in staged(suite).items()),'canonical selected source differs')
def process(output,label,command,environment,cap):
    with (output/(label+'.stdout')).open('wb') as stdout,(output/(label+'.stderr')).open('wb') as stderr:
        child=subprocess.Popen(command,cwd=output,env=dict(environment),stdout=stdout,stderr=stderr,start_new_session=True)
        capped=False
        try:code=child.wait(timeout=cap)
        except subprocess.TimeoutExpired:
            capped=True
            for sig in (signal.SIGTERM,signal.SIGKILL):
                try:os.killpg(child.pid,sig)
                except ProcessLookupError:pass
                if sig==signal.SIGTERM:
                    try:child.wait(timeout=5)
                    except subprocess.TimeoutExpired:pass
            code=child.wait()
    record={'command':command,'cwd':str(output),'environment':dict(environment),'returncode':code,
            'capped':capped,'timeout_seconds':cap}
    (output/(label+'-process.json')).write_text(json.dumps(record,indent=2)+'\n')
    (output/(label+'.log')).write_bytes((output/(label+'.stdout')).read_bytes()+(output/(label+'.stderr')).read_bytes())
    kani.require(not capped,'ChildMap '+label+' exceeded its cap; unqualified output retained')
    return code


def process_record(output,label,command,cap,environment):
    record=json.loads((output/(label+'-process.json')).read_text())
    kani.require(type(record.get('returncode')) is int and record=={'command':command,'returncode':record['returncode'],
        'capped':False,'timeout_seconds':cap,'cwd':str(output),'environment':environment},'ChildMap process command/exit/settings changed')
    return record['returncode']



def inventory(output,suite,scratch=None):
    root=output/'verif/page_pool_creusot_rlib';printed=output/'goal-inventory'
    if scratch is not None:
        old=root;root=scratch/'translation';printed=scratch/'printed'
        for p in old.rglob('*'):
            if p.is_file() and p.suffix in ('.coma','.why','.mlw'):
                require(run_receipt.regular(p),'nonregular translation input');q=root/p.relative_to(old);q.parent.mkdir(parents=True,exist_ok=True);q.write_bytes(p.read_bytes())
    return creusot_report.goal_inventory(root,expected_goals(suite),creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=output,env=env(output),output_dir=printed,translation_root=root)

def run(suite):
    checkout=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);creusot.validate_source();tools=creusot.validate_binaries()
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed during tool authentication')
    output=kani.TEMP/('store-childmap-'+suite+'-'+uuid.uuid4().hex[:8]);output.mkdir();(output/'temp').mkdir()
    files=staged(suite)
    for n,data in files.items():p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    declaration={**checkout,'sources':before,'staged':{n:kani.sha(output/n) for n in files},'binaries':tools,'suite':suite,'commands':commands(),'environment':env(output),'cwd':str(output),'target':kani.PIN['target'],'scope':SCOPE}
    receipt=run_receipt.write(ROOT,output,declaration);print('CHILDMAP_RUN',suite,output,flush=True)
    code=process(output,'translate',commands()[0],env(output),180);receipt.verify();require(snapshot(paths)==before,'translation source drift');verify_stage(output,suite)
    if suite=='erasure':
        creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'ChildMap::clear');summary={'status':'EXPECTED_ERASURE_REJECTION','actual_exit':code}
    else:
        creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),());require(code==0,'translation failed')
        inv=inventory(output,suite);code=process(output,'prove',commands()[1],env(output),240);receipt.verify();require(snapshot(paths)==before,'proof input drift');verify_stage(output,suite);inv.verify()
        if suite=='positive':creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),());require(code==0,'proof failed');summary=creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',inv,expected_goals(suite))
        else:
            creusot.require_logical_rejection((output/'prove.log').read_text(),code,'vc_negative_clear_count');summary=creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',inv,expected_goals(suite),'negative_clear_count/proof.json')
    require(creusot.validate_binaries()==tools,'tool drift');seal=checkpoint_seal.capture(output,kind='store-childmap',qualification={'suite':suite,'actual_exit':code,'summary':summary});print('CHILDMAP_PASS',output,seal,json.dumps(summary),flush=True);return output,seal


def source_files():
    files=staged('positive');old=b'count += 1;';require(files['src/lib.rs'].count(old)==2,'source-control mutation changed')
    files['src/lib.rs']=files['src/lib.rs'].replace(old,b'count += 2;');return files

def source_control():
    checkout=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths)
    output=kani.TEMP/('store-childmap-source-'+uuid.uuid4().hex[:8]);output.mkdir();files=source_files()
    for n,data in files.items():p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    receipt=run_receipt.write(ROOT,output,{**checkout,'sources':before,'staged':{n:kani.sha(output/n) for n in files},'binaries':{},'suite':'source','control':'resealed raw and checked count increment mutation'})
    try:verify_stage(output,'positive')
    except RuntimeError as error:require(str(error)=='ChildMap: canonical selected source differs','wrong source rejection')
    else:raise RuntimeError('resealed noncanonical source admitted')
    receipt.verify();require(snapshot(paths)==before,'source-control input drift')
    seal=checkpoint_seal.capture(output,kind='store-childmap-source',qualification={'status':'EXPECTED_CANONICAL_SOURCE_REJECTION'})
    print('CHILDMAP_SOURCE_PASS',output,seal,flush=True);return output,seal

def audit(output,seal):
    output=Path(output).resolve();current=run_receipt.checkout(ROOT);metadata=json.loads((output/'inputs.json').read_text());suite=metadata['suite']
    tools={} if suite=='source' else creusot.validate_binaries()
    record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
    files=source_files() if suite=='source' else staged(suite)
    expected={**current,'sources':snapshot(inputs()),'staged':{n:hashlib.sha256(data).hexdigest() for n,data in files.items()},'binaries':tools,'suite':suite}
    if suite=='source':
        expected['control']='resealed raw and checked count increment mutation';require(record['kind']=='store-childmap-source','wrong source kind')
        require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==data for n,data in files.items()),'source mutation drift')
        try:verify_stage(output,'positive')
        except RuntimeError as error:require(str(error)=='ChildMap: canonical selected source differs','wrong source rejection')
        else:raise RuntimeError('source control admitted')
        qualification={'status':'EXPECTED_CANONICAL_SOURCE_REJECTION'}
    else:
        require(suite in ('positive','negative','erasure') and record['kind']=='store-childmap','unknown proof suite/kind')
        expected.update(commands=commands(),environment=env(output),cwd=str(output),target=kani.PIN['target'],scope=SCOPE)
        verify_stage(output,suite);code=process_record(output,'translate',commands()[0],180,env(output))
        if suite=='erasure':
            creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'ChildMap::clear');summary={'status':'EXPECTED_ERASURE_REJECTION','actual_exit':code}
        else:
            require(code==0,'translation exit drift');creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),())
            with tempfile.TemporaryDirectory(dir=kani.TEMP,prefix='childmap-audit-') as name:
                inv=inventory(output,suite,Path(name));code=process_record(output,'prove',commands()[1],240,env(output))
                if suite=='positive':
                    require(code==0,'proof exit drift');creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),());summary=creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',inv,expected_goals(suite))
                else:
                    creusot.require_logical_rejection((output/'prove.log').read_text(),code,'vc_negative_clear_count');summary=creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',inv,expected_goals(suite),'negative_clear_count/proof.json')
        qualification={'suite':suite,'actual_exit':code,'summary':summary}
    require(metadata==expected,'complete source/profile declaration drift');require(record['qualification']==qualification,'summary/scope drift')
    require(run_receipt.checkout(ROOT)==current and (suite=='source' or creusot.validate_binaries()==tools),'source/tools changed during audit')
    checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
    print('CHILDMAP_AUDIT_PASS',output,seal,flush=True);return qualification


NATIVE=PROOFS/'native'
NATIVE_CASES=[0,1,255]
NATIVE_SCOPE='finite native64 complete-SDK public ChildMap owning-key partial clear, take_first/reattachment, exact key Drop, retired-binding refusal and exterior sibling survival; ordinary source-known native test tags; no ABI/IC or arbitrary physical ownership theorem'
def native_staged():return stable_authority.native_sources(NATIVE)
def native_tools():
    compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
    return cargo,{'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
def native_commands(output,cargo):return [
    [str(cargo),'metadata','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--format-version','1'],
    [str(cargo),'build','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--target',kani.PIN['target'],'--bin','store-childmap-witness','--message-format=json']]
def native_artifact(output):
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines()]
    cases=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('manifest_path')==str(output/'project/Cargo.toml') and r['target']['name']=='store-childmap-witness' and r['target']['src_path']==str(output/'project/main.rs') and r['target']['kind']==['bin'] and r['profile']['test'] is False]
    require(len(cases)==1,'native artifact population drift');binary=Path(cases[0]['executable']);require(binary==output/'target'/kani.PIN['target']/'debug/store-childmap-witness','native artifact escaped owned target');return binary

def native_declaration(output,current,tools,environment,env_sources):
    files=native_staged();cargo=Path(tools['cargo']['path'])
    return {**current,'sources':snapshot(inputs(native=True)),'staged':{'project/'+n:hashlib.sha256(data).hexdigest() for n,data in files.items()},'binaries':tools,'suite':'native','scope':NATIVE_SCOPE,'commands':native_commands(output,cargo),'environment':environment,'environmentSources':env_sources,'cwd':str(output),'target':kani.PIN['target'],'cases':NATIVE_CASES,'helper_environment':BASE_ENVIRONMENT}
def verify_native_stage(output):require(all(run_receipt.regular(output/'project'/n) and (output/'project'/n).read_bytes()==data for n,data in native_staged().items()),'native canonical source relocation changed')
def native_case(output,index,value,binary,environment):
    code=process_record(output,'case-'+str(index),[str(binary),str(value)],30,environment)
    require(code==0 and (output/('case-'+str(index)+'.stdout')).read_text()=='STORE_CHILDMAP_NATIVE_OK\n' and not (output/('case-'+str(index)+'.stderr')).read_text(),'native owning ChildMap history failed')

def native_run():
    current=run_receipt.checkout(ROOT);paths=inputs(native=True);before=snapshot(paths);cargo,tools=native_tools()
    require(run_receipt.checkout(ROOT)==current,'native checkout changed during tool authentication')
    output=kani.TEMP/('store-childmap-native-'+uuid.uuid4().hex[:8]);output.mkdir();(output/'temp').mkdir()
    for n,data in native_staged().items():p=output/'project'/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    environment,env_sources=stable_authority.native_environment(output,Path(tools['compiler']['path']))
    receipt=run_receipt.write(ROOT,output,native_declaration(output,current,tools,environment,env_sources));print('CHILDMAP_NATIVE_RUN',output,flush=True)
    deps=None
    for label,command in zip(('metadata','build'),native_commands(output,cargo)):
        code=process(output,label,command,environment,180);require(code==0,'native '+label+' failed');receipt.verify();require(snapshot(paths)==before,'native input drift');verify_native_stage(output)
        if label=='metadata':deps=stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')
    binary=native_artifact(output)
    for index,value in enumerate(NATIVE_CASES):process(output,'case-'+str(index),[str(binary),str(value)],environment,30);native_case(output,index,value,binary,environment)
    require(native_tools()==(cargo,tools),'native tool drift');require(snapshot(paths)==before,'native source drift');receipt.verify()
    require(stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')==deps,'native dependency drift')
    (output/'dependencies.json').write_text(json.dumps(deps,indent=2)+'\n')
    external={**deps,**env_sources,tools['compiler']['path']:tools['compiler']['sha256'],str(cargo):tools['cargo']['sha256']}
    qualification={'cases':NATIVE_CASES,'build_exits':[0,0],'case_exits':[0,0,0]}
    seal=checkpoint_seal.capture(output,kind='store-childmap-native',qualification=qualification,external=external);print('CHILDMAP_NATIVE_PASS',output,seal,flush=True);return output,seal

def native_audit(output,seal):
    current=run_receipt.checkout(ROOT);cargo,tools=native_tools();record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
    environment,env_sources=stable_authority.native_environment(output,Path(tools['compiler']['path']))
    require(record['kind']=='store-childmap-native' and json.loads((output/'inputs.json').read_text())==native_declaration(output,current,tools,environment,env_sources),'native source/profile declaration drift')
    verify_native_stage(output)
    for label,command in zip(('metadata','build'),native_commands(output,cargo)):require(process_record(output,label,command,180,environment)==0,'native build exit drift')
    deps=stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')
    require(json.loads((output/'dependencies.json').read_text())==deps and record['external']=={**deps,**env_sources,tools['compiler']['path']:tools['compiler']['sha256'],str(cargo):tools['cargo']['sha256']},'native dependency closure drift')
    binary=native_artifact(output)
    for index,value in enumerate(NATIVE_CASES):native_case(output,index,value,binary,environment)
    require(record['qualification']=={'cases':NATIVE_CASES,'build_exits':[0,0],'case_exits':[0,0,0]},'native summary drift')
    require(run_receipt.checkout(ROOT)==current and native_tools()==(cargo,tools),'native source/tools changed during audit')
    checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools);print('CHILDMAP_NATIVE_AUDIT_PASS',output,seal,flush=True)


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('suite',choices=('all','positive','negative','erasure','source','native','audit'),nargs='?',default='all');parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
    with (kani.TEMP/'.store-childmap.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.suite=='audit':
            require(args.output is not None and args.seal_sha256 is not None,'audit needs output and original seal');
            if json.loads((args.output/'inputs.json').read_text()).get('suite')=='native':native_audit(args.output,args.seal_sha256)
            else:audit(args.output,args.seal_sha256)
            return
        outputs=[]
        for suite in ('positive','negative','erasure','source','native') if args.suite=='all' else (args.suite,):outputs.append(source_control() if suite=='source' else native_run() if suite=='native' else run(suite))
        print(json.dumps([{'output':str(p),'seal_sha256':v} for p,v in outputs],indent=2))
if __name__=='__main__':
    os.environ.clear();os.environ.update(BASE_ENVIRONMENT)
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,subprocess.TimeoutExpired,BlockingIOError,ValueError,KeyError) as error:print('ChildMap refused:',error,file=sys.stderr);sys.exit(1)
