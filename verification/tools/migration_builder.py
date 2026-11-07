#!/usr/bin/env python3
"""Actual recursive counted builder under explicit typed stream/storage laws."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import run_receipt
import tree_migration
from provider_resource import complete_item

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/migration-builder'
PRODUCT=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/map_build.rs'
MAP=PRODUCT.with_name('map.rs')
SCOPE=('native64; actual recursive target build under reversible explicit successful Storage/Next/fanout/u64-row specialization; '
       'source-linked actual child_sizes including bounds via explicit std pow/div_ceil laws; '
       'conditional partial correctness: exact typed stream consumption and target sequence under allocation/frame/fuel laws; '
       'Next callback cannot interfere with the exclusively threaded Storage; pinned std iteration termination is not proved; '
       'no physical owner, actual codec/Arena/Drain interleaved-reuse, Wasm or IC theorem')
EXPECTED={name+'/proof.json':'vc_'+goal for name,goal in (
    ('model/impl_Node/leaf','leaf'),('model/interleave','interleave_S'),('model/sum','sum'),
    ('model/sum_step','sum_step'),('model/sum_positive','sum_positive'),('model/sum_nonnegative','sum_nonnegative'),
    ('model/sum_append','sum_append'),('model/sum_prefix','sum_prefix'),('model/node_frame','node_frame_S'),
    ('model/interleave_frame','interleave_frame_S'),('model/append_branch','append_branch_S'),('model/sequence_join','sequence_join_T'),
    ('proof/checked_bounds','checked_bounds'),('proof/power_geometry','power_geometry'),('proof/checked_sizes','checked_sizes'),
    ('proof/joined_distribution','joined_distribution'),('proof/uniform_sum','uniform_sum'),('proof/distribution_sum','distribution_sum'),
    ('proof/checked_build',"checked_build_S'0"))}

def source_items():
    kani.require(kani.sha(PRODUCT)=='a3cab6b8dbc80581a178b05c2b583cef3e9374765490a1bc9de8344c73b81783'
        and kani.sha(MAP)=='2df5dfee95d8ab406b762f5feeda7ef1ca10a9d0499bb93f056dfe1fc2173d94','Builder source changed')
    source=PRODUCT.read_text()
    return {name:complete_item(source,'fn '+name+('(' if name!='build' else '<'))
        for name in ('bounds','child_sizes','build')}|{'leaf':complete_item(MAP.read_text(),'fn leaf(')}

def specialized_build():
    original=source_items()['build']
    signature=original[:original.index('{')]
    selected='fn build_source<S:Storage,N:Next>(fanout:usize,height:usize,count:u64,root:bool,next:&mut N,storage:&mut S)->u64 '+original[original.index('{'):]
    substitutions=[('Block::NULL','0u64'),('child_sizes(Map::<K, V>::CAPACITY + 1, height, count, root)','child_sizes_source(fanout,height,count,root)'),
        ('next()','next.take()'),('build::<K, V>(height - 1, size, false, next)','build_source(fanout,height - 1,size,false,next,storage)'),
        ('must(with_storage(|storage| {\n        Map::<K, V>::allocate_node(storage, &node)\n    }))','storage.allocate_node(&node)')]
    for old,new in substitutions:
        kani.require(old in selected,'Builder specialization anchor changed')
        selected=selected.replace(old,new)
    restored=selected
    for old,new in reversed(substitutions):restored=restored.replace(new,old)
    restored=signature+restored[restored.index('{'):]
    kani.require(restored==original,'Builder specialization not reversible')
    return selected

def annotated_build():
    source=specialized_build()
    body=source[source.index('{')+1:source.rindex('}')]
    body=body.replace('child_sizes_source(','checked_sizes(').replace('build_source(','checked_build(')
    body='\n    let input=snapshot!(next.contents());\n    let before_storage=snapshot!(*storage);\n'+body
    body=body.replace('        for _ in 0..count {','''        #[invariant(next.valid() && storage.valid())]
        #[invariant(*storage==*before_storage)]
        #[invariant(node.children@.len()==0 && node.entries@.len()==produced.len())]
        #[invariant(node.entries@==input.subsequence(0,produced.len()))]
        #[invariant(next.contents()==input.subsequence(produced.len(),input.len()))]
        for _ in 0..count {''')
    body=body.replace('            node.entries.push(next.take());','''            let done=snapshot!(node.entries@.len());
            node.entries.push(next.take());
            proof_assert!({sequence_join(*input,*done,1);node.entries@.ext_eq(input.subsequence(0,*done+1))});''',1)
    body=body.replace('        for (index, size) in sizes.into_iter().enumerate() {','''        let all=snapshot!(sizes@);
        proof_assert!({distribution_sum(*all,count@);sum(*all)+all.len()-1==count@});
        #[invariant(next.valid() && storage.valid() && valid_node(node,*storage))]
        #[invariant(produced.len()<=all.len())]
        #[invariant(node.children@.len()==produced.len())]
        #[invariant(node.entries@.len()==if produced.len()==0 {0} else {produced.len()-1})]
        #[invariant(node_sequence(node,*storage)==input.subsequence(0,sum(all.subsequence(0,produced.len()))+(if produced.len()==0{0}else{produced.len()-1})))]
        #[invariant(next.contents()==input.subsequence(sum(all.subsequence(0,produced.len()))+(if produced.len()==0{0}else{produced.len()-1}),input.len()))]
        #[invariant(storage.fuel()>=before_storage.fuel()-sum(all.subsequence(0,produced.len())))]
        #[invariant(forall<id:u64> before_storage.live(id) ==> storage.live(id) && storage.sequence(id)==before_storage.sequence(id))]
        for (index, size) in sizes.into_iter().enumerate() {
            let old_node=snapshot!(node);
            let current_storage=snapshot!(*storage);
            let prefix=snapshot!(sum(all.subsequence(0,index@))+(if index==0usize{0}else{index@-1}));
            proof_assert!({sum_step(*all,index@);sum_prefix(*all,index@+1);sum(all.subsequence(0,index@+1))<=sum(*all)});
''')
    body=body.replace('                node.entries.push(next.take());','''                node.entries.push(next.take());
                proof_assert!({sequence_join(*input,*prefix,1);next.contents()==input.subsequence(*prefix+1,input.len())});''')
    body=body.replace('                .push(checked_build(fanout,height - 1,size,false,next,storage));','''                .push(checked_build(fanout,height - 1,size,false,next,storage));
            proof_assert!({node_frame(*old_node,*current_storage,*storage);node_sequence(*old_node,*storage)==node_sequence(*old_node,*current_storage)});
            proof_assert!({if index>0usize {append_branch(old_node.entries@,old_node.children@,node.entries@[index@-1],node.children@[index@],*storage);} true});
            proof_assert!({sequence_join(*input,*prefix+(if index==0usize{0}else{1}),size@); true});
            proof_assert!(valid_node(node,*storage));''')
    return (PROOFS/'build.rs').read_text().replace('BUILD_ATTRS',(PROOFS/'build.attrs').read_text()).replace('BUILD_BODY',body)

def sources(suite):
    items=source_items()
    bounds=items['bounds'].replace('fn bounds(','fn bounds_source(',1)
    sizes=items['child_sizes'].replace('fn child_sizes(','fn child_sizes_source(',1).replace('bounds(fanout, height - 1)','bounds_source(fanout, height - 1)')
    root='#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\nuse creusot_std::prelude::*;\nmod stdlib;mod model;use model::*;\n#[trusted]\n'+bounds+'\n#[trusted]\n'+sizes+'\n#[trusted]\n'+specialized_build()+'\nmod proof;\n'
    checked_bounds=items['bounds'].replace('fn bounds(','pub fn checked_bounds(',1)
    checked_bounds=checked_bounds.replace('    (\n','    proof_assert!({power_geometry(fanout@/2,height@+1);true});\n    (\n',1)
    checked_sizes=items['child_sizes'].replace('fn child_sizes(','pub fn checked_sizes(',1).replace('bounds(fanout, height - 1)','checked_bounds(fanout, height - 1)')
    checked_sizes=checked_sizes.replace('    let (min_child, max_child)', '    proof_assert!({power_geometry(fanout@/2,height@+1);power_geometry(fanout@/2,height@);power_geometry(fanout@,height@+1);true});\n    let (min_child, max_child)',1)
    proof=(PROOFS/'geometry.rs').read_text().replace('BOUNDS_ITEM',checked_bounds).replace('SIZES_ITEM',checked_sizes)+annotated_build()+'\n#[path="witness.rs"]mod witness;\n'
    if suite=='negative':proof=proof.replace('#[ensures(sum(result@)+result@.len()-1==count@)]','#[ensures(sum(result@)+result@.len()-1==count@+1)]',1)
    if suite=='erasure':proof=proof.replace('if index != 0 {','if index == 0 {',1)
    return {'src/lib.rs':root.encode(),'src/proof.rs':proof.encode(),
        'src/model.rs':(PROOFS/'model.rs').read_text().replace('LEAF_ITEM',items['leaf'].replace('fn leaf(','pub fn leaf(',1)).encode(),
        'src/stdlib.rs':(PROOFS/'stdlib.rs').read_bytes(),
        'src/witness.rs':(PROOFS/'witness.rs').read_text().replace('EXPECT_FIRST_ROW','proof_assert!(storage.sequence(second)[0].0==0u64);').encode(),
        **{n:(creusot.PROOF_DIR/n).read_bytes() for n in ('Cargo.toml','Cargo.lock','why3find.json')}}

def inputs():
    return [PRODUCT,MAP,*sorted(p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')),
        *sorted(PROOFS.iterdir()),*[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]
def snapshot():
    paths=inputs();kani.require(all(run_receipt.regular(p) for p in paths),'Builder input is missing or symlinked')
    return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
def verify_stage(output,suite):
    kani.require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==b for n,b in sources(suite).items()),'Builder canonical stage changed')
def inventory(output,scratch=None):
    original=output/'verif/page_pool_creusot_rlib';translated=original;printed=output/'goal-inventory'
    if scratch is not None:
        translated=scratch/'translation';printed=scratch/'printed'
        for p in original.rglob('*'):
            if p.is_file() and p.suffix in ('.coma','.why','.mlw'):
                kani.require(run_receipt.regular(p),'Builder raw translation symlinked')
                dest=translated/p.relative_to(original);dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(p.read_bytes())
    return creusot_report.goal_inventory(translated,EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=output,env=tree_migration.environment('proof',output),output_dir=printed,translation_root=translated)
def process(output,label,argv,env):
    record={'command':list(map(str,argv)),'cwd':str(output),'environment':env,'timeout':None}
    with (output/(label+'.log')).open('w') as log:code=subprocess.run(record['command'],cwd=output,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    record['returncode']=code;(output/(label+'-process.json')).write_text(json.dumps(record,indent=2)+'\n');return code
def validate(output,suite,code,obligations):
    if suite=='negative':
        creusot.require_logical_rejection((output/'prove.log').read_text(),code,'vc_joined_distribution')
        return creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED,'proof/joined_distribution/proof.json')
    kani.require(code==0,'Builder proof failed');creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),())
    return creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED)
def run(suite):
    identity=run_receipt.checkout(ROOT);before=snapshot();output=kani.TEMP/('migration-builder-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+suite+'-'+uuid.uuid4().hex[:8]);output.mkdir()
    files=sources(suite)
    for name,data in files.items():p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    staged={name:kani.sha(output/name) for name in files};creusot.validate_source();tool=creusot.validate_binaries();translate,prove=tree_migration.creusot_commands();env=tree_migration.environment(suite,output)
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'binaries':tool,'suite':suite,'scope':SCOPE,'command':list(map(str,translate)),'proof_command':list(map(str,prove)),'cwd':str(output),'environment':env})
    def unchanged():
        receipt.verify();kani.require(snapshot()==before,'Builder source changed');verify_stage(output,suite);creusot.validate_source();kani.require(tool==creusot.validate_binaries(),'Builder tools changed')
    print('Migration builder',suite,output,flush=True)
    code=process(output,'run',translate,env);unchanged()
    if suite=='erasure':creusot.require_erasure_rejection((output/'run.log').read_text(),code,'proof::checked_build');summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        kani.require(code==0,'Builder translation failed');creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
        if suite=='translate':
            print('TRANSLATION_ONLY',json.dumps([str(p.relative_to(output/'verif/page_pool_creusot_rlib')) for p in (output/'verif/page_pool_creusot_rlib').rglob('*.coma')]),flush=True);return
        obligations=inventory(output);code=process(output,'prove',prove,env);unchanged();obligations.verify();summary=validate(output,suite,code,obligations)
    unchanged();seal=checkpoint_seal.capture(output,kind='migration-builder',qualification={'suite':suite,'actual_exit':code,'summary':summary});result={'suite':suite,'output':str(output),'seal_sha256':seal,'summary':summary};print(json.dumps(result),flush=True);return result
def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('translate','proof','negative','erasure','all'),nargs='?',default='all');args=parser.parse_args()
    with (kani.TEMP/'.migration-builder.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='all':print('MIGRATION_BUILDER_COHORT',json.dumps([run(s) for s in ('proof','negative','erasure')]),flush=True)
        else:run(args.action)
if __name__=='__main__':
    try:main()
    except (RuntimeError,ValueError,KeyError,OSError,subprocess.CalledProcessError,BlockingIOError) as error:print('Migration builder refused:',error,file=sys.stderr);sys.exit(1)
