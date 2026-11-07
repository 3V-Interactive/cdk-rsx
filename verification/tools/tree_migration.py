#!/usr/bin/env python3
"""Source-derived cursor event/resource handoff and arbitrary-frame induction."""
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
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/tree-migration'
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/map_build.rs'
CAPACITY = PRODUCT.with_name('map.rs')
PIN = Path(__file__).with_suffix('.toml')
CREUSOT_SUITES = ('cursor', 'row-negative', 'resource-negative', 'erasure')
FULL_SUITES = ('full-loop','full-count-negative','full-sequence-negative','full-erasure')
EXPECTED = {name + '/proof.json': 'vc_' + name for name in
    ('checked', 'checked_push', 'admitted_step', 'reachable_cases', 'flatten', 'flatten_append', 'concat_head_tail', 'child_handoff', 'exhausted_handoff', 'suffix_head', 'dispatch_handoff', 'reachable_resource_handoff', 'reachable_push', 'reachable_recursive_handoff')}
SCOPE = ('native64; reversible one-loop-iteration cut of actual Drain::next, generic typed codec/storage lower model; '
 'production maximum count31, arbitrary symbolic count/event/key/value/nested resource IDs; inductive arbitrary event/frame '
 'summary composition for ordered symbolic row/resource identities under a supplied disjoint interpretation; no full next-loop termination, recursive build, '
 'actual encoded bytes, allocator reuse, Store ownership wrapper, Wasm or IC theorem')
FULL_SCOPE = ('native64; strict-erasure exact Drain new/push/next after reversible explicit Decoder/u64/Value specialization; '
 'arbitrary standard Vec stack and inductive ordered full key/value sequence prefix plus remaining count; '
 'supplied typed decoder/read/deallocation laws preserve immutable child sequence/count interpretations; '
 'proof-only child summaries, production max31 node entries, standard Vec/numeric contracts; '
 'conditional partial correctness only: no finite-forest/rank/termination, actual codec/allocator/linear permissions/reuse, '
 'recursive build/values/transform owner wrapper, Wasm or IC theorem')


def scope(suite):
    return FULL_SCOPE if suite in FULL_SUITES else SCOPE


BASE_PATH = '/run/current-system/sw/bin:/usr/bin:/bin'
EXECUTION_PROFILE = {'proof_jobs': 4, 'why3_seconds': 5.0, 'why3_depth': 6,
                     'outer_timeout_seconds': None}


def pin():
    return tomllib.loads(PIN.read_text())


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def source_items():
    cfg = pin()
    kani.require(kani.sha(PRODUCT) == cfg['product_sha256'] and kani.sha(CAPACITY) == cfg['capacity_sha256'],
                 'Tree migration production source changed')
    source = PRODUCT.read_text()
    items = {name: complete_item(source, 'fn ' + name + '(') for name in ('new', 'push', 'next')}
    kani.require({name: digest(item) for name, item in items.items()} == cfg['fragments'], 'Tree migration source fragment changed')
    return items


def specialized_source():
    original = source_items()['next']
    start = original.index('            if frame.node.leaf {')
    stop = original.index('            let finished =')
    cut = original[start:stop]
    replacements = [('Map::<K, V>', 'Map'), ('self.remaining', '*remaining'),
      ('return Some(row);', 'return Event::Row(row.0,row.1);'),
      ('self.push(child);\n                    continue;', 'return Event::Child(child);')]
    selected = cut
    for old,new in replacements:
        kani.require(old in selected, 'Tree migration specialization anchor changed')
        selected = selected.replace(old,new)
    restored = selected
    for old,new in reversed(replacements):
        restored = restored.replace(new,old)
    kani.require(restored == cut, 'Tree migration specialization not reversible')
    # Parenthesize the explicit mutable scalar receiver after substitution.
    selected = selected.replace('*remaining.checked_sub', '(*remaining).checked_sub')
    return 'fn cursor_source(frame:&mut Frame,remaining:&mut u64)->Event {\n' + selected + '    Event::Exhausted\n}\n'


def push_source():
    original=source_items()['push']
    start=original.index('        self.frames.push(Frame {')
    tail=original[start:]
    selected=tail.replace('self.frames','frames',1)
    return 'fn push_source(frames:&mut Vec<Frame>,block:u64,node:EncodedNode) {\n'+selected


def full_loop_source():
    text=(PROOFS/'full_loop.rs').read_text()
    original=source_items()['next']
    body=original[original.index('{')+1:original.rindex('}')]
    body=body.replace('Map::<K, V>','Map').replace('must(with_storage(|storage| storage.deallocate(finished.block)));','must(self.decoder.deallocate(finished.block));')
    invariant='        #[invariant(stack_valid(self.frames@))]\n        #[invariant(stack_linked(self.frames@,self.decoder))]\n        #[invariant(self.remaining@ == stack_rows(self.frames@))]\n        #[invariant(self.remaining == *old_remaining)]\n        #[invariant(stack_sequence(self.frames@) == *original_sequence)]\n'
    body=body.replace('        loop {',invariant+'        loop {',1)
    body=body.replace('            let frame = self.frames.last_mut()?;',
        '            proof_assert!({stack_nonnegative(self.frames@); 0 <= stack_rows(self.frames@)});\n'
        '            let all_before=snapshot!(self.frames@);\n'
        '            let decoder_before=snapshot!(self.decoder);\n'
        '            let frame = self.frames.last_mut()?;\n'
        '            let before=snapshot!(*frame);\n'
        '            proof_assert!({pending_nonnegative(*frame); pending(*frame)>=0 && (row_event(*frame) ==> pending(*frame)>0)});')
    body=re.sub(r'(?m)^( +)self.remaining =',lambda m:m[1]+
        'proof_assert!({row_count_step(*before,*frame); pending(*before)==pending(*frame)+1});\n'+m[1]+
        'let after=snapshot!(*frame);\n'+m[1]+
        'proof_assert!({row_sequence_join(*before,*after,*all_before,self.frames@); stack_sequence(*all_before)==Seq::singleton(row).concat(stack_sequence(self.frames@))});\n'+m[1]+
        'proof_assert!({change_count(*all_before,self.frames@); stack_rows(*all_before)==stack_rows(self.frames@)+1});\n'+m[1]+
        'proof_assert!({change_linked(*all_before,self.frames@,*decoder_before,self.decoder); stack_linked(self.frames@,self.decoder)});\n'+m[1]+
        'proof_assert!({change_valid(*all_before,self.frames@); stack_valid(self.frames@)});\n'+m[1]+'self.remaining =',body)
    body=body.replace('                    self.push(child);',
        '                    proof_assert!({child_count_step(*before,*frame); pending(*before)==pending(*frame)+frame.node.child_rows[(*before).next@/2]});\n'
        '                    let after=snapshot!(*frame);\n'
        '                    proof_assert!({child_sequence_join(*before,*after,*all_before,self.frames@); stack_sequence(*all_before)==self.decoder.sequence(child).concat(stack_sequence(self.frames@))});\n'
        '                    proof_assert!({change_count(*all_before,self.frames@); stack_rows(*all_before)==stack_rows(self.frames@)+self.decoder.rows(child)});\n'
        '                    self.push(child);')
    body=body.replace('            let finished =',
        '            proof_assert!({exhausted_count(*frame); pending(*frame)==0 && pending_sequence(frame.node,frame.next@).len()==0});\n'
        '            let finished =')
    body=body.replace('            must(self.decoder.deallocate(finished.block));','            must(self.decoder.deallocate(finished.block));\n            proof_assert!({pop_sequence(*all_before,self.frames@); stack_sequence(*all_before)==stack_sequence(self.frames@)});\n            proof_assert!({prefix_linked(*all_before,self.frames@,*decoder_before,self.decoder); stack_linked(self.frames@,self.decoder)});')
    push=source_items()['push']
    read='        let node = must(with_storage(|storage| {\n            Map::<K, V>::read_encoded(storage, block)\n        }));'
    kani.require(push.count(read)==1,'Full push source anchor changed')
    pushbody=push[push.index('{')+1:push.rindex('}')].replace(read,'        let before=snapshot!(self.frames@);\n        let decoder_before=snapshot!(self.decoder);\n        let node = must(self.decoder.read_encoded(block));\n        proof_assert!(pending_sequence(node,0)==self.decoder.sequence(block));\n        let decoded=snapshot!(node);')
    pushbody += '        proof_assert!({append_linked(*before,self.frames@,*decoder_before,self.decoder); stack_linked(self.frames@,self.decoder)});\n'
    pushbody += '        proof_assert!(self.frames@[(*before).len()].node==*decoded && pending_sequence(self.frames@[(*before).len()].node,0)==self.decoder.sequence(block));\n'
    pushbody += '        proof_assert!({append_sequence(*before,self.frames@); stack_sequence(self.frames@)==pending_sequence(self.frames@[(*before).len()].node,0).concat(stack_sequence(*before))});\n'
    pushbody += '        proof_assert!({append_count(*before,self.frames@); stack_rows(self.frames@)==stack_rows(*before)+pending(self.frames@[(*before).len()])});\n'
    source_next=original[original.index('{')+1:original.rindex('}')].replace('Map::<K, V>','Map').replace('must(with_storage(|storage| storage.deallocate(finished.block)));','must(self.decoder.deallocate(finished.block));').replace('self.push(child);','self.push_source(child);')
    source_push=push[push.index('{')+1:push.rindex('}')].replace(read,'        let node = must(self.decoder.read_encoded(block));')
    constructor=source_items()['new'].replace('fn new(source: Map<K, V>)','fn new(source: Source,decoder:D)').replace('types: PhantomData,','decoder,').replace('!source.root.is_null()','source.root != 0u64')
    source_constructor=constructor.replace('fn new(', 'fn new_source(',1).replace('drain.push(source.root);','drain.push_source(source.root);')
    originals='\nimpl<D:Decoder> Drain<D>{\n#[trusted]\n'+source_constructor+'\n#[trusted]\nfn push_source(&mut self,block:u64){'+source_push+'}\n#[trusted]\nfn next_source(&mut self)->Option<(u64,Value)>{'+source_next+'}\n}\n'
    return text.replace('    FULL_NEW_ITEM',constructor).replace('        FULL_NEXT_BODY','        let old_remaining=snapshot!(self.remaining);\n        let original_sequence=snapshot!(stack_sequence(self.frames@));\n'+body).replace('        FULL_PUSH_BODY',pushbody)+originals


def inputs():
    helpers = [p for p in (ROOT / 'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
    return list(dict.fromkeys([PRODUCT,CAPACITY,*helpers,*sorted(PROOFS.iterdir()),
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]))


def snapshot():
    paths=inputs()
    kani.require(all(run_receipt.regular(p) for p in paths),'Tree migration source must be regular files')
    return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}


def audit_proofs():
    cfg=pin()
    settings=json.loads((creusot.PROOF_DIR/'why3find.json').read_text())
    kani.require(settings['time']==5.0 and settings['depth']==6,
                 'Tree migration normal prover budgets changed')
    kani.require({p.name:kani.sha(p) for p in PROOFS.iterdir()} == cfg['proof_files'], 'Tree migration proof changed without pin review')
    for path in PROOFS.iterdir():
        code='\n'.join(l for l in path.read_text().splitlines() if not l.lstrip().startswith('//'))
        kani.require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body|extern_spec|unsafe)\b',code),'Tree migration unchecked helper')


def sources(suite):
    audit_proofs()
    kani.require(suite in (*CREUSOT_SUITES,*FULL_SUITES),'Unknown tree migration suite')
    target=specialized_source()
    attrs=(PROOFS/'cursor.attrs').read_text()
    if suite=='row-negative':
        attrs += '#[ensures(frame.node.leaf && frame.node.count == 1usize && frame.next == 0usize ==> match result { Event::Row(k,_) => k != frame.node.keys@[0], _ => true })]\n'
    checked=target.replace('fn cursor_source(', 'pub fn checked(',1)
    if suite=='erasure':
        checked=checked.replace('frame.next += 1;', 'frame.next += 2;',1)
    composition=(PROOFS/'composition.rs').read_text()
    if suite=='resource-negative':
        composition=composition.replace('#[ensures(child.concat(flatten(ancestors)) == flatten(child_frames.concat(ancestors)))]',
          '#[ensures(child.concat(flatten(ancestors)) == flatten(child_frames.concat(ancestors)))]\n#[ensures(child.len() == 1 && ancestors.len() == 0 ==> flatten(child_frames.concat(ancestors)).len() == 0)]')
    push=push_source()
    checked_push=push.replace('fn push_source(', 'pub fn checked_push(',1)
    root='#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\nuse creusot_std::prelude::*;\nmod model;use model::*;\n#[trusted]\n'+target+'\n#[trusted]\n'+push+'\nmod proof;\n'
    proof='use super::*;\n'+attrs+checked+'\n'+(PROOFS/'push.attrs').read_text()+checked_push+'\n'+composition.replace('use super::*;\n','',1)
    extra={}
    if suite in FULL_SUITES:
        root+='\nmod full;\n'
        full=full_loop_source()
        if suite=='full-count-negative':
            full=full.replace('#[ensures(result == (true,true))]','#[ensures(result == (true,true))]\n#[ensures(result == (false,true))]',1)
        if suite=='full-sequence-negative':
            full=full.replace('#[ensures(result == (41u64,2u64,3u64,4u64))]','#[ensures(result == (41u64,2u64,3u64,4u64))]\n#[ensures(result.0 == 0u64)]',1)
        if suite=='full-erasure':
            full=full.replace('self.remaining.checked_sub(1)','self.remaining.checked_sub(2)',1)
        extra['src/full.rs']=full.encode()
    return {**extra,'src/lib.rs':root.encode(),'src/proof.rs':proof.encode(),'src/model.rs':(PROOFS/'model.rs').read_bytes(),
        **{n:(creusot.PROOF_DIR/n).read_bytes() for n in ('Cargo.toml','Cargo.lock','why3find.json')}}


def stage(output,suite):
    files=sources(suite)
    for name,data in files.items():
        p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    return {name:kani.sha(output/name) for name in files}


def verify_files(output,expected):
    regular=all(run_receipt.regular(output/n) and (output/n).read_bytes()==data
        and all(not parent.is_symlink() for parent in (output/n).parents
                if parent==output or output in parent.parents)
        for n,data in expected.items())
    authored={p.relative_to(output).as_posix() for p in output.rglob('*')
              if p.is_file() and p.suffix in ('.rs','.toml')}
    expected_authored={name for name in expected if Path(name).suffix in ('.rs','.toml')}
    kani.require(regular and authored==expected_authored and not (output/'.cargo').exists(),
                 'Tree migration canonical stage changed')


def verify_stage(output,suite):
    verify_files(output,sources(suite))


def directory(suite):
    result = kani.TEMP / ('tree-migration-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + suite + '-' + uuid.uuid4().hex[:8])
    result.mkdir()
    return result


def inventory(output, *, scratch=None, suite=None):
    original = output / 'verif/page_pool_creusot_rlib'
    root = original
    printed = output / 'goal-inventory'
    if scratch is not None:
        # The shared printer deliberately requires a report-free translation.
        # Copy the sealed original raw inputs byte-for-byte; never touch its
        # reports, translations or its original pre-search inventory.
        root = Path(scratch) / 'translation'
        printed = Path(scratch) / 'printed'
        originals = {path.relative_to(original): path for path in original.rglob('*')
                     if path.is_file() and path.suffix in ('.coma', '.why', '.mlw')}
        kani.require(originals and all(run_receipt.regular(path) for path in originals.values()),
                     'Migration audit raw translation missing or symlinked')
        for relative, source in originals.items():
            target = root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(source.read_bytes())
        kani.require(all((root / relative).read_bytes() == source.read_bytes()
                         for relative, source in originals.items()), 'Migration raw translation copy changed')
    result = creusot_report.goal_inventory(root, EXPECTED_ALL(suite), creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=environment(suite,output), output_dir=printed, translation_root=root)
    if suite in FULL_SUITES:
        kani.require(sum(map(len,result.goals.values())) == 119,'Complete cursor source-known goal count changed before proof search')
    return result


def process(output, label, argv, env):
    argv = list(map(str, argv))
    with (output / (label + '.log')).open('w') as log:
        child = subprocess.run(argv, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=None)
    record = {'command': argv, 'cwd': str(output), 'environment': environment_identity(env), 'timeout': None, 'returncode': child.returncode}
    (output / (label + '-process.json')).write_text(json.dumps(record, indent=2) + '\n')
    return child.returncode


def creusot_commands():
    binary = creusot.TOOL / 'bin/cargo-creusot'
    return ([binary, 'creusot', '--erasure-check=error', '--only=coma', '--', '--locked', '--offline'],
            [binary, 'creusot', '--only=prove', '-j', '4', '--', '--locked', '--offline'])


def validate_creusot(output,suite,code,obligations):
    log=(output/'prove.log').read_text()
    if suite=='full-loop':
        return validate_full(output,code,obligations)
    if suite in ('full-count-negative','full-sequence-negative'):
        target='reachable_full_count' if suite=='full-count-negative' else 'reachable_full_value'
        creusot.require_logical_rejection(log,code,'vc_'+target)
        return creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED_ALL(suite),'full/'+target+'/proof.json')
    if suite=='cursor':
        creusot.require_no_fatal_diagnostics(log,())
        kani.require(code==0,'Tree migration proof failed')
        return creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED_ALL())
    target='child_handoff' if suite=='resource-negative' else 'checked'
    creusot.require_logical_rejection(log,code,'vc_'+target)
    return creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED_ALL(),'proof/'+target+'/proof.json')


def validate_full(output,code,obligations):
    creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),())
    kani.require(code == 0,'Complete cursor ordered-prefix proof failed')
    summary=creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',obligations,EXPECTED_ALL('full-loop'))
    kani.require(summary['goal_count']==119,'Complete cursor source-known goal inventory changed')
    return {'status':'CONDITIONAL_ORDERED_SEQUENCE_COUNT_PARTIAL_CORRECTNESS',**summary}


def EXPECTED_ALL(suite=None):
    base= {'proof/'+k:v for k,v in EXPECTED.items()} | {k:v for k,v in pin().get('lower_goals',{}).items()}
    if suite in FULL_SUITES:
        base.update({'full/'+name+'/proof.json':('refines' if goal=='refines' else 'vc_'+goal) for name,goal in (('sum','sum'),('impl_Drain_D/new','new_D'),('stack_rows','stack_rows'),('impl_Drain_D/push','push_D'),('impl_Drain_D/next','next_D'),*((name,name) for name in ('sum_nonnegative','pending_nonnegative','stack_nonnegative','row_count_step','child_count_step','exhausted_count','append_count','change_count','sum_suffix_head','sum_suffix_step','reachable_full_count','pending_sequence','stack_sequence','append_sequence','change_sequence','row_sequence_step','child_sequence_step','row_sequence_join','child_sequence_join','reachable_full_value','pop_sequence','change_valid')),('append_linked','append_linked_D'),('prefix_linked','prefix_linked_D'),('change_linked','change_linked_D'),('impl_Decoder_for_LeafDecoder/read_encoded','read_encoded_LeafDecoder'),('impl_Decoder_for_LeafDecoder/deallocate','deallocate_LeafDecoder'),('impl_Decoder_for_LeafDecoder/read_encoded__refines','refines'),('impl_Decoder_for_LeafDecoder/deallocate__refines','refines'))})
    return base


def environment(suite,output):
    # Complete declaration. Never inherit ambient compiler, loader, Cargo,
    # Rustup, Why3, locale, search-path or cache settings.
    identity=creusot.TOOL.resolve().name
    return {'PATH':str(creusot.TOOL/'bin')+':'+BASE_PATH,
        'LC_ALL':'C','LANG':'C','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0',
        'PYTHONDONTWRITEBYTECODE':'1','CARGO_NET_OFFLINE':'true',
        'CARGO_HOME':str(creusot.INSTALL/'cargo-home'),
        'CARGO_TARGET_DIR':str(creusot.INSTALL/'targets'/identity),
        'XDG_CACHE_HOME':str(creusot.INSTALL/'cache'/identity),
        'XDG_CONFIG_HOME':str(creusot.INSTALL/'config')}


def environment_identity(env):
    return dict(env)


def declaration(suite,output):
    translate,prove=creusot_commands()
    return {'scope':scope(suite),'command':list(map(str,translate)),
        'proof_command':list(map(str,prove)),'cwd':str(output),
        'environment':environment(suite,output),'execution_profile':dict(EXECUTION_PROFILE)}


def verify_declaration(data,suite,output):
    expected=declaration(suite,output)
    kani.require(all(data.get(key)==value for key,value in expected.items()),
                 'Tree migration canonical invocation declaration changed')


def verify_process(record,label,suite,output):
    declared=declaration(suite,output)
    key='command' if label=='run' else 'proof_command'
    expected={'command':declared[key],'cwd':str(output),'environment':declared['environment'],
              'timeout':None,'returncode':record.get('returncode')}
    kani.require(type(expected['returncode']) is int and record==expected,
                 'Tree migration canonical actual process changed')
    return record['returncode']


def run(suite):
    original=run_receipt.checkout(ROOT)
    before=snapshot();output=directory(suite);staged=stage(output,suite)
    creusot.validate_source();tool=creusot.validate_binaries();argv,prove=creusot_commands()
    env=environment(suite,output);invocation=environment_identity(env)
    receipt=run_receipt.write(ROOT,output,{'original':original,'sources':before,'staged':staged,'binaries':tool,
       'suite':suite,**declaration(suite,output)})
    def unchanged():
        receipt.verify();verify_declaration(json.loads((output/'inputs.json').read_text()),suite,output);kani.require(snapshot()==before,'Tree migration source closure changed');verify_stage(output,suite)
        kani.require(environment_identity(env)==invocation==environment_identity(environment(suite,output)),'Tree migration environment changed')
        creusot.validate_source();kani.require(tool==creusot.validate_binaries(),'Tree migration tools changed')
    print('Tree migration',suite,output,flush=True)
    code=process(output,'run',argv,env);unchanged()
    if suite in ('erasure','full-erasure'):
        erasure_target='proof::checked' if suite=='erasure' else 'full::Drain::<D>::next'
        creusot.require_erasure_rejection((output/'run.log').read_text(),code,erasure_target)
        summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
        kani.require(code==0,'Tree migration translation failed')
        obligations=inventory(output,suite=suite);unchanged();code=process(output,'prove',prove,env);unchanged();obligations.verify()
        summary=validate_creusot(output,suite,code,obligations)
    unchanged()
    seal=checkpoint_seal.capture(output,kind='tree-migration',qualification={'suite':suite,'actual_exit':code,'summary':summary})
    result={'suite':suite,'output':str(output),'seal_sha256':seal,'summary':summary};print(json.dumps(result),flush=True);return result


def body_control():
    original=run_receipt.checkout(ROOT);before=snapshot();output=directory('body-binding');staged=stage(output,'cursor')
    path=output/'src/lib.rs';body=path.read_text();kani.require(body.count('event / 2')==2,'Tree migration body anchor changed')
    path.write_text(body.replace('event / 2','event / 3',1));staged['src/lib.rs']=kani.sha(path)
    tool=creusot.validate_binaries();receipt=run_receipt.write(ROOT,output,{'original':original,'sources':before,'staged':staged,'binaries':tool,'suite':'body-binding','scope':SCOPE})
    try: verify_stage(output,'cursor')
    except RuntimeError as error: kani.require(str(error)=='Tree migration canonical stage changed','Unrelated canonical rejection')
    else: raise RuntimeError('Changed tree migration source admitted')
    receipt.verify();kani.require(snapshot()==before,'Tree migration body source changed')
    seal=checkpoint_seal.capture(output,kind='tree-migration',qualification={'suite':'body-binding','status':'EXPECTED_CANONICAL_BODY_REJECTION'})
    result={'suite':'body-binding','output':str(output),'seal_sha256':seal};print(json.dumps(result),flush=True);return result


def audit(output,seal):
    output=Path(output);data=json.loads((output/'inputs.json').read_text());suite=data['suite'];identity=run_receipt.checkout(ROOT)
    kani.require(data['factory']==identity['factory'] and data['sdk']==identity['sdk'] and data['sources']==snapshot(),'Tree migration audit source changed')
    kani.require(data['original']==identity and data['scope']==scope(suite),'Tree migration original identity/scope changed')
    record=checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    creusot.validate_source();kani.require(data['binaries']==creusot.validate_binaries(),'Tree migration tool drift')
    if suite=='body-binding':
        expected=sources('cursor');expected['src/lib.rs']=expected['src/lib.rs'].replace(b'event / 2',b'event / 3',1)
        verify_files(output,expected)
        kani.require(record['qualification']=={'suite':suite,'status':'EXPECTED_CANONICAL_BODY_REJECTION'},'Wrong tree body seal')
    else:
        verify_stage(output,suite);verify_declaration(data,suite,output);child=json.loads((output/'run-process.json').read_text());verify_process(child,'run',suite,output);translate,prove=creusot_commands()
        kani.require(data['command']==child['command']==list(map(str,translate)) and data['proof_command']==list(map(str,prove)) and data['cwd']==child['cwd']==str(output) and data['environment']==child['environment']==environment_identity(environment(suite,output)),'Tree migration invocation drift')
        if suite in ('erasure','full-erasure'):
            erasure_target='proof::checked' if suite=='erasure' else 'full::Drain::<D>::next'
            creusot.require_erasure_rejection((output/'run.log').read_text(),child['returncode'],erasure_target);summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'};code=child['returncode']
        else:
            kani.require(child['returncode']==0,'Tree migration translation exit changed');creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
            final=json.loads((output/'prove-process.json').read_text());verify_process(final,'prove',suite,output);kani.require(final['command']==list(map(str,prove)) and final['cwd']==str(output) and final['environment']==data['environment'],'Tree migration proof command drift')
            with tempfile.TemporaryDirectory(dir=kani.TEMP) as scratch:
                obligations=inventory(output,scratch=Path(scratch),suite=suite);summary=validate_creusot(output,suite,final['returncode'],obligations);obligations.verify()
            code=final['returncode']
        kani.require(record['qualification']=={'suite':suite,'actual_exit':code,'summary':summary},'Tree migration qualification seal differs')
    kani.require(data['sources']==snapshot() and identity==run_receipt.checkout(ROOT),'Tree migration audit inputs changed')
    checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    print('TREE_MIGRATION_AUDIT_PASS',suite,output,flush=True)


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('all','audit','body-binding',*FULL_SUITES,*CREUSOT_SUITES),nargs='?',default='all')
    parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
    with (kani.TEMP/'.tree-migration.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='audit':
            kani.require(args.output is not None and args.seal_sha256 is not None,'Original output/seal required');audit(args.output,args.seal_sha256)
        elif args.action=='all':
            results=[run(s) for s in (*CREUSOT_SUITES,*FULL_SUITES)];results.append(body_control())
            identity=run_receipt.checkout(ROOT)
            path=kani.TEMP/('tree-migration-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-cohort-'+uuid.uuid4().hex[:8]+'.json')
            path.write_text(json.dumps({'original':identity,'results':results},indent=2)+'\n')
            print('TREE_MIGRATION_COHORT',json.dumps({'path':str(path),'sha256':kani.sha(path),'artifacts':len(results)}),flush=True)
        elif args.action=='body-binding': body_control()
        else: run(args.action)


if __name__=='__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError,ValueError,KeyError,OSError,subprocess.CalledProcessError,BlockingIOError) as error:
        print('Tree migration refused:',error,file=sys.stderr);sys.exit(1)
