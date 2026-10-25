mod root;
mod service;
use cdk_rsx_store::{HybridMemory, Memory, Result, Storage, Store, StoreId, VecMemory};
use std::{cell::RefCell, rc::Rc};
use serde_json::{Value, json};

struct TraceMemory {
    inner: HybridMemory<VecMemory, VecMemory>,
    events: Rc<RefCell<Vec<Value>>>,
}
impl Memory for TraceMemory {
    fn fresh_store_id(&self) -> Result<StoreId> { self.inner.fresh_store_id() }
    fn validate_store_id(&self, id: StoreId) -> Result<()> { self.inner.validate_store_id(id) }
    fn supports_storage(&self, tier: Storage) -> bool { self.inner.supports_storage(tier) }
    fn storage_len(&self, tier: Storage) -> Result<u64> { self.inner.storage_len(tier) }
    fn grow_storage(&mut self, tier: Storage, len: u64) -> Result<()> { self.inner.grow_storage(tier, len) }
    fn len(&self) -> u64 { self.inner.len() }
    fn grow_to(&mut self, len: u64) -> Result<()> { self.inner.grow_to(len) }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(at, out)?;
        self.events.borrow_mut().push(json!({"kind":"read", "at":at,"len":out.len(),
            "bytes": if out.len() <= 64 { Some(out) } else { None }}));
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.events.borrow_mut().push(json!({"kind":"write", "at":at,"len":bytes.len(),
            "bytes": if bytes.len() <= 64 { Some(bytes) } else { None }}));
        self.inner.write(at, bytes)
    }
}
fn main() -> Result<()> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut store = Store::format(TraceMemory {
        inner: HybridMemory::new(VecMemory::new(), VecMemory::new()), events: events.clone(),
    })?;
    let root = cdk_rsx_store::module::initialize_actor::<root::memory::current::Memory, _>(
        &mut store, |tx| root::memory::current::new(tx, 10000))?;
    let actor = root::bind(&store, root)?;
    let mut populate = map_bench_protocol::api::Request::new("set");
    populate.bytes = vec![7; 10000];
    actor.update(&mut store, |app| app.api_write(&populate))?;
    let allocation_before = root::diagnostics(&store, &root)?;
    let allocated_before = store.stats()?.allocated_bytes;
    events.borrow_mut().clear();
    actor.update(&mut store, |app| app.api_write(&map_bench_protocol::api::Request::new("set")))?;
    let measured = events.borrow().clone();
    let allocation_after = root::diagnostics(&store, &root)?;
    println!("{}", serde_json::to_string_pretty(&json!({
        "scope":"native Store byte-address trace using exact benchmark root/service contracts; no IC charge attribution",
        "allocation_before":allocation_before,"allocation_after":allocation_after,
        "allocated_before":allocated_before,"allocated_after":store.stats()?.allocated_bytes,
        "events":measured,
    })).unwrap());
    Ok(())
}
