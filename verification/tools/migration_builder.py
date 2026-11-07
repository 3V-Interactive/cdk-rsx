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
import tomllib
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
PIN=Path(__file__).with_suffix('.toml')
def pin():return tomllib.loads(PIN.read_text())
SCOPE=('native64; actual recursive target build under reversible explicit successful Storage/Next/fanout/u64-row specialization; '
       'source-linked actual child_sizes including bounds via explicit std pow/div_ceil laws; '
       'conditional partial correctness: exact typed stream consumption and target sequence under allocation/frame/fuel laws; '
       'Next callback cannot interfere with the exclusively threaded Storage; pinned std iteration termination is not proved; '
       'no physical owner, actual codec/Arena/Drain interleaved-reuse, Wasm or IC theorem')
EXPECTED={name+'/proof.json':'vc_'+goal for name,goal in (
    ('model/impl_Node/leaf','leaf'),('model/interleave','interleave_S'),('model/sum','sum'),('model/power','power'),
    ('model/sum_step','sum_step'),('model/sum_nonnegative','sum_nonnegative'),
    ('model/sum_append','sum_append'),('model/sum_prefix','sum_prefix'),('model/node_frame','node_frame_S'),
    ('model/interleave_frame','interleave_frame_S'),('model/append_branch','append_branch_S'),('model/sequence_join','sequence_join_T'),('model/suffix_first','suffix_first_T'),('model/prefix_separator','prefix_separator'),('model/stream_suffix','stream_suffix'),('model/power_one','power_one'),
    ('proof/checked_bounds','checked_bounds'),('model/power_geometry','power_geometry'),('proof/child_shapes','child_shapes'),('proof/widen_counts','widen_counts'),('proof/child_count','child_count'),('proof/quotient_values','quotient_values'),('proof/checked_sizes','checked_sizes'),
    ('proof/joined_distribution','joined_distribution'),('proof/uniform_sum','uniform_sum'),('proof/distribution_sum','distribution_sum'),
    ('proof/checked_build',"checked_build_S'0"),
    ('proof/witness/reachable_different_shapes','reachable_different_shapes'),
    ('proof/witness/impl_Next_for_Reader/take','take_Reader'),
    ('proof/witness/impl_Storage_for_WitnessStorage/allocate_node','allocate_node_WitnessStorage'))}
EXPECTED.update({name+'/proof.json':'refines' for name in (
    'proof/witness/impl_Next_for_Reader/take__refines',
    'proof/witness/impl_Storage_for_WitnessStorage/allocate_node__refines')})

def source_items():
    cfg=pin();kani.require(cfg['schema_version']==1,'Builder pin schema changed')
    kani.require(kani.sha(PRODUCT)==cfg['product_sha256'] and kani.sha(MAP)==cfg['node_sha256'],'Builder source changed')
    source=PRODUCT.read_text()
    items={name:complete_item(source,'fn '+name+('(' if name!='build' else '<'))
        for name in ('bounds','child_sizes','build')}|{'leaf':complete_item(MAP.read_text(),'fn leaf(')}
    kani.require({name:hashlib.sha256(item.encode()).hexdigest() for name,item in items.items()}==cfg['fragments'],'Builder source fragment changed')
    return items

def specialized_build():
    original=source_items()['build']
    signature=original[:original.index('{')]
    selected='fn build_source<S:Storage,N:Next>(fanout:usize,height:usize,count:u64,root:bool,next:&mut N,storage:&mut S)->u64 '+original[original.index('{'):]
    substitutions=[('Block::NULL','0u64'),('child_sizes(Map::<K, V>::CAPACITY + 1, height, count, root)','child_sizes_source(fanout,height,count,root)'),
        ('next()','next.take()'),('build::<K, V>(height - 1, size, false, next)','build_source(fanout,height - 1,size,false,next,storage)'),
        ('must(with_storage(|storage| {\n        Map::<K, V>::allocate_node(storage, &node)\n    }))','storage.allocate_node(&node,fanout)')]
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
    body='\n    let input=snapshot!(next.contents());\n    let before_storage=snapshot!(*storage);\n    proof_assert!(input.subsequence(0,input.len()).ext_eq(*input));\n'+body
    body=body.replace('    if height == 0 {','    if height == 0 {\n        ghost!{power_one(snapshot!(fanout@).into_ghost().into_inner());};\n        proof_assert!(count@<fanout@);')
    body=body.replace('        for _ in 0..count {','''        #[invariant(inv(iter) && inv(*iter_old) && inv(*next) && inv(*storage) && inv(node))]
        #[invariant(next.valid() && storage.valid())]
        #[invariant(*storage==*before_storage)]
        #[invariant(node.children@.len()==0 && node.entries@.len()==produced.len())]
        #[invariant(produced.len()<=count@)]
        #[invariant(node.entries@.len()<fanout@)]
        #[invariant(node.entries@==input.subsequence(0,produced.len()))]
        #[invariant(next.contents()==input.subsequence(produced.len(),input.len()))]
        for _ in 0..count {''')
    body=body.replace('            node.entries.push(next.take());','''            let done=snapshot!(node.entries@.len());
            node.entries.push(next.take());
            proof_assert!({sequence_join(*input,*done,1);node.entries@.ext_eq(input.subsequence(0,*done+1))});''',1)
    body=body.replace('        for (index, size) in sizes.into_iter().enumerate() {','''        let all=snapshot!(sizes@);
        proof_assert!(all.subsequence(0,all.len()).ext_eq(*all));
        proof_assert!({distribution_sum(*all,count@);sum(*all)+all.len()-1==count@});
        #[invariant(inv(iter) && inv(*iter_old) && inv(*next) && inv(*storage) && inv(node))]
        #[invariant(next.valid() && storage.valid() && valid_node(node,*storage))]
        #[invariant(produced.len()<=all.len())]\n        #[invariant(produced.len()+iter.iter()@.len()==all.len())]
        #[invariant(node.children@.len()==produced.len())]
        #[invariant(node.entries@.len()==if produced.len()==0 {0} else {produced.len()-1})]
        #[invariant(node.entries@.len()<fanout@)]
        #[invariant(0<=sum(all.subsequence(0,produced.len())))]
        #[invariant(sum(all.subsequence(0,produced.len()))+(if produced.len()==0{0}else{produced.len()-1})<=count@)]
        #[invariant(node_sequence(node,*storage)==input.subsequence(0,sum(all.subsequence(0,produced.len()))+(if produced.len()==0{0}else{produced.len()-1})))]
        #[invariant(next.contents()==input.subsequence(sum(all.subsequence(0,produced.len()))+(if produced.len()==0{0}else{produced.len()-1}),input.len()))]
        #[invariant(produced.len()==all.len() ==> next.contents()==input.subsequence(count@,input.len()))]
        #[invariant(storage.fuel()>=before_storage.fuel()-sum(all.subsequence(0,produced.len())))]
        #[invariant(forall<id:u64> before_storage.live(id) ==> storage.live(id) && storage.sequence(id)==before_storage.sequence(id))]
        for (index, size) in sizes.into_iter().enumerate() {
            let old_node=snapshot!(node);
            let current_storage=snapshot!(*storage);
            let prefix=snapshot!(sum(all.subsequence(0,index@))+(if index==0usize{0}else{index@-1}));
            proof_assert!(index@==node.children@.len() && index@<all.len() && size==all[index@]);
            proof_assert!({sum_step(*all,index@);sum_prefix(*all,index@+1);sum(all.subsequence(0,index@+1))<=sum(*all)});
            proof_assert!(*prefix+(if index==0usize{0}else{1})+size@<=count@);
''')
    body=body.replace('                node.entries.push(next.take());','''                proof_assert!({suffix_first(*input,*prefix);input.subsequence(*prefix,input.len())[0]==input[*prefix]});
                let before_separator=snapshot!(next.contents());
                node.entries.push(next.take());
                proof_assert!(node.entries@[index@-1]==input[*prefix]);
                ghost!{stream_suffix(input.into_ghost().into_inner(),before_separator.into_ghost().into_inner(),snapshot!(next.contents()).into_ghost().into_inner(),prefix.into_ghost().into_inner(),snapshot!(1usize@).into_ghost().into_inner());};
                proof_assert!(next.contents()==input.subsequence(*prefix+1,input.len()));''')
    body=body.replace('                .push(checked_build(fanout,height - 1,size,false,next,storage));','''                .push(checked_build(fanout,height - 1,size,false,next,storage));
            proof_assert!(node.entries@==*entries_before_child);
            proof_assert!(node.children@==old_node.children@.push_back(node.children@[index@]));
            ghost!{stream_suffix(input.into_ghost().into_inner(),stream_before_child.into_ghost().into_inner(),snapshot!(next.contents()).into_ghost().into_inner(),snapshot!(*prefix+(if index==0usize{0}else{1})).into_ghost().into_inner(),snapshot!(size@).into_ghost().into_inner());};
            proof_assert!(next.contents()==input.subsequence(sum(all.subsequence(0,index@+1))+index@,input.len()));
            proof_assert!({node_frame(*old_node,*current_storage,*storage);node_sequence(*old_node,*storage)==node_sequence(*old_node,*current_storage)});
            proof_assert!(storage.sequence(node.children@[index@])==input.subsequence(*prefix+(if index==0usize{0}else{1}),*prefix+(if index==0usize{0}else{1})+size@));
            proof_assert!(index>0usize ==> node.entries@[index@-1]==input[*prefix]);
            proof_assert!({if index>0usize {append_branch(old_node.entries@,old_node.children@,node.entries@[index@-1],node.children@[index@],*storage);} true});
            proof_assert!({sequence_join(*input,*prefix+(if index==0usize{0}else{1}),size@); true});
            ghost!{if index>0usize {prefix_separator(input.into_ghost().into_inner(),prefix.into_ghost().into_inner(),snapshot!(size@).into_ghost().into_inner());}};
            proof_assert!(node_sequence(node,*storage)==if index==0usize {storage.sequence(node.children@[index@])} else {node_sequence(*old_node,*storage).concat(Seq::singleton(input[*prefix])).concat(storage.sequence(node.children@[index@]))});
            proof_assert!(node_sequence(node,*storage).ext_eq(input.subsequence(0,sum(all.subsequence(0,index@+1))+index@)));
            proof_assert!(node.children@.len()==index@+1 && valid_node(node,*storage));''')
    body=body.replace('            node.children\n', '''            proof_assert!(index>0usize ==> node.entries@[index@-1]==input[*prefix]);
            proof_assert!(node.entries@==if index==0usize {old_node.entries@} else {old_node.entries@.push_back(input[*prefix])});
            proof_assert!(next.contents()==input.subsequence(*prefix+(if index==0usize{0}else{1}),input.len()));
            let stream_before_child=snapshot!(next.contents());
            let entries_before_child=snapshot!(node.entries@);
            node.children
''',1)
    body=body.replace('    storage.allocate_node(&node,fanout)','    proof_assert!(next.contents()==input.subsequence(count@,input.len()));\n    proof_assert!(inv(*storage) && inv(*next) && inv(node) && 4usize<=fanout && fanout<=32usize && fanout@%2==0);\n    proof_assert!(storage.valid() && storage.fuel()>0 && valid_node(node,*storage) && node.entries@.len()<fanout@);\n    storage.allocate_node(&node,fanout)')
    return (PROOFS/'build.rs').read_text().replace('BUILD_ATTRS',(PROOFS/'build.attrs').read_text()).replace('BUILD_BODY',body)

def sources(suite):
    items=source_items()
    bounds=items['bounds'].replace('fn bounds(','fn bounds_source(',1)
    sizes=items['child_sizes'].replace('fn child_sizes(','fn child_sizes_source(',1).replace('bounds(fanout, height - 1)','bounds_source(fanout, height - 1)')
    root='#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))]compile_error!("native64 scope");\nuse creusot_std::prelude::*;\nmod stdlib;mod model;use model::*;\n#[trusted]\n'+bounds+'\n#[trusted]\n'+sizes+'\n#[trusted]\n'+specialized_build()+'\nmod proof;\n'
    checked_bounds=items['bounds'].replace('fn bounds(','pub fn checked_bounds(',1)
    checked_bounds=checked_bounds.replace('    (\n','    proof_assert!({power_geometry(fanout@/2,height@+1);true});\n    (\n',1)
    checked_sizes=items['child_sizes'].replace('fn child_sizes(','pub fn checked_sizes(',1).replace('bounds(fanout, height - 1)','checked_bounds(fanout, height - 1)')
    checked_sizes=checked_sizes.replace('    let (min_child, max_child)', '    proof_assert!({power_geometry(fanout@/2,height@+1);power_geometry(fanout@/2,height@);power_geometry(fanout@,height@+1);true});\n    ghost!{child_shapes(fanout,height,count,root);};\n    let (min_child, max_child)',1)
    anchor='    let minimum_children ='
    geometry='''    proof_assert!(2*(min_child@+1)<=max_child@+1 && max_child@<=u64::MAX@);
    proof_assert!(count@+1<=fanout@*(max_child@+1));
    proof_assert!(if root {max_child@<count@} else {fanout@/2*(min_child@+1)<=count@+1});
'''
    checked_sizes=checked_sizes.replace(anchor,geometry+anchor,1)
    checked_sizes=checked_sizes.replace('    let children =', '    ghost!{child_count(snapshot!(fanout@).into_ghost().into_inner(),snapshot!(count@).into_ghost().into_inner(),snapshot!(min_child@).into_ghost().into_inner(),snapshot!(max_child@).into_ghost().into_inner(),snapshot!(minimum_children@).into_ghost().into_inner());};\n    let children =',1)
    checked_sizes=checked_sizes.replace('    assert!(', '    proof_assert!(children@==selected_children(count@,max_child@,minimum_children@));\n    proof_assert!(children@*(min_child@+1)<=count@+1 && children@<=fanout@);\n    assert!(',1)
    checked_sizes=checked_sizes.replace('    let payload =', '    ghost!{quotient_values(snapshot!(count@).into_ghost().into_inner(),snapshot!(children@).into_ghost().into_inner(),snapshot!(min_child@).into_ghost().into_inner(),snapshot!(max_child@).into_ghost().into_inner());};\n    let payload =',1)
    checked_sizes=checked_sizes.replace('    assert!(', '    ghost!{widen_counts(count,children);};\n    assert!(',1)
    checked_sizes=checked_sizes.replace('.map(|index|', '.map(#[requires(base<u64::MAX)] #[ensures(result@==base@+(if index@<extra@{1}else{0}))] |index|',1)
    proof=(PROOFS/'geometry.rs').read_text().replace('BOUNDS_ITEM',checked_bounds).replace('SIZES_ITEM',checked_sizes)+annotated_build()+'\n#[path="witness.rs"]mod witness;\n'
    if suite=='erasure':proof=proof.replace('if index != 0 {','if index == 0 {',1)
    return {'src/lib.rs':root.encode(),'src/proof.rs':proof.encode(),
        'src/model.rs':(PROOFS/'model.rs').read_text().replace('LEAF_ITEM',items['leaf'].replace('fn leaf(','pub fn leaf(',1)).encode(),
        'src/stdlib.rs':(PROOFS/'stdlib.rs').read_bytes(),
        'src/witness.rs':(PROOFS/'witness.rs').read_text().replace('EXPECT_FIRST_ROW','proof_assert!(storage.sequence(second)[0].0=='+('1u64' if suite=='negative' else '0u64')+');').encode(),
        **{n:(creusot.PROOF_DIR/n).read_bytes() for n in ('Cargo.toml','Cargo.lock','why3find.json')}}

def inputs():
    return [PRODUCT,MAP,*sorted(p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')),
        *sorted(PROOFS.iterdir()),*[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]
def snapshot():
    paths=inputs();kani.require(all(run_receipt.regular(p) for p in paths),'Builder input is missing or symlinked')
    return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
def audit_source():
    kani.require(kani.sha(PROOFS/'stdlib.rs')==pin()['stdlib_sha256'],'Builder std arithmetic leaf changed')
    for p in PROOFS.iterdir():
        code='\n'.join(line for line in p.read_text().splitlines() if not line.lstrip().startswith('//'))
        if p.name!='stdlib.rs':
            kani.require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body|extern_spec)\b',code),'Builder unchecked helper')
    kani.require(sum(p.read_text().count('EXPECT_FIRST_ROW') for p in PROOFS.iterdir())==1,'Builder semantic witness changed')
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
        creusot.require_logical_rejection((output/'prove.log').read_text(),code,'vc_reachable_different_shapes')
        return creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED,'proof/witness/reachable_different_shapes/proof.json')
    kani.require(code==0,'Builder proof failed');creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),())
    return creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED)
def run(suite):
    identity=run_receipt.checkout(ROOT);kani.require(identity['sdk']==pin()['sdk_revision'],'Builder SDK identity changed');audit_source();before=snapshot();output=kani.TEMP/('migration-builder-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+suite+'-'+uuid.uuid4().hex[:8]);output.mkdir()
    files=sources(suite)
    for name,data in files.items():p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    staged={name:kani.sha(output/name) for name in files};creusot.validate_source();tool=creusot.validate_binaries();translate,prove=tree_migration.creusot_commands();env=tree_migration.environment(suite,output)
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'binaries':tool,'suite':suite,**declaration(suite,output)})
    def unchanged():
        receipt.verify();kani.require(snapshot()==before,'Builder source changed');verify_stage(output,suite);verify_declaration(json.loads((output/'inputs.json').read_text()),suite,output);creusot.validate_source();kani.require(tool==creusot.validate_binaries(),'Builder tools changed')
    print('Migration builder',suite,output,flush=True)
    code=process(output,'run',translate,env);unchanged()
    if suite=='erasure':creusot.require_erasure_rejection((output/'run.log').read_text(),code,'proof::checked_build');summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        kani.require(code==0,'Builder translation failed');creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
        if suite=='translate':
            print('TRANSLATION_ONLY',json.dumps([str(p.relative_to(output/'verif/page_pool_creusot_rlib')) for p in (output/'verif/page_pool_creusot_rlib').rglob('*.coma')]),flush=True);return
        obligations=inventory(output);code=process(output,'prove',prove,env);unchanged();obligations.verify();summary=validate(output,suite,code,obligations)
    unchanged();seal=checkpoint_seal.capture(output,kind='migration-builder',qualification={'suite':suite,'actual_exit':code,'summary':summary});result={'suite':suite,'output':str(output),'seal_sha256':seal,'summary':summary};print(json.dumps(result),flush=True);return result

def declaration(suite,output):
    translate,prove=tree_migration.creusot_commands()
    return {'scope':SCOPE,'command':list(map(str,translate)),'proof_command':list(map(str,prove)),
        'cwd':str(output),'environment':tree_migration.environment(suite,output),
        'execution_profile':dict(tree_migration.EXECUTION_PROFILE)}
def verify_declaration(data,suite,output):
    kani.require(all(data.get(k)==v for k,v in declaration(suite,output).items()),'Builder canonical invocation changed')
def verify_process(record,label,suite,output):
    data=declaration(suite,output)
    expected={'command':data['command' if label=='run' else 'proof_command'],'cwd':data['cwd'],
        'environment':data['environment'],'timeout':None,'returncode':record.get('returncode')}
    kani.require(type(expected['returncode']) is int and expected==record,'Builder canonical actual process changed')
    return record['returncode']
def body_control():
    identity=run_receipt.checkout(ROOT);audit_source();before=snapshot()
    output=kani.TEMP/('migration-builder-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-body-'+uuid.uuid4().hex[:8]);output.mkdir()
    files=sources('proof');kani.require(files['src/lib.rs'].count(b'storage.allocate_node(&node,fanout)')==1,'Builder body-control anchor changed')
    files['src/lib.rs']=files['src/lib.rs'].replace(b'storage.allocate_node(&node,fanout)',b'0u64')
    for name,data in files.items():p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    tool=creusot.validate_binaries();receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':{n:kani.sha(output/n) for n in files},'binaries':tool,'suite':'body-binding','scope':SCOPE})
    try:verify_stage(output,'proof')
    except RuntimeError as error:kani.require(str(error)=='Builder canonical stage changed','Unrelated body-control rejection')
    else:raise RuntimeError('Changed builder body was admitted')
    receipt.verify();kani.require(snapshot()==before,'Body-control source changed')
    qualification={'suite':'body-binding','status':'EXPECTED_CANONICAL_BODY_REJECTION'}
    seal=checkpoint_seal.capture(output,kind='migration-builder',qualification=qualification)
    result={'suite':'body-binding','output':str(output),'seal_sha256':seal};print(json.dumps(result),flush=True);return result
def audit(output,seal):
    output=Path(output);data=json.loads((output/'inputs.json').read_text());suite=data['suite'];identity=run_receipt.checkout(ROOT);audit_source()
    kani.require(data['factory']==identity['factory'] and data['sdk']==identity['sdk'] and data['sources']==snapshot(),'Builder audit source identity changed')
    creusot.validate_source();kani.require(data['binaries']==creusot.validate_binaries(),'Builder audit tools changed')
    record=checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    if suite=='body-binding':
        expected=sources('proof');expected['src/lib.rs']=expected['src/lib.rs'].replace(b'storage.allocate_node(&node,fanout)',b'0u64')
        kani.require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==b for n,b in expected.items()),'Builder body-control artifacts changed')
        qualification={'suite':suite,'status':'EXPECTED_CANONICAL_BODY_REJECTION'}
    else:
        verify_declaration(data,suite,output);verify_stage(output,suite)
        code=verify_process(json.loads((output/'run-process.json').read_text()),'run',suite,output)
        if suite=='erasure':
            creusot.require_erasure_rejection((output/'run.log').read_text(),code,'proof::checked_build');summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
        else:
            kani.require(code==0,'Builder translation exit changed');creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
            code=verify_process(json.loads((output/'prove-process.json').read_text()),'prove',suite,output)
            with tempfile.TemporaryDirectory(dir=kani.TEMP) as scratch:
                obligations=inventory(output,Path(scratch));summary=validate(output,suite,code,obligations);obligations.verify()
        qualification={'suite':suite,'actual_exit':code,'summary':summary}
    kani.require(record['qualification']==qualification,'Builder qualification seal changed')
    kani.require(data['sources']==snapshot() and identity==run_receipt.checkout(ROOT),'Builder audit inputs changed')
    checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    print('MIGRATION_BUILDER_AUDIT_PASS',suite,output,flush=True)
def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('translate','proof','negative','erasure','body-binding','all','audit'),nargs='?',default='all');parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
    with (kani.TEMP/'.migration-builder.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='all':
            results=[run(s) for s in ('proof','negative','erasure')];results.append(body_control())
            path=kani.TEMP/('migration-builder-cohort-'+uuid.uuid4().hex[:8]+'.json');path.write_text(json.dumps(results,indent=2)+'\n')
            print('MIGRATION_BUILDER_COHORT',path,flush=True)
        elif args.action=='audit':
            kani.require(args.output is not None and args.seal_sha256 is not None,'Original output and seal required');audit(args.output,args.seal_sha256)
        elif args.action=='body-binding':body_control()
        else:run(args.action)
if __name__=='__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError,ValueError,KeyError,OSError,subprocess.CalledProcessError,BlockingIOError) as error:print('Migration builder refused:',error,file=sys.stderr);sys.exit(1)
