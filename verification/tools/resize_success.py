#!/usr/bin/env python3
"""N7 strict frontend/resource checkpoint; never assume a whole Heap algorithm."""
from pathlib import Path
import argparse,datetime,fcntl,json,re,subprocess,sys,uuid
import creusot,creusot_report,run_receipt,provider_resource,native_witness
ROOT=creusot.ROOT
PROOF=ROOT/'verification/proofs/allocator/creusot/resize_success.rs'
SDK=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
FIXTURE=ROOT/'verification/proofs/allocator/shared/resize_source.rs'
NATIVE=ROOT/'verification/proofs/allocator/native/resize_success.rs'
EXPECTED={name+'/proof.json':'vc_'+name for name in ('run_geometry_proof','retire','geometry_owning_witness','copy_owning_witness','retirement_owning_witness')}
EXPECTED.update({
 'impl_ResizeSource/allocate_pages_proof/proof.json':'vc_allocate_pages_proof',
 'impl_ResizeSource/release_pages_proof/proof.json':'vc_release_pages_proof',
 **{'impl_AllocatorHeap/'+name+'_proof/proof.json':'vc_'+name+'_proof' for name in ('allocate','release','resize')},
})

def stage(output):
    source=SDK.read_text();proof=PROOF.read_text()
    creusot.require(re.findall(r'#\[trusted\]\s*fn (\w+)',proof)==['layout_size','layout_align'], 'Unexpected trusted model')
    creusot.require(proof.count('#[trusted]')==4 and 'Ghost::conjure' not in proof and not re.search(r'\b(?:assume|admit)\s*!?\(',proof),'Unexpected assumption')
    target=provider_resource.complete_item(source,'fn run_geometry(')
    creusot.require(creusot.function_body(target,'run_geometry')==creusot.function_body(proof,'run_geometry_proof'),'Geometry source mismatch')
    creusot.require(creusot.function_body(proof,'copy_bytes')=='{\n    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }\n}','Copy primitive body changed')
    allocate=provider_resource.complete_item(source,'pub unsafe fn allocate(')
    release=provider_resource.complete_item(source,'pub unsafe fn release(')
    resize=provider_resource.complete_item(source,'pub unsafe fn resize_layout(')
    a=allocate.index('            let Some((count, alignment)) = run_geometry(layout) else {')
    direct_allocate=allocate[a:allocate.rindex('        }\n    }')]
    a=release.index('            let (count, _) = run_geometry(layout).expect(')
    direct_release=release[a:release.rindex('        }\n    }')]
    a=resize.index('        let result = unsafe { self.allocate(source, new, priority) };')
    move=resize[a:resize.rindex('    }')]
    trait=provider_resource.complete_item(source,'pub unsafe trait PageSource')
    fixture=FIXTURE.read_text()
    marker='#[creusot_std::prelude::trusted]'
    staged_fixture=re.sub(r'(?m)^(    )((?:unsafe )?fn )',lambda m:m[1]+marker+'\n'+m[1]+m[2],fixture)
    creusot.require(re.sub(r'(?m)^    #\[creusot_std::prelude::trusted\]\n','',staged_fixture)==fixture,'Fixture source changed')
    (output/'src').mkdir();(output/'src/resize_success.rs').write_text(proof)
    page=next(line for line in source.splitlines() if line.startswith('pub const PAGE:'))
    root='#![allow(dead_code,unexpected_cfgs)]\n#![deny(creusot::contractless_external_function)]\nuse creusot_std::prelude::*;\nuse core::{alloc::Layout,ptr::{self,NonNull}};\n#[trusted]\n#[constant(eval)]\n'+page+'\n#[trusted]\n'+target+'\n'+trait+'\n'+staged_fixture
    constants=[]
    for name in ('MIN_BLOCK','ORDERS','CLASSES','CELLS','TREE_BITS','TREE_WORDS','SLAB_RESERVED'):
        matches=re.findall(r'(?m)^const '+name+r':[^;]+;',source)
        creusot.require(len(matches)==1,'Heap constant changed: '+name)
        constants.append('#[trusted]\n#[constant(eval)]\n'+matches[0])
    types=[provider_resource.complete_item(source,signature) for signature in (
        '#[repr(C)]\nstruct PageHeader', '#[repr(C, align(16))]\nstruct Slab', 'pub struct AllocatorHeap<')]
    heap = types[-1]
    types[-1] = heap.replace('    partial:', '    partial_heads:')
    creusot.require(types[-1].replace('    partial_heads:', '    partial:') == heap, 'Receiver alpha-renaming changed representation')
    root+='\n'+'\n'.join(constants+types)+'\n#[repr(transparent)]\nstruct WritePriority(pub u8);\ntype DirectPath=AllocatorHeap<2,1>;\nimpl DirectPath {\n' 
    root+='#[trusted]\nunsafe fn allocate(&mut self, source: &mut ResizeSource, layout: Layout, priority: WritePriority) -> *mut u8 {\n'+direct_allocate+'}\n'
    root+='#[trusted]\nunsafe fn release(&mut self, source: &mut ResizeSource, pointer: *mut u8, layout: Layout) {\n'+direct_release+'}\n'
    root+='#[trusted]\nunsafe fn resize(&mut self, source: &mut ResizeSource, pointer: *mut u8, old: Layout, new: Layout, priority: WritePriority) -> *mut u8 {\n'+move+'}\n}\n'
    root+='#[path="resize_success.rs"] mod resize;\n'
    (output/'src/lib.rs').write_text(root)
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):(output/name).write_bytes((creusot.PROOF_DIR/name).read_bytes())
    return {str(p.relative_to(output)):creusot.sha(p) for p in output.rglob('*') if p.is_file()}

def run(translate):
    creusot.validate_source();binaries=creusot.validate_binaries()
    paths=[PROOF,SDK,FIXTURE,Path(__file__),Path(creusot.__file__),Path(creusot.__file__).with_suffix('.toml'),Path(creusot.__file__).with_suffix('.nix'),Path(creusot_report.__file__),Path(run_receipt.__file__),Path(provider_resource.__file__),*creusot.FRONTEND_PATCHES,*[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]
    before={str(p.relative_to(ROOT)):creusot.sha(p) for p in paths}
    out=creusot.TEMP/('resize-success-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8]);out.mkdir();staged=stage(out)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'binaries':binaries,'scope':'Layout/copy/linear retirement frontend checkpoint; no Heap resize theorem'})
    def verify():
        receipt.verify();creusot.require(before=={str(p.relative_to(ROOT)):creusot.sha(p) for p in paths},'Source changed');creusot.require(binaries==creusot.validate_binaries(),'Tool changed')
    env=creusot.environment(out);cmd=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','-j','4','--','--locked','--offline']
    print('Resize checkpoint:',out,flush=True)
    with (out/'run.log').open('w') as log:r=subprocess.run(cmd,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT)
    verify();creusot.require_no_fatal_diagnostics((out/'run.log').read_text(),());creusot.require(r.returncode==0,'Strict translation failed: '+str(out/'run.log'))
    root=out/'verif/page_pool_creusot_rlib/resize';inventory=creusot_report.goal_inventory(root,EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=out,env=env,output_dir=out/'goal-inventory',translation_root=out/'verif/page_pool_creusot_rlib',original_source_goals={
        'impl_PageSource_for_ResizeSource/allocate_pages__refines.coma': ('refines',),
        'impl_PageSource_for_ResizeSource/release_pages__refines.coma': ('refines',)})
    verify()
    if translate:print('TRANSLATION_ONLY',len(inventory.goals));return
    cmd=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','8','resize','--','--locked','--offline']
    with (out/'run.log').open('a') as log:r=subprocess.run(cmd,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT)
    verify();inventory.verify();creusot.require_no_fatal_diagnostics((out/'run.log').read_text(),());creusot.require(r.returncode==0,'Proof failed: '+str(out/'run.log'))
    print(json.dumps(creusot_report.validate_directory(root,inventory,expected=EXPECTED)))

def native():
    checkout=run_receipt.checkout(ROOT)
    paths=tuple(dict.fromkeys([NATIVE,FIXTURE,SDK,SDK.with_name('allocation.rs'),Path(__file__),Path(creusot.__file__),Path(run_receipt.__file__),*native_witness.INPUTS]))
    before=native_witness.snapshot(paths)
    output=creusot.TEMP/('resize-native-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8])
    ticket=native_witness.qualify(output,((NATIVE,'RESIZE_SUCCESS_NATIVE_OK'),),paths,before)
    creusot.require(checkout==run_receipt.checkout(ROOT),'Native checkout changed')
    native_witness.verify(ticket,((NATIVE,'RESIZE_SUCCESS_NATIVE_OK'),),paths,before)
    print('NATIVE_PASS',output)

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--translate-only',action='store_true');parser.add_argument('--native',action='store_true');args=parser.parse_args()
    with (creusot.TEMP/'.resize-success.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.native:native()
        else:run(args.translate_only)
