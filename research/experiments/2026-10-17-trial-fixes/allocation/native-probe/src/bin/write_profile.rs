//! Native write/capacity controls. No IC instruction or dirty-page inference.
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::object::Object;
use cdk_rsx_store::{
    HybridMemory, Memory, OwnerId, Result, Storage, Store, StoreId, StoreRead, StoreWrite,
    VecMemory,
};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

struct TraceMemory {
    inner: HybridMemory<VecMemory, VecMemory>,
    writes: Rc<RefCell<Vec<(u64, usize)>>>,
}

impl Memory for TraceMemory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn validate_store_id(&self, id: StoreId) -> Result<()> {
        self.inner.validate_store_id(id)
    }
    fn supports_storage(&self, tier: Storage) -> bool {
        self.inner.supports_storage(tier)
    }
    fn storage_len(&self, tier: Storage) -> Result<u64> {
        self.inner.storage_len(tier)
    }
    fn grow_storage(&mut self, tier: Storage, len: u64) -> Result<()> {
        self.inner.grow_storage(tier, len)
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes.borrow_mut().push((at, bytes.len()));
        self.inner.write(at, bytes)
    }
}

fn sequence<const N: usize>(tier: Storage, lengths: &[usize]) -> Result<Value> {
    const OWNER: OwnerId = OwnerId(993);
    let writes = Rc::new(RefCell::new(Vec::new()));
    let mut store = Store::format(TraceMemory {
        inner: HybridMemory::new(VecMemory::new(), VecMemory::new()),
        writes: writes.clone(),
    })?;
    let warmup = store.write(OWNER, |w| w.with_storage(tier, |w| Object::new(w, 1u8)))?;
    store.write(OWNER, |w| warmup.retire(w))?;
    while store.stats()?.retired_resources != 0 {
        store.write(OWNER, |w| w.reclaim_step(32))?;
    }
    let mut value = None;
    let mut previous = None;
    let mut samples = Vec::new();
    for &len in lengths {
        writes.borrow_mut().clear();
        if let Some(saved) = value {
            let saved: Object<BoundedBytes<N>> = saved;
            store.write(OWNER, |w| saved.set(w, BoundedBytes::new(vec![7; len])?))?;
        } else {
            value = Some(store.write(OWNER, |w| {
                w.with_storage(tier, |w| {
                    Object::new(w, BoundedBytes::<N>::new(vec![7; len])?)
                })
            })?);
        }
        let saved = value.unwrap();
        let (meta, requested) = store.read(OWNER, |r| {
            let meta = r.meta(saved.resource())?;
            assert_eq!(saved.get(r)?.as_slice(), vec![7; len]);
            let requested = r.block_len(saved.resource(), meta.root.unwrap())?;
            Ok((meta, requested))
        })?;
        let root = meta.root.unwrap();
        let begin = root.payload_address()?;
        let end = begin + requested;
        let object_bytes = writes
            .borrow()
            .iter()
            .filter(|(at, n)| *at >= begin && *at + *n as u64 <= end)
            .map(|(_, n)| *n)
            .sum::<usize>();
        let all_bytes = writes.borrow().iter().map(|(_, n)| *n).sum::<usize>();
        let mut order = [0];
        store.memory().read(root.offset + 28, &mut order)?;
        samples.push(json!({"actual_len":len,"requested_len":requested,"physical_class":256u64<<order[0],
            "root_changed":Some(root)!=previous,"object_payload_written_bytes":object_bytes,"all_store_written_bytes":all_bytes,
            "allocated_bytes":store.stats()?.allocated_bytes}));
        previous = Some(root);
    }
    Ok(json!({"tier":format!("{tier:?}"),"object_max":N,"samples":samples}))
}

fn main() -> Result<()> {
    let mut runs = Vec::new();
    for tier in [Storage::Retained, Storage::Stable] {
        runs.push(sequence::<1036>(tier, &[508, 772, 961, 1025, 1036])?);
        runs.push(sequence::<4096>(
            tier,
            &[100, 129, 193, 449, 508, 772, 961, 1025, 1985, 4000],
        )?);
    }
    println!("{}",serde_json::to_string_pretty(&json!({"scope":"native public Memory write-byte/capacity control; not IC costs","runs":runs})).unwrap());
    Ok(())
}
