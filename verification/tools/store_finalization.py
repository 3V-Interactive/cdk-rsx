#!/usr/bin/env python3
"""Complete actual Store/provider finalization under a homogeneous carrier refinement."""
from pathlib import Path
import json
import hashlib
import re
import store_records as lower
import kani
from provider_resource import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/store-finalization'
STORE=lower.STORE

def require(value,message):kani.require(value,'Store finalization: '+message)
def once(source,old,new):
    require(source.count(old)==1,'source anchor changed: '+old)
    return source.replace(old,new)

def context(suite='pending'):
    source,fragments=lower.context()
    original=(STORE/'hylix.rs').read_text()
    definitions=[complete_item(original,a) for a in (
        'fn failure(', '#[derive(Default)]\npub(crate) struct FrameRecords', 'struct FrameEntry {',
        'trait BufferedValue {','struct Buffered<T:','impl<T: HylixValue> BufferedValue for Buffered<T>')]
    raw_entry=definitions[2]
    definitions[2]=once(raw_entry,'value: Box<dyn BufferedValue>','value: Box<Buffered<Row>>')
    require(definitions[2].replace('value: Box<Buffered<Row>>','value: Box<dyn BufferedValue>')==raw_entry,'carrier erasure changed')
    methods=complete_item(original,'impl FrameRecords {')
    finish=complete_item(methods,'pub(crate) fn finish(')
    get=complete_item(methods,'fn get<T: HylixValue>')
    anchor='        let value = with_storage_read(|storage| load(storage, block)).map_err(failure)?;\n'
    require(get.count(anchor)==1,'decoded publication source changed')
    tail=get[get.index(anchor)+len(anchor):get.rfind('}')]
    typed=tail.replace('Buffered::<T>','Buffered::<Row>').replace('Buffered<T>','Buffered<Row>').replace('TypeId::of::<T>()','TypeId::of::<Row>()')
    recovered=typed.replace('Buffered::<Row>','Buffered::<T>').replace('Buffered<Row>','Buffered<T>').replace('TypeId::of::<Row>()','TypeId::of::<T>()')
    require(recovered==tail,'publication specialization not reversible')
    take=complete_item(methods,'fn take<T: HylixValue>')
    take_row=once(take,'fn take<T: HylixValue>','fn take_row')
    for old,new in [('Option<T>','Option<Row>'),('TypeId::of::<T>()','TypeId::of::<Row>()'),('downcast::<Buffered<T>>()','downcast::<Buffered<Row>>()')]:take_row=once(take_row,old,new)
    restored=take_row.replace('fn take_row','fn take<T: HylixValue>').replace('Option<Row>','Option<T>').replace('TypeId::of::<Row>()','TypeId::of::<T>()').replace('downcast::<Buffered<Row>>()','downcast::<Buffered<T>>()')
    require(restored==take,'take carrier specialization not reversible')
    publication='fn publish_row(&self,block:Block,value:Row)->Result<&Buffered<Row>> {\n'+typed+'}'
    module='mod hylix { use super::*; use cdk_rsx_engine_hylix::{Block,Codec,HylixValue,Storage,with_storage,with_storage_read}; use std::any::{Any,TypeId};\n'
    module+='include!('+json.dumps(str(PROOFS/'kani/value.rs'))+');\ninclude!('+json.dumps(str(PROOFS/'kani/native_owner.rs'))+');\n'+'\n'.join(definitions)
    finish_in=once(finish,'fn finish(&self)','fn finish_in(&self,storage:&mut dyn Storage)')
    finish_in=once(finish_in,'entry.value.flush(entry.block)?','entry.value.flush_in(entry.block,storage)?')
    recovered=finish_in.replace('fn finish_in(&self,storage:&mut dyn Storage)','fn finish(&self)').replace('entry.value.flush_in(entry.block,storage)?','entry.value.flush(entry.block)?')
    require(recovered==finish,'finish Storage threading not reversible')
    flush=complete_item(definitions[5],'fn flush(')
    flush_in=once(flush,'fn flush(&self, block: Block)','fn flush_in(&self, block: Block, storage:&mut dyn Storage)')
    flush_in=once(flush_in,'with_storage(|storage| storage.write(block, 0, bytes))','storage.write(block, 0, bytes)')
    require(flush_in.replace('fn flush_in(&self, block: Block, storage:&mut dyn Storage)','fn flush(&self, block: Block)').replace('storage.write(block, 0, bytes)','with_storage(|storage| storage.write(block, 0, bytes))')==flush,'flush Storage threading not reversible')
    module+='\nimpl FrameRecords {\n'+finish+'\n'+finish_in+'\n'+take_row+'\n'+publication+'\nfn reserve_one(&self){self.entries.borrow_mut().reserve_exact(1); }\n}\n'
    module+='\nimpl<T:HylixValue> Buffered<T> {\n'+flush_in+'\n}\n'
    module+='\n#[cfg(kani)] mod proofs { use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for name in ('storage.rs','support.rs','provider_frontier.rs' if suite=='provider-research' else 'negative.rs' if suite.endswith('-negative') else 'positive.rs'):module+='include!('+json.dumps(str(PROOFS/'kani'/name))+');\n'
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

if __name__=='__main__':
    out=kani.TEMP/'store-finalization-prototype';out.mkdir(exist_ok=True)
    files,parts=context()
    for name,data in files.items():(out/name).write_bytes(data)
    print(out)
