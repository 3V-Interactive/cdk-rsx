#!/usr/bin/env python3
"""Complete selected Store finalization with explicit carrier and Storage seams."""
from pathlib import Path
import json
import hashlib
import os
import argparse
import datetime
import fcntl
import subprocess
import sys
import tomllib
import uuid
import checkpoint_seal
import run_receipt
import store_completion as completion
import store_dirty as native_lower
import store_records as lower
import kani
import recorded_process
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/store-finalization'
STORE=lower.STORE
MANIFEST=Path(__file__).with_suffix('.toml')
PREFIX='store-finalization-'
SUITES={
    'clean':'actual_clean_homogeneous_context_naturally_finishes',
    'dirty':'actual_dirty_homogeneous_context_naturally_finishes',
    'pending':'actual_pending_native_owner_precedes_dirty_finalization',
    'reuse':'actual_cache_take_precedes_reuse_and_complete_finish',
    'order-negative':'negative_native_pending_retirement_follows_flush',
    'flush-negative':'negative_complete_finalization_omits_dirty_write',
    'mixed':'actual_mixed_context_flushes_each_snapshot',
    'mixed-negative':'negative_mixed_context_omits_second_write',
}
NEGATIVES={
    'order-negative':'NEGATIVE_CONTROL_STORE_FINALIZATION_LATE_RETIREMENT',
    'flush-negative':'NEGATIVE_CONTROL_STORE_FINALIZATION_OMITTED_FLUSH',
    'mixed-negative':'NEGATIVE_CONTROL_STORE_FINALIZATION_SECOND_UNCHANGED',
}
MIXED=('native64; selected retained-directory Context/Active/execute_write/finish with closed '
       'Carrier enum retaining two separate boxed Row and Stamp buffers, two dirty slots '
       'and one stable neighbor. Reversible exclusive Storage threading, empty pending list, supplied '
       'valid decoded values/keys. Global/std/Any/compiler/TLS models remain explicit lower laws. '
       'No erased-vtable refinement, public guard/admission, actual provider entry, Arena/Nyxus or Wasm/IC theorem.')
SCOPE=('native64; complete selected retained-directory Context/Active/execute_write/finalizer, '
       'source-exact FrameRecords finish and Buffered flush bodies under reversible single Row carrier '
       'Box<dyn BufferedValue> to Box<Buffered<Row>> specialization; thin/dynamic carrier refinement, '
       'Global/std/Any/compiler/TLS models and valid decoded snapshot/key remain explicit lower laws; '
       'no heterogeneous ABI, public guard/decode/admission, actual Arena/Nyxus or Wasm/IC theorem. ')
SCOPES={
    'clean':'Actual unchanged complete execute_write/Context.finish/FrameRecords.finish and natural Context/Box/Vec Drop for one clean snapshot, ordinary success/Err, empty pending. No provider entered.',
    'dirty':'Reversible exclusive Storage parameter threading through complete write/Context/records/flush, one dirty snapshot and exterior two-byte slot, exact one write/drop before supplied provider finish; ordinary success/Err. Actual with_storage/enter/using not claimed.',
    'pending':'Same threaded Storage seam; actual Scope.create and forgotten Detached for one Global native typed module with Box<u8> payload, unit children, actual full pending loop/release/remove/destroy before dirty flush, stable exterior and separately owned Box<u64>. Initial Store has no installed root; not a Hylix Record retirement or recursive tree theorem.',
    'reuse':'Same threaded Storage seam and reversible callback IO argument; actual monomorphized cache take/Any downcast moves one Row before checked fixture deallocation/reissue at same offset/new generation, followed by complete dirty finish and natural cleanup. No Record.into_value/new, real Arena or owning descriptor refinement.',
}
SCOPES['order-negative']=SCOPES['pending']+' Exact false late-retirement observation over the unchanged positive helper.'
SCOPES['flush-negative']=SCOPES['dirty']+' Exact false omitted-write observation over the unchanged positive helper.'

def require(value,message):kani.require(value,'Store finalization: '+message)
def once(source,old,new):
    require(source.count(old)==1,'source anchor changed: '+old)
    return source.replace(old,new)

def publication(tail, kind, mixed):
    """Specialize only the type and, for the pair, the owning variant."""
    require(kind in ('Row','Stamp'),'unknown carrier')
    edits=[('Buffered::<T>',f'Buffered::<{kind}>'),('Buffered<T>',f'Buffered<{kind}>'),
           ('TypeId::of::<T>()',f'TypeId::of::<{kind}>()')]
    if mixed:
        edits.append(('                value,',f'                value: Carrier::{kind}(value),'))
    typed=tail
    for old,new in edits:
        typed=once(typed,old,new)
    recovered=typed
    for old,new in reversed(edits):
        recovered=once(recovered,new,old)
    require(recovered==tail,'publication specialization not reversible')
    return f'fn publish_{kind.lower()}(&self,block:Block,value:{kind})->Result<&Buffered<{kind}>> {{\n'+typed+'}'

def context(suite='pending'):
    require(suite in SUITES,'unknown suite')
    source,fragments=lower.context()
    original=(STORE/'hylix.rs').read_text()
    definitions=[complete_item(original,a) for a in (
        'fn failure(', '#[derive(Default)]\npub(crate) struct FrameRecords', 'struct FrameEntry {',
        'trait BufferedValue {','struct Buffered<T:','impl<T: HylixValue> BufferedValue for Buffered<T>')]
    raw_entry=definitions[2]
    mixed=suite in ('mixed','mixed-negative')
    carrier='value: Carrier' if mixed else 'value: Box<Buffered<Row>>'
    definitions[2]=once(raw_entry,'value: Box<dyn BufferedValue>',carrier)
    require(once(definitions[2],carrier,'value: Box<dyn BufferedValue>')==raw_entry,'carrier erasure changed')
    methods=complete_item(original,'impl FrameRecords {')
    finish=complete_item(methods,'pub(crate) fn finish(')
    get=complete_item(methods,'fn get<T: HylixValue>')
    anchor='        let value = with_storage_read(|storage| load(storage, block)).map_err(failure)?;\n'
    require(get.count(anchor)==1,'decoded publication source changed')
    tail=get[get.index(anchor)+len(anchor):get.rfind('}')]
    take=complete_item(methods,'fn take<T: HylixValue>')
    take_row=once(take,'fn take<T: HylixValue>','fn take_row')
    for old,new in [('Option<T>','Option<Row>'),('TypeId::of::<T>()','TypeId::of::<Row>()'),('downcast::<Buffered<T>>()','downcast::<Buffered<Row>>()')]:take_row=once(take_row,old,new)
    restored=take_row.replace('fn take_row','fn take<T: HylixValue>').replace('Option<Row>','Option<T>').replace('TypeId::of::<Row>()','TypeId::of::<T>()').replace('downcast::<Buffered<Row>>()','downcast::<Buffered<T>>()')
    require(restored==take,'take carrier specialization not reversible')
    module='mod hylix { use super::*; use cdk_rsx_engine_hylix::{Block,Codec,HylixValue,Storage,with_storage,with_storage_read}; use std::any::{Any,TypeId};\n'
    module+='include!('+json.dumps(str(PROOFS/'kani/value.rs'))+');\ninclude!('+json.dumps(str(PROOFS/'kani/native_owner.rs'))+');\n'
    finish_in=once(finish,'fn finish(&self)','fn finish_in(&self,storage:&mut dyn Storage)')
    finish_in=once(finish_in,'entry.value.flush(entry.block)?','entry.value.flush_in(entry.block,storage)?')
    recovered=finish_in.replace('fn finish_in(&self,storage:&mut dyn Storage)','fn finish(&self)').replace('entry.value.flush_in(entry.block,storage)?','entry.value.flush(entry.block)?')
    require(recovered==finish,'finish Storage threading not reversible')
    flush=complete_item(definitions[5],'fn flush(')
    flush_in=once(flush,'fn flush(&self, block: Block)','fn flush_in(&self, block: Block, storage:&mut dyn Storage)')
    flush_in=once(flush_in,'with_storage(|storage| storage.write(block, 0, bytes))','storage.write(block, 0, bytes)')
    require(flush_in.replace('fn flush_in(&self, block: Block, storage:&mut dyn Storage)','fn flush(&self, block: Block)').replace('storage.write(block, 0, bytes)','with_storage(|storage| storage.write(block, 0, bytes))')==flush,'flush Storage threading not reversible')
    if mixed:
        module+='include!('+json.dumps(str(PROOFS/'kani/carrier.rs'))+');\n'
        callers=publication(tail,'Row',True)+'\n'+publication(tail,'Stamp',True)
        includes=('storage.rs','mixed.rs')
    else:
        callers=take_row+'\n'+publication(tail,'Row',False)+'\nfn reserve_one(&self){self.entries.borrow_mut().reserve_exact(1); }'
        includes=('storage.rs','support.rs','negative.rs' if suite.endswith('-negative') else 'positive.rs')
    module+='\n'.join(definitions)+'\nimpl FrameRecords {\n'+finish+'\n'+finish_in+'\n'+callers+'\n}\n'
    module+='\nimpl<T:HylixValue> Buffered<T> {\n'+flush_in+'\n}\n'
    module+='\n#[cfg(kani)] mod proofs { use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for name in includes:module+='include!('+json.dumps(str(PROOFS/'kani'/name))+');\n'
    module+='}\n}\n'
    source=once(source,complete_item(source,'mod hylix {'),module)
    source=once(source,'pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans};','pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans,context_id};')
    old='include!('+json.dumps(str(lower.PROOFS/'kani/scope.rs'))+');'
    source=once(source,old,'')
    actual_scope=(STORE/'scope.rs').read_text()
    context_finish=complete_item(complete_item(actual_scope,"impl<'i> Context<'i>"),'    fn finish(&self)')
    context_in=once(context_finish,'fn finish(&self)','fn finish_in(&self,storage:&mut dyn cdk_rsx_engine_hylix::Storage)')
    context_in=once(context_in,'self.records.finish()','self.records.finish_in(storage)')
    require(context_in.replace('fn finish_in(&self,storage:&mut dyn cdk_rsx_engine_hylix::Storage)','fn finish(&self)').replace('self.records.finish_in(storage)','self.records.finish()')==context_finish,'Context Storage threading not reversible')
    execute=complete_item(actual_scope,'pub(crate) fn execute_write<R>')
    execute_in=once(execute,'pub(crate) fn execute_write<R>','pub(crate) fn execute_write_in<R>')
    execute_in=once(execute_in,'    store: &Store,','    store: &Store,\n    storage:&mut dyn cdk_rsx_engine_hylix::Storage,')
    execute_in=once(execute_in,'cx.finish();','cx.finish_in(storage);')
    require(execute_in.replace('pub(crate) fn execute_write_in<R>','pub(crate) fn execute_write<R>').replace('    store: &Store,\n    storage:&mut dyn cdk_rsx_engine_hylix::Storage,','    store: &Store,').replace('cx.finish_in(storage);','cx.finish();')==execute,'execute Storage threading not reversible')
    execute_io=once(execute_in,'fn execute_write_in<R>','fn execute_write_io<R>')
    execute_io=once(execute_io,"f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>","f: impl for<'s> FnOnce(&Scope<'s>, &mut dyn cdk_rsx_engine_hylix::Storage) -> Result<R>")
    execute_io=once(execute_io,'    });\n    cx.finish_in(storage);','    },storage);\n    cx.finish_in(storage);')
    restored=execute_io.replace('fn execute_write_io<R>','fn execute_write_in<R>').replace("f: impl for<'s> FnOnce(&Scope<'s>, &mut dyn cdk_rsx_engine_hylix::Storage) -> Result<R>","f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>").replace('    },storage);\n    cx.finish_in(storage);','    });\n    cx.finish_in(storage);')
    require(restored==execute_in,'callback capability threading not reversible')
    scope_module=complete_item(source,'mod scope {')
    source=once(source,scope_module,scope_module[:-1]+"\nimpl<'i> Context<'i> {\n"+context_in+'\n}\n'+execute_in+'\n'+execute_io+'\n}')
    return {'main.rs':(source+'\nfn main() {}\n').encode()},fragments+definitions+[raw_entry,finish,get,tail,flush,context_finish,execute,take]


def scope(suite):
    require(suite in SUITES,'unknown suite')
    if suite=='mixed':return MIXED
    if suite=='mixed-negative':return MIXED+' Exact false observation that the second slot remains unchanged.'
    return SCOPE+SCOPES[suite]

def pin():return tomllib.loads(MANIFEST.read_text())

def manifest():
    data=pin()
    physical={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.rglob('*') if p.is_file() or p.is_symlink()}
    require(set(data['files'])==set(physical),'authored proof population differs')
    for name,path in physical.items():
        require(run_receipt.regular(path) and kani.sha(path)==data['files'][name],'authored proof pins differ')
    for name,digest in data['products'].items():require(run_receipt.regular(ROOT/name) and kani.sha(ROOT/name)==digest,'production source pin differs')
    kani.kani_obligations.manifest_obligations(data)
    return data

def inputs():
    return list(dict.fromkeys([*lower.sources(),Path(__file__),MANIFEST,*sorted(PROOFS.rglob('*.rs'))]))

def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}

def register():
    for suite,name in SUITES.items():kani.EXPECTED_HARNESSES[PREFIX+suite]={'hylix::proofs::'+name}
    for suite,name in NEGATIVES.items():kani.NEGATIVE_CONTROLS[PREFIX+suite]=name

def directory(label):
    path=kani.TEMP/(PREFIX+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);path.mkdir();return path

def environment():
    env=completion.recorded_environment()
    env['CARGO_HOME']=str(kani.TEMP/'store-finalization-kani-cargo-home')
    return env

def command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','hylix::proofs::'+SUITES[suite],'--cbmc-args','--unwindset','memcmp.0:36']))

def files(suite):
    require(suite in SUITES,'unknown suite')
    manifest()
    return context(suite)[0]

def verify_stage(output,suite):
    require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==data for n,data in files(suite).items()),'canonical stage differs')

def validate(output,suite,code):
    return validate_report(json.loads((output/'result.json').read_text()),suite,code)

def validate_report(report,suite,code):
    register();data=manifest()
    summary=kani.validate_report(report,PREFIX+suite,code,manifest=data)
    if suite in NEGATIVES:
        inventory=kani.kani_obligations.required(PREFIX+suite,{'hylix::proofs::'+SUITES[suite]},manifest=data)
        expected=[o for rows in inventory.values() for o in rows if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))]
        failed=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
        require(len(expected)==len(failed)==1 and kani.kani_obligations.check_identity(failed[0])==expected[0],'negative failed outside its designated assertion')
    return summary

def declaration(output,suite,identity,tools,staged,control=None):
    inventory=kani.kani_obligations.required(PREFIX+suite,{'hylix::proofs::'+SUITES[suite]},manifest=manifest())
    return {**identity,'sources':snapshot(),'staged':{n:hashlib.sha256(data).hexdigest() for n,data in staged.items()},'binaries':tools,'suite':suite,'scope':scope(suite),'control':control,'source_fragments':[hashlib.sha256(x.encode()).hexdigest() for x in context(suite)[1]],'command':command(output,suite),'cwd':str(output),'environment':environment(),'manifest_sha256':kani.sha(MANIFEST),'harness_timeout_seconds':90,'outer_timeout_seconds':180,'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}}

def run(suite):
    register();identity=run_receipt.checkout(ROOT);manifest();before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT)==identity,'checkout changed during authentication')
    out=directory(suite);staged=files(suite)
    for name,data in staged.items():(out/name).write_bytes(data)
    data=declaration(out,suite,identity,tools,staged);receipt=run_receipt.write(ROOT,out,data)
    print('STORE_FINALIZATION_RUN',suite,out,flush=True)
    code=recorded_process.run(out,'run',data['command'],data['environment'],180,description='Store finalization')
    receipt.verify();require(snapshot()==before,'source changed during producer');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
    kani.validate_diagnostics((out/'run.log').read_text());summary=validate(out,suite,code)
    qualification={'suite':suite,'exit':code,'summary':summary}
    seal=checkpoint_seal.capture(out,kind=PREFIX+'kani',qualification=qualification)
    print('STORE_FINALIZATION_PASS',suite,out,seal,flush=True);return out,seal

def control_files(kind):
    values=files('pending');source=values['main.rs'].decode()
    if kind=='order':
        selected=complete_item(source,'    fn finish_in(&self,storage:&mut dyn cdk_rsx_engine_hylix::Storage)')
        line='        self.records.finish_in(storage).unwrap_or_else(|e| fatal(e));\n'
        changed=once(selected,line,'');changed=once(changed,'        loop {',line+'        loop {')
    else:
        require(kind=='flush','unknown control')
        selected=complete_item(source,'fn flush_in(&self, block: Block, storage:&mut dyn Storage)')
        changed=once(selected,'storage.write(block, 0, bytes)','Ok(())')
    return {'main.rs':once(source,selected,changed).encode()}

def body_control(kind):
    identity=run_receipt.checkout(ROOT);manifest();before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    out=directory(kind+'-body');staged=control_files(kind)
    for name,data in staged.items():(out/name).write_bytes(data)
    metadata=declaration(out,'pending',identity,tools,staged,kind);receipt=run_receipt.write(ROOT,out,metadata)
    try:verify_stage(out,'pending')
    except RuntimeError as error:require(str(error)=='Store finalization: canonical stage differs','unrelated source rejection')
    else:raise RuntimeError('modified finalizer was admitted')
    receipt.verify();require(snapshot()==before,'control source changed')
    seal=checkpoint_seal.capture(out,kind=PREFIX+'body',qualification={'control':kind,'status':'EXPECTED_SOURCE_REJECTION'})
    print('STORE_FINALIZATION_BODY_REJECTED',kind,out,seal,flush=True);return out,seal

def audit(output,seal):
    out=Path(output);metadata=json.loads((out/'inputs.json').read_text())
    if metadata.get('suite')=='native':return native_lower.native_audit(out,seal)
    register();identity=run_receipt.checkout(ROOT);manifest();tools=kani.kani_install.capture(kani.TEMP)
    record=checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=tools)
    suite=metadata['suite'];control=metadata['control'];staged=files(suite) if control is None else control_files(control)
    require(metadata==declaration(out,suite,identity,tools,staged,control),'audited declaration differs')
    require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==data for n,data in staged.items()),'audited stage differs')
    if control is not None:
        require(record['kind']==PREFIX+'body' and record['qualification']=={'control':control,'status':'EXPECTED_SOURCE_REJECTION'},'audited body qualification differs')
        try:verify_stage(out,'pending')
        except RuntimeError as error:require(str(error)=='Store finalization: canonical stage differs','wrong audited body rejection')
        else:raise RuntimeError('audited changed finalizer was admitted')
    else:
        verify_stage(out,suite);code=recorded_process.verify(out,'run',command(out,suite),180,environment(),description='Store finalization')
        kani.validate_diagnostics((out/'run.log').read_text());summary=validate(out,suite,code)
        require(record['kind']==PREFIX+'kani' and record['qualification']=={'suite':suite,'exit':code,'summary':summary},'audited formal qualification differs')
    require(run_receipt.checkout(ROOT)==identity,'audited checkout changed');checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=tools)
    print('STORE_FINALIZATION_AUDIT_PASS',suite,control,out,flush=True)

def main():
    # Imported native producers do not execute their own __main__ environment
    # setup. Keep CLI production and independent audit on the same closed base.
    os.environ.clear();os.environ.update(native_lower.BASE_ENVIRONMENT)
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('all','audit','native','order-body','flush-body',*SUITES),nargs='?',default='all');parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');a=parser.parse_args()
    with (kani.TEMP/'.store-finalization.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.action=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output and seal');audit(a.output,a.seal_sha256);return
        if a.action=='native':native_lower.native_run();return
        if a.action.endswith('-body'):body_control(a.action[:-5]);return
        outputs=[run(s) for s in SUITES] if a.action=='all' else [run(a.action)]
        if a.action=='all':
            outputs.extend(body_control(k) for k in ('order','flush'));outputs.append(native_lower.native_run())
            path=directory('cohort')/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(p),'seal_sha256':h} for p,h in outputs]},indent=2)+'\n');print('STORE_FINALIZATION_COHORT',path,kani.sha(path),flush=True)

if __name__=='__main__':
    try:main()
    except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as e:print('Store finalization refused:',e,file=sys.stderr);sys.exit(1)
