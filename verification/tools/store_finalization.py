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

def context():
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
    publication='fn publish_row(&self,block:Block,value:Row)->Result<&Buffered<Row>> {\n'+typed+'}'
    module='mod hylix { use super::*; use cdk_rsx_engine_hylix::{Block,Codec,HylixValue,Storage,with_storage,with_storage_read}; use std::any::{Any,TypeId};\n'
    module+='include!('+json.dumps(str(PROOFS/'kani/value.rs'))+');\n'+'\n'.join(definitions)
    module+='\nimpl FrameRecords {\n'+finish+'\n'+publication+'\nfn reserve_one(&self){self.entries.borrow_mut().reserve_exact(1); }\n}\n'
    module+='\n#[cfg(kani)] mod proofs { use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for name in ('storage.rs','proofs.rs'):module+='include!('+json.dumps(str(PROOFS/'kani'/name))+');\n'
    module+='}\n}\n'
    source=once(source,complete_item(source,'mod hylix {'),module)
    engine=complete_item(source,'mod cdk_rsx_engine_hylix {')
    context_item=complete_item(engine,'mod context {')
    renamed=re.sub(r'\bACTIVE\b','PROVIDER_ACTIVE',context_item)
    require(re.sub(r'\bPROVIDER_ACTIVE\b','ACTIVE',renamed)==context_item,'private provider TLS alpha-renaming changed')
    context_new=renamed[:-1]+'\ninclude!('+json.dumps(str(PROOFS/'kani/provider_entry.rs'))+');\n}'
    source=once(source,context_item,context_new)
    source=once(source,'pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans};','pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans,context_id}; pub(crate) use context::supplied_entry;')
    old='include!('+json.dumps(str(lower.PROOFS/'kani/scope.rs'))+');'
    source=once(source,old,'include!('+json.dumps(str(PROOFS/'kani/scope.rs'))+');')
    return {'main.rs':(source+'\nfn main() {}\n').encode()},fragments+definitions+[raw_entry,finish,get,tail]

if __name__=='__main__':
    out=kani.TEMP/'store-finalization-prototype';out.mkdir(exist_ok=True)
    files,parts=context()
    for name,data in files.items():(out/name).write_bytes(data)
    print(out)
