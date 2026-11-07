#!/usr/bin/env python3
"""Source-specialized Minima virtual-to-physical byte mapping contracts."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, re, subprocess, sys, tempfile, tomllib, uuid
import creusot, creusot_report, checkpoint_seal, kani, kani_obligations, minima_owner, minima_wrappers, run_receipt
from provider_resource import complete_item

ROOT=kani.ROOT
SOURCE=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-engine-minima/src/storage.rs'
LIB=SOURCE.with_name('lib.rs')
PROOFS=ROOT/'verification/proofs/minima-mapping'
MANIFEST=Path(__file__).with_suffix('.toml')
SCOPE=('native64 little-endian; complete actual Minima HylixMemory len/read/write loops through an exclusive '
    'Authority/Image receiver projection, production65536-byte pages and arbitrary valid injective map; '
    'bounds expression normalized with separately checked actual-guard equivalence; '
    'success-proven abort extraction normalized to unwrap; actual checked slice Image copy laws; '
    'exact byte origins and physical exterior frame for a successful checked byte adapter; bounds refusals only; '
    'source-known Page descriptor and Global origin; arbitrary fallible provider read and abort effects remain open; '
    'no mutable Rc/RefCell/Drop refinement, page issuance, physical provider/retained/Wasm/IC or abort theorem')
EXPECTED={
    'impl_HylixMemory/len/proof.json':'vc_len',
    'impl_HylixMemory/read/proof.json':"vc_read'0",
    'impl_HylixMemory/write/proof.json':"vc_write'0",
    **{'image/impl_Image/'+name+'/proof.json':'vc_'+name for name in ('read','write')},
    **{'model/'+name+'/proof.json':'vc_'+name for name in ('chunk_geometry','write_step','whole_sequence','read_step')},
    'clients/noncontiguous_owner_rejoin/proof.json':'vc_noncontiguous_owner_rejoin',
    'impl_Clone_for_Page/clone/proof.json':'vc_clone_Page',
    'impl_Debug_for_Error/fmt/proof.json':'vc_fmt_Error',
}
CONTROLS={'origin':('assert!(out[1] == 12u8);','assert!(out[1] == 11u8);'),
          'frame':('assert!(physical[probe] == 0xa5u8);','assert!(physical[probe] == 0u8);')}

def norm(text): return kani_obligations.normalized(text)

GUARD_SUITES={'guard':{'actual_bounds_guard_matches_normalized_projection'},
              'guard-negative':{'negative_empty_endpoint_guard_is_rejected'}}

def register():
    for suite,names in GUARD_SUITES.items(): kani.EXPECTED_HARNESSES['minima-mapping-'+suite]=names
    kani.NEGATIVE_CONTROLS['minima-mapping-guard-negative']='NEGATIVE_CONTROL_MINIMA_MAPPING_EMPTY_ENDPOINT'

def manifest():
    data=tomllib.loads(MANIFEST.read_text())
    files={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.rglob('*') if p.is_file()}
    kani.require(set(data['files'])==set(files),'mapping authored input membership changed')
    for name,path in files.items():
        kani.require(kani.sha(path)==data['files'][name],'mapping authored input changed: '+name)
        text=path.read_text()
        kani.require(not re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',text),'unchecked mapping Kani premise')
        if path.suffix in ('.rs','.attrs'):
            kani.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b|\b(?:admit|conjure)\s*!?\s*\(',text),'unchecked mapping proof algorithm')
    declared={p.name+'::'+name for p in (PROOFS/'creusot').glob('*.rs') for name in re.findall(r'\bfn\s+(\w+)\s*\(',p.read_text())}
    kani.require(set(data['authored'])==declared,'mapping authored function inventory incomplete')
    for name,assertions in data['authored'].items():
        relative,function=name.split('::')
        found=kani_obligations.source_obligations(PROOFS/'creusot'/relative,function)
        kani.require([list(row.description) for row in found]==[list(norm('assertion failed: '+s)) for s in assertions],
            'mapping authored assertion inventory changed: '+name)
    kani.require(data['proofs']==EXPECTED,'mapping complete proof membership declaration changed')
    return data

def guard_staged():
    _,_,_,fragments=parts()
    declarations=[]
    for name,arg in (('read','out'),('write','bytes')):
        text=fragments['original_'+name]
        begin=text.index('if at')+3;end=text.index('\n        {',begin)
        expression=text[begin:end].replace(arg+'.len()','length').replace('self.len()','total')
        declarations.append('fn '+name+'_guard(at:u64,length:usize,total:u64)->bool { '+expression+' }')
    normalized='fn normalized_guard(at:u64,length:usize,total:u64)->bool { at > total || length as u64 > total-at }'
    return {'main.rs':('fn main(){}\n'+'\n'.join(declarations)+'\n'+normalized+'\ninclude!('+json.dumps(str(PROOFS/'kani/guards.rs'))+');\n').encode()}

def verify_guard_stage(output):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
        for name,data in guard_staged().items()),'mapping guard canonical source changed')

def guard_environment(output):
    base=kani.environment();env=dict(minima_wrappers.BASE_ENVIRONMENT)
    env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
    env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+minima_wrappers.BASE_ENVIRONMENT['PATH'],
        CARGO_HOME=str(kani.TEMP/'minima-mapping-kani-cargo-home'),RUSTFLAGS='--edition=2024 -A dead_code',TMPDIR=str(output/'temp'))
    return env

def guard_command(output,suite):
    argv=[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout','90s','--exact','--export-json',output/'result.json']
    for name in sorted(GUARD_SUITES[suite]):argv+=['--harness',name]
    return list(map(str,argv))

@minima_wrappers.controlled_helpers
def guard_run(suite):
    register();original=run_receipt.checkout(ROOT);data=manifest();paths=inputs();before=minima_wrappers.snapshot(paths)
    kani_obligations.required('minima-mapping-'+suite,GUARD_SUITES[suite],manifest=data)
    tools=kani.kani_install.capture(kani.TEMP);output=directory(suite);files=guard_staged()
    for name,content in files.items():(output/name).write_bytes(content)
    (output/'temp').mkdir();env=guard_environment(output);command=guard_command(output,suite)
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':tools,'guard':suite,'command':command,'environment':env,'cwd':str(output),
        'helper_environment':minima_wrappers.BASE_ENVIRONMENT,'scope':'exact source read/write checked_add/is_none_or guard equivalence for all native64 inputs'})
    print('MINIMA_MAPPING_GUARD_RUN',suite,output,flush=True)
    code=minima_wrappers.process(output,'run',command,env,120)
    receipt.verify();verify_guard_stage(output);kani.require(minima_wrappers.snapshot(paths)==before,'mapping guard source drift')
    report=json.loads((output/'result.json').read_text());summary=kani.validate_report(report,'minima-mapping-'+suite,code,manifest=data)
    if suite=='guard-negative':
        expected=kani_obligations.required('minima-mapping-'+suite,GUARD_SUITES[suite],manifest=data)
        target=[ob for rows in expected.values() for ob in rows if ob.category=='assertion']
        failed=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
        kani.require(len(target)==len(failed)==1 and kani_obligations.check_identity(failed[0])==target[0],'mapping guard failed away from designated semantic assertion')
    kani.kani_install.verify(tools,kani.TEMP)
    seal=checkpoint_seal.capture(output,kind='minima-mapping-guard',qualification={'suite':suite,'summary':summary,'actual_exit':code})
    print('MINIMA_MAPPING_GUARD_PASS',output,seal,json.dumps(summary),flush=True);return output,seal

def audit_guard(output,seal):
    register();data=manifest();output=Path(output).resolve();metadata=json.loads((output/'inputs.json').read_text())
    original=run_receipt.checkout(ROOT);tools=kani.kani_install.capture(kani.TEMP)
    record=checkpoint_seal.verify(output,seal,factory=original['factory'],sdk=original['sdk'],tools=tools)
    suite=metadata['guard'];kani.require(record['kind']=='minima-mapping-guard' and suite in GUARD_SUITES,'wrong mapping guard producer')
    kani.require(metadata['sources']==minima_wrappers.snapshot(inputs()) and metadata['command']==guard_command(output,suite)
        and metadata['environment']==guard_environment(output) and metadata['cwd']==str(output)
        and metadata['helper_environment']==minima_wrappers.BASE_ENVIRONMENT,'mapping guard declaration drift')
    verify_guard_stage(output)
    code=minima_wrappers.process_record(output,'run',guard_command(output,suite),120,guard_environment(output))
    summary=kani.validate_report(json.loads((output/'result.json').read_text()),'minima-mapping-'+suite,code,manifest=data)
    kani.require(record['qualification']=={'suite':suite,'summary':summary,'actual_exit':code},'mapping guard qualification drift')
    return {'output':str(output),'seal':seal,'suite':suite,'summary':summary}

def parts():
    source=SOURCE.read_text();library=LIB.read_text()
    original=complete_item(source,'unsafe impl<M: Memory> Memory for HylixMemory<M>')
    methods={name:complete_item(original,'fn '+name+'(') for name in ('len','read','write')}
    page=minima_owner.declaration(source,'struct Page {').replace('#[derive(Clone, Copy)]','#[derive(std::clone::Clone, Copy)]')
    constants=[line for line in library.splitlines() if line.startswith('pub const BLOCK_BYTES:')]
    kani.require(len(constants)==1,'Minima map geometry changed')
    lowered={}
    for name,text in methods.items():
        if name=='len':
            lowered[name]=text.replace('self.shared.root.inner.authority.borrow().linear','self.authority.linear')
            continue
        text=text.replace('let authority = self.shared.root.inner.authority.borrow();','let authority = &self.authority;')
        text=text.replace('let memory = self.shared.memory.borrow();','let memory = &self.memory;')
        text=text.replace('let mut memory = self.shared.memory.borrow_mut();','let memory = &mut self.memory;')
        arg='out' if name=='read' else 'bytes'
        old=('if at\n            .checked_add('+arg+'.len() as u64)\n'
             '            .is_none_or(|end| end > self.len())')
        kani.require(text.count(old)==1,'actual mapping guard changed')
        text=text.replace(old,'if at > self.len() || '+arg+'.len() as u64 > self.len()-at')
        if name=='write':
            old='.unwrap_or_else(|error| memory.abort(error))'
            kani.require(text.count(old)==1,'mapping abort extraction changed')
            text=text.replace(old,'.unwrap()')
        lowered[name]=text
    fragments={**{'original_'+k:v for k,v in methods.items()},**{'projected_'+k:v for k,v in lowered.items()},'page':page,'constant':constants[0]}
    return page,constants[0],lowered,fragments

def read_body(text):
    text=text.replace('let memory = &self.memory;', '''let memory = &self.memory;
        let start = snapshot!(at@);
        let total = snapshot!(out@.len());
        let initial_out = snapshot!(out);''')
    text=text.replace('while !out.is_empty() {','''#[invariant(out@.len() <= *total)]
        #[invariant(at@ + out@.len() == *start + *total)]
        #[invariant(at@ <= authority.linear@.len()*BLOCK_BYTES@)]
        #[invariant(*start <= at@ && at@-*start <= (^*initial_out)@.len())]
        #[invariant(forall<i> 0 <= i && i < at@-*start ==> (^*initial_out)@[i] == memory.bytes@[model::origin(authority.linear@,*start+i)])]
        #[invariant((^*initial_out)@.subsequence(at@-*start,(^*initial_out)@.len()) == (^out)@)]
        #[variant(out@.len())]
        while !out.is_empty() {''')
    anchor='memory.read(page.physical * BLOCK_BYTES + offset, &mut out[..len])?;'
    text=text.replace('        #[invariant(out@.len() <= *total)]','''        proof_assert!({model::whole_sequence((^*initial_out)@);(^*initial_out)@.subsequence(0,(^*initial_out)@.len()) == (^*initial_out)@});
        #[invariant(out@.len() <= *total)]''')
    text=text.replace(anchor,'''proof_assert!({model::chunk_geometry(authority.linear@,memory.bytes@.len(),at@,len@);true});
            let previous = snapshot!(out);
            '''+anchor)
    text=text.replace('out = &mut out[len..];','''out = &mut out[len..];
            proof_assert!(forall<i> 0 <= i && i < len@ ==> (^*previous)@[i] == memory.bytes@[model::origin(authority.linear@,at@+i)]);
            proof_assert!({model::read_step((^*initial_out)@,(^*previous)@,(^out)@,at@-*start,len@,memory.bytes@,authority.linear@,*start);
                at@-*start+len@ <= (^*initial_out)@.len()
                && (forall<i> 0 <= i && i < at@-*start+len@ ==> (^*initial_out)@[i] == memory.bytes@[model::origin(authority.linear@,*start+i)])
                && (^*initial_out)@.subsequence(at@-*start+len@,(^*initial_out)@.len()) == (^out)@});''')
    return text

def write_body(text):
    text=text.replace('let memory = &mut self.memory;', '''let memory = &mut self.memory;
        let start = snapshot!(at@);
        let payload = snapshot!(bytes@);
        let before = snapshot!(memory.bytes@);
        let owner = snapshot!(memory.bytes);''')
    text=text.replace('while !bytes.is_empty() {','''#[invariant(at@ + bytes@.len() == *start + payload.len())]
        #[invariant(*start <= at@ && at@ <= authority.linear@.len()*BLOCK_BYTES@)]
        #[invariant(bytes@ == (*payload).subsequence(at@-*start,payload.len()))]
        #[invariant(model::valid(authority.linear@,memory.bytes@.len()))]
        #[invariant(model::written(*before,memory.bytes@,authority.linear@,*start,*payload,at@-*start))]
        #[invariant(^memory.bytes == ^*owner)]
        #[variant(bytes@.len())]
        while !bytes.is_empty() {''')
    anchor='memory\n                .write(page.physical * BLOCK_BYTES + offset, &bytes[..len])\n                .unwrap();'
    kani.require(text.count(anchor)==1,'mapping write step changed')
    text=text.replace(anchor,'''proof_assert!({model::chunk_geometry(authority.linear@,memory.bytes@.len(),at@,len@);true});
            let middle = snapshot!(memory.bytes@);
            '''+anchor+'''
            proof_assert!({model::write_step(*before,*middle,memory.bytes@,authority.linear@,*start,*payload,at@-*start,len@);
                model::written(*before,memory.bytes@,authority.linear@,*start,*payload,at@-*start+len@)});''')
    return text

def staged(suite):
    page,constant,methods,_=parts()
    files={}
    source=('#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian scope");\n'
        'use creusot_std::{prelude::*,logic::Seq};\n#[trusted] #[constant(eval)]\n'+constant+'\n'+page+
        '\n#[derive(Debug)] enum Error {Bounds}\ntype Result<T>=core::result::Result<T,Error>;\n'
        'struct Authority {linear:Vec<Page>}\nstruct HylixMemory<\'a>{authority:Authority,memory:Image<\'a>}\n'
        'mod model;mod image;mod clients;use image::Image;\nimpl HylixMemory<\'_>{\n')
    for name,text in methods.items():
        raw=text.replace('fn '+name+'(', 'fn '+name+'_source(',1)
        checked=(read_body(text) if name=='read' else write_body(text) if name=='write' else text)
        attrs=('#[erasure(Self::len_source)]\n#[requires(self.authority.linear@.len()*BLOCK_BYTES@ <= u64::MAX@)]\n'
            '#[ensures(result@ == self.authority.linear@.len()*BLOCK_BYTES@)]\n' if name=='len'
            else (PROOFS/'creusot'/(name+'.attrs')).read_text())
        if suite=='erasure' and name=='write': checked=checked.replace('page.physical * BLOCK_BYTES + offset','page.physical * BLOCK_BYTES',1)
        source+='#[trusted]\n'+raw+'\n'+attrs+checked+'\n'
    source+='}\n'
    files['src/lib.rs']=source.encode()
    for name in ('model.rs','image.rs','clients.rs'):
        text=(PROOFS/'creusot'/name).read_text()
        if suite in CONTROLS and name=='clients.rs':
            old,new=CONTROLS[suite];kani.require(text.count(old)==1,'mapping negative anchor changed');text=text.replace(old,new)
        files['src/'+name]=text.encode()
    files.update({name:(PROOFS/'creusot'/name).read_bytes() for name in ('Cargo.toml','Cargo.lock','why3find.json')})
    return files

def verify_stage(output,suite):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
        for name,data in staged(suite).items()),'Minima mapping canonical source changed')

def directory(suite):
    path=kani.TEMP/('minima-mapping-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+suite+'-'+uuid.uuid4().hex[:8])
    path.mkdir();return path

def inputs():
    paths=[SOURCE,LIB,Path(__file__),MANIFEST,Path(minima_wrappers.__file__),Path(minima_owner.__file__),
        *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],
        *[p for p in PROOFS.rglob('*') if p.is_file()]]
    return list(dict.fromkeys(paths))

def environment(output):return minima_wrappers.directory_environment(output)
def commands():return minima_wrappers.directory_commands()

def inventory(output,scratch=None):
    root=output/'verif/minima_bytes_creusot_rlib';printed=output/'goal-inventory'
    if scratch is not None:
        original=root;root=Path(scratch)/'translation';printed=Path(scratch)/'printed'
        for source in original.rglob('*'):
            if source.is_file() and source.suffix in ('.coma','.why','.mlw'):
                kani.require(run_receipt.regular(source),'nonregular mapping translation')
                target=root/source.relative_to(original);target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(source.read_bytes())
    return creusot_report.goal_inventory(root,EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],
        config=creusot.TOOL/'creusot_why3.conf',cwd=output,env=environment(output),output_dir=printed,translation_root=root)

def validate(output,suite,code,goals):
    root=output/'verif/minima_bytes_creusot_rlib';log=(output/'prove.log').read_text()
    if suite in CONTROLS:
        creusot.require_logical_rejection(log,code,'vc_noncontiguous_owner_rejoin')
        return creusot_report.validate_negative_directory(root,goals,EXPECTED,'clients/noncontiguous_owner_rejoin/proof.json')
    creusot.require_no_fatal_diagnostics(log,());kani.require(code==0,'mapping proof failed')
    return creusot_report.validate_directory(root,goals,EXPECTED)

@minima_wrappers.controlled_helpers
def run(suite,bridge=None):
    if bridge is None:bridge=guard_run('guard')
    producer=audit_guard(*bridge);kani.require(producer['suite']=='guard','mapping consumer requires positive guard producer')
    original=run_receipt.checkout(ROOT);manifest();paths=inputs();before=minima_wrappers.snapshot(paths)
    creusot.validate_source();tools=creusot.validate_binaries();output=directory(suite)
    for name,data in staged(suite).items():
        path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    (output/'temp').mkdir();env=environment(output);cmds=commands()
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in staged(suite)},
        'scope':SCOPE,'suite':suite,'binaries':tools,'sourceFragments':{name:hashlib.sha256(text.encode()).hexdigest() for name,text in parts()[3].items()},
        'commands':cmds,'environment':env,'helper_environment':minima_wrappers.BASE_ENVIRONMENT,'cwd':str(output),'target':kani.PIN['target'],
        'guardProducer':producer})
    print('MINIMA_MAPPING_RUN',suite,output,flush=True)
    code=minima_wrappers.process(output,'translate',cmds[0],env,180)
    receipt.verify();verify_stage(output,suite);kani.require(minima_wrappers.snapshot(paths)==before,'mapping source drift')
    if suite=='erasure':
        creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'HylixMemory::write')
        summary={'status':'EXPECTED_ERASURE_REJECTION','actual_exit':code}
    else:
        creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),());kani.require(code==0,'mapping translation failed')
        goals=inventory(output);code=minima_wrappers.process(output,'prove',cmds[1],env,240)
        receipt.verify();verify_stage(output,suite);goals.verify();kani.require(minima_wrappers.snapshot(paths)==before,'mapping source drift')
        summary=validate(output,suite,code,goals)
    kani.require(creusot.validate_binaries()==tools,'mapping tool drift')
    kani.require(audit_guard(*bridge)==producer,'mapping guard producer drift')
    seal=checkpoint_seal.capture(output,kind='minima-mapping',qualification={'suite':suite,'summary':summary,'actual_exit':code})
    print('MINIMA_MAPPING_PASS',output,seal,json.dumps(summary),flush=True);return output,seal

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('positive','origin','frame','erasure','stage','guard','guard-negative','all'))
    options=parser.parse_args(argv)
    if options.action=='stage':
        output=directory('stage')
        for name,data in staged('positive').items():
            path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
        print(output);return
    lease=kani.TEMP/'.minima-mapping.lock'
    with lease.open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if options.action=='all':
            bridge=guard_run('guard');guard_run('guard-negative')
            for suite in ('positive','origin','frame','erasure'):run(suite,bridge)
        elif options.action in GUARD_SUITES:guard_run(options.action)
        else:run(options.action)

if __name__=='__main__':
    try:main()
    except (RuntimeError,OSError,subprocess.CalledProcessError) as error:print(error,file=sys.stderr);sys.exit(1)
