#!/usr/bin/env python3
"""N7 strict frontend/resource checkpoint; never assume a whole Heap algorithm."""
from pathlib import Path
import argparse,datetime,fcntl,json,re,subprocess,sys,uuid
import creusot,creusot_report,run_receipt,provider_resource
ROOT=creusot.ROOT
PROOF=ROOT/'verification/proofs/allocator/creusot/resize_success.rs'
SDK=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
EXPECTED={name+'/proof.json':'vc_'+name for name in ('run_geometry_proof','retire','geometry_owning_witness','copy_owning_witness','retirement_owning_witness')}

def stage(output):
    source=SDK.read_text();proof=PROOF.read_text()
    creusot.require(re.findall(r'#\[trusted\]\s*fn (\w+)',proof)==['layout_size','layout_align'], 'Unexpected trusted model')
    creusot.require(proof.count('#[trusted]')==3 and 'Ghost::conjure' not in proof and not re.search(r'\b(?:assume|admit)\s*!?\(',proof),'Unexpected assumption')
    target=provider_resource.complete_item(source,'fn run_geometry(')
    creusot.require(creusot.function_body(target,'run_geometry')==creusot.function_body(proof,'run_geometry_proof'),'Geometry source mismatch')
    creusot.require(creusot.function_body(proof,'copy_bytes')=='{\n    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }\n}','Copy primitive body changed')
    (output/'src').mkdir();(output/'src/resize_success.rs').write_text(proof)
    page=next(line for line in source.splitlines() if line.startswith('pub const PAGE:'))
    (output/'src/lib.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n#![deny(creusot::contractless_external_function)]\nuse creusot_std::prelude::*;\nuse core::alloc::Layout;\n#[trusted]\n#[constant(eval)]\n'+page+'\n#[trusted]\n'+target+'\n#[path="resize_success.rs"] mod resize;\n')
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):(output/name).write_bytes((creusot.PROOF_DIR/name).read_bytes())
    return {str(p.relative_to(output)):creusot.sha(p) for p in output.rglob('*') if p.is_file()}

def run(translate):
    creusot.validate_source();binaries=creusot.validate_binaries()
    paths=[PROOF,SDK,Path(__file__),Path(creusot.__file__),Path(creusot.__file__).with_suffix('.toml'),Path(creusot.__file__).with_suffix('.nix'),Path(creusot_report.__file__),Path(run_receipt.__file__),Path(provider_resource.__file__),*creusot.FRONTEND_PATCHES,*[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]
    before={str(p.relative_to(ROOT)):creusot.sha(p) for p in paths}
    out=creusot.TEMP/('resize-success-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8]);out.mkdir();staged=stage(out)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'binaries':binaries,'scope':'Layout/copy/linear retirement frontend checkpoint; no Heap resize theorem'})
    def verify():
        receipt.verify();creusot.require(before=={str(p.relative_to(ROOT)):creusot.sha(p) for p in paths},'Source changed');creusot.require(binaries==creusot.validate_binaries(),'Tool changed')
    env=creusot.environment(out);cmd=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','-j','4','--','--locked','--offline']
    print('Resize checkpoint:',out,flush=True)
    with (out/'run.log').open('w') as log:r=subprocess.run(cmd,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT)
    verify();creusot.require_no_fatal_diagnostics((out/'run.log').read_text(),());creusot.require(r.returncode==0,'Strict translation failed: '+str(out/'run.log'))
    root=out/'verif/page_pool_creusot_rlib/resize';inventory=creusot_report.goal_inventory(root,EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=out,env=env,output_dir=out/'goal-inventory',translation_root=out/'verif/page_pool_creusot_rlib')
    verify()
    if translate:print('TRANSLATION_ONLY',len(inventory.goals));return
    cmd=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','8','resize','--','--locked','--offline']
    with (out/'run.log').open('a') as log:r=subprocess.run(cmd,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT)
    verify();inventory.verify();creusot.require_no_fatal_diagnostics((out/'run.log').read_text(),());creusot.require(r.returncode==0,'Proof failed: '+str(out/'run.log'))
    print(json.dumps(creusot_report.validate_directory(root,inventory,expected=EXPECTED)))

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--translate-only',action='store_true');args=parser.parse_args()
    with (creusot.TEMP/'.resize-success.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB);run(args.translate_only)
