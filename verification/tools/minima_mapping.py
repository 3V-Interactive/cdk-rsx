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
    'exact byte origins and physical exterior frame; source-known Page descriptor and Global origin; '
    'no mutable Rc/RefCell/Drop refinement, page issuance, physical provider/retained/Wasm/IC or abort theorem')
EXPECTED={
    **{'impl_HylixMemory/'+name+'/proof.json':'vc_'+name for name in ('len','read','write')},
    **{'image/impl_Image/'+name+'/proof.json':'vc_'+name for name in ('read','write')},
    **{'model/'+name+'/proof.json':'vc_'+name for name in ('chunk_geometry','write_step')},
    'clients/noncontiguous_owner_rejoin/proof.json':'vc_noncontiguous_owner_rejoin',
    'impl_Clone_for_Page/clone/proof.json':'vc_clone_Page',
}
CONTROLS={'origin':('assert!(out[1] == 12u8);','assert!(out[1] == 11u8);'),
          'frame':('assert!(physical[probe] == 0xa5u8);','assert!(physical[probe] == 0u8);')}

def norm(text): return kani_obligations.normalized(text)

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
        #[invariant(forall<i> 0 <= i && i < at@-*start ==> (^*initial_out)@[i] == memory.bytes@[model::origin(authority.linear@,*start+i)])]
        #[invariant((^*initial_out)@.subsequence(at@-*start,*total) == (^out)@)]
        #[variant(out@.len())]
        while !out.is_empty() {''')
    anchor='memory.read(page.physical * BLOCK_BYTES + offset, &mut out[..len])?;'
    text=text.replace(anchor,'''proof_assert!({model::chunk_geometry(authority.linear@,memory.bytes@.len(),at@,len@);true});
            '''+anchor)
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
            proof_assert!({model::write_step(*before,*middle,memory.bytes@,authority.linear@,*start,*payload,at@-*start,len@);true});''')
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
def run(suite):
    original=run_receipt.checkout(ROOT);paths=inputs();before=minima_wrappers.snapshot(paths)
    creusot.validate_source();tools=creusot.validate_binaries();output=directory(suite)
    for name,data in staged(suite).items():
        path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    (output/'temp').mkdir();env=environment(output);cmds=commands()
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in staged(suite)},
        'scope':SCOPE,'suite':suite,'binaries':tools,'sourceFragments':{name:hashlib.sha256(text.encode()).hexdigest() for name,text in parts()[3].items()},
        'commands':cmds,'environment':env,'helper_environment':minima_wrappers.BASE_ENVIRONMENT,'cwd':str(output),'target':kani.PIN['target']})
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
    seal=checkpoint_seal.capture(output,kind='minima-mapping',qualification={'suite':suite,'summary':summary,'actual_exit':code})
    print('MINIMA_MAPPING_PASS',output,seal,json.dumps(summary),flush=True);return output,seal

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('positive','origin','frame','erasure','stage'))
    options=parser.parse_args(argv)
    if options.action=='stage':
        output=directory('stage')
        for name,data in staged('positive').items():
            path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
        print(output);return
    lease=kani.TEMP/'.minima-mapping.lock'
    with lease.open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);run(options.action)

if __name__=='__main__':
    try:main()
    except (RuntimeError,OSError,subprocess.CalledProcessError) as error:print(error,file=sys.stderr);sys.exit(1)
