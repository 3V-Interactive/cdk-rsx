//! Native backing-request trace, not an IC instruction or page-fault model.
use cdk_rsx_store::binding::{Access, Actor, MutAccess};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Error, HybridMemory, Memory, MemoryContract, Persistent, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const SIZE: u64 = 100_000;
const BASELINE: &str = "0ad1dd5d2ebc913f440fab974686982b75f28477";

#[derive(Clone, Default)]
struct Trace(Rc<RefCell<Option<Vec<Event>>>>);
struct Event {
    bank: &'static str,
    access: &'static str,
    offset: u64,
    len: usize,
}
impl Trace {
    fn begin(&self) {
        assert!(self.0.borrow().is_none());
        *self.0.borrow_mut() = Some(Vec::new());
    }
    fn record(&self, bank: &'static str, access: &'static str, offset: u64, len: usize) {
        if let Some(events) = self.0.borrow_mut().as_mut() {
            events.push(Event {
                bank,
                access,
                offset,
                len,
            });
        }
    }
    fn end(&self) -> Vec<Event> {
        self.0.borrow_mut().take().expect("active trace")
    }
}

struct TracingMemory {
    inner: VecMemory,
    bank: &'static str,
    direct: bool,
    trace: Trace,
}
impl Memory for TracingMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.trace.record(self.bank, "read_copy", offset, out.len());
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        assert!(
            self.trace.0.borrow().is_none(),
            "read sample must not write"
        );
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if self.direct {
            self.trace.record(self.bank, "with_bytes_lend", offset, len);
            let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
            let end = start.checked_add(len).ok_or(Error::Bounds)?;
            f(self.inner.as_bytes().get(start..end).ok_or(Error::Bounds)?)
        } else {
            self.trace.record(self.bank, "with_bytes_copy", offset, len);
            scratch.resize(len, 0);
            // Call the inner backend directly: one actual copy, one trace event.
            self.inner.read(offset, scratch)?;
            f(scratch)
        }
    }
}
type Backing = HybridMemory<TracingMemory, TracingMemory>;
fn store() -> Result<(Store<Backing>, Trace)> {
    let trace = Trace::default();
    let backend = |bank, direct| TracingMemory {
        inner: VecMemory::new(),
        bank,
        direct,
        trace: trace.clone(),
    };
    Ok((
        Store::format(HybridMemory::new(
            backend("retained", true),
            backend("stable", false),
        ))?,
        trace,
    ))
}

// Mirrors bench/common/map_memory/v1.rs, including the unused scratch attachment.
mod map_service {
    use super::*;
    use cdk_rsx_collections::map::Map;
    pub mod memory {
        use super::*;
        pub mod v1 {
            use super::*;
            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(in crate::map_service) entries: Map<u64, u64>,
                pub(in crate::map_service) scratch: Option<Map<u64, u64>>,
            }
            #[derive(Clone, Copy, Persistent)]
            #[persistent(transparent)]
            pub struct MemoryHandle {
                pub(in crate::map_service) inner: ModuleRef<Memory>,
            }
            pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
                Ok(MemoryHandle {
                    inner: ModuleRef::new_in(tx, storage, |tx| {
                        Ok(Memory {
                            entries: Map::new(tx)?,
                            scratch: None,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;
    #[derive(Bindings)]
    pub struct Bench {
        memory: cdk_rsx_store::binding::Memory<Mem::Memory>,
    }
    impl<A: Access> BenchView<'_, A> {
        pub fn get(&self, keys: &[u64]) -> Result<Vec<Option<u64>>> {
            // api_read projects once for the complete request, then loops.
            let entries = self.memory.entries()?;
            let mut out = Vec::new();
            for key in keys {
                out.push(entries.get(key)?);
            }
            Ok(out)
        }
    }
    impl<A: MutAccess> BenchView<'_, A> {
        pub fn fill(&self, keys: &[u64]) -> Result<()> {
            // endpoints.rs fill keeps all 64-key chunks in one 512-key scope.
            // map_service::put projects the collection separately for each key.
            for batch in keys.chunks(64) {
                for key in batch {
                    self.memory.entries()?.put(*key, ordinal(*key))?;
                }
            }
            Ok(())
        }
    }
}
mod map_root {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory {
            pub(super) bench: map_service::memory::v1::MemoryHandle,
        }
    }
    pub fn create(
        store: &mut Store<Backing>,
        storage: Storage,
    ) -> Result<Actor<v1::Memory, map_service::Bench>> {
        let root = Module::create(store, |tx| {
            Ok(v1::Memory {
                bench: map_service::memory::v1::new(tx, storage)?,
            })
        })?;
        Actor::bind(store, root, |_, saved| {
            Ok(map_service::Bench::bind(saved.bench))
        })
    }
}

// Separate HashMap graph mirrors bench/hash-map/src/service/memory/v1.rs.
mod service {
    use super::*;
    use cdk_rsx_collections::HashMap;
    pub mod memory {
        use super::*;
        pub mod v1 {
            use super::*;
            #[derive(Persistent, MemoryContract)]
            pub(in crate::service) struct Memory {
                pub(in crate::service) data: HashMap<u64, u64>,
                pub(in crate::service) scratch: Option<HashMap<u64, u64>>,
            }
            #[derive(Clone, Copy, Persistent)]
            #[persistent(transparent)]
            pub struct MemoryHandle {
                pub(in crate::service) inner: ModuleRef<Memory>,
            }
            pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
                Ok(MemoryHandle {
                    inner: ModuleRef::new_in(tx, storage, |tx| {
                        let data = HashMap::new(tx)?;
                        assert_eq!(tx.storage(data.id())?, storage);
                        Ok(Memory {
                            data,
                            scratch: None,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;
    #[derive(Bindings)]
    pub struct Bench {
        memory: cdk_rsx_store::binding::Memory<Mem::Memory>,
    }
    impl<A: Access> BenchView<'_, A>
    where
        A::Reader: Sized,
    {
        pub fn get(&self, keys: &[u64]) -> Result<Vec<Option<u64>>> {
            let data = self.memory.data()?;
            let mut out = Vec::new();
            for key in keys {
                out.push(data.get(key)?);
            }
            Ok(out)
        }
    }
    impl<A: MutAccess> BenchView<'_, A>
    where
        A::Reader: Sized,
        A::Writer: Sized,
    {
        pub fn fill(&self, keys: &[u64]) -> Result<()> {
            let data = self.memory.data()?;
            for key in keys {
                data.put(*key, *key)?;
            }
            Ok(())
        }
    }
}
mod hash_root {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory {
            pub bench: service::memory::v1::MemoryHandle,
        }
    }
    pub fn create(
        store: &mut Store<Backing>,
        storage: Storage,
    ) -> Result<Actor<v1::Memory, service::Bench>> {
        let root = Module::create(store, |tx| {
            let bench = service::memory::v1::new(tx, storage)?;
            cdk_rsx_store::Codec::visit_references(&bench, &mut |id| {
                assert_eq!(tx.storage(id).unwrap(), storage);
            });
            Ok(v1::Memory { bench })
        })?;
        Actor::bind(store, root, |_, saved| {
            Ok(service::Bench::bind(saved.bench))
        })
    }
}

// Exact protocol functions, avoiding Candid/endpoint dependencies in this tool.
fn key_of(n: u64) -> u64 {
    n / 2 + if n.is_multiple_of(2) { 0 } else { 1 << 63 }
}
fn ordinal(key: u64) -> u64 {
    if key < 1 << 63 {
        key * 2
    } else {
        (key - (1 << 63)) * 2 + 1
    }
}
fn shuffled(size: u64) -> Vec<u64> {
    let mut keys: Vec<_> = (0..size).map(key_of).collect();
    let mut i = keys.len();
    let mut random = 0x617368u32;
    while i > 1 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = random as usize % i;
        i -= 1;
        keys.swap(i, j);
    }
    keys
}
fn spread() -> Vec<u64> {
    (0..32).map(|i| i * (SIZE - 1) / 31).collect()
}

// Each pair is [zero-based backing bucket, bytes overlapping this request].
fn buckets(offset: u64, len: usize, width: u64) -> Vec<[u64; 2]> {
    if len == 0 {
        return Vec::new();
    }
    let end = offset.checked_add(len as u64).expect("bounded range");
    (offset / width..=(end - 1) / width)
        .map(|bucket| {
            [
                bucket,
                end.min((bucket + 1) * width) - offset.max(bucket * width),
            ]
        })
        .collect()
}
fn report(
    kind: &str,
    storage: Storage,
    name: &str,
    keys: &[u64],
    values: &[Option<u64>],
    events: Vec<Event>,
) {
    let placement = if storage == Storage::Retained {
        "retained"
    } else {
        "stable"
    };
    let values: Vec<_> = values
        .iter()
        .map(|value| value.expect("populated hit"))
        .collect();
    println!(
        "{{\"type\":\"case\",\"kind\":\"{kind}\",\"placement\":\"{placement}\",\"case\":\"{name}\",\"size\":{SIZE},\"keys\":{keys:?},\"values\":{values:?},\"events\":{}}}",
        events.len()
    );
    for (order, event) in events.iter().enumerate() {
        println!(
            "{{\"type\":\"request\",\"order\":{order},\"bank\":\"{}\",\"access\":\"{}\",\"offset\":{},\"length\":{},\"overlap_4k\":{:?},\"membership_64k\":{:?}}}",
            event.bank,
            event.access,
            event.offset,
            event.len,
            buckets(event.offset, event.len, 4096),
            buckets(event.offset, event.len, 65536)
        );
    }
    for bank in ["retained", "stable"] {
        let mut visits = BTreeMap::<u64, u64>::new();
        let mut members = BTreeSet::new();
        let mut counts = BTreeMap::<&str, (usize, usize)>::new();
        for event in events.iter().filter(|event| event.bank == bank) {
            let count = counts.entry(event.access).or_default();
            count.0 += 1;
            count.1 += event.len;
            for [bucket, _] in buckets(event.offset, event.len, 4096) {
                *visits.entry(bucket).or_default() += 1;
            }
            for [bucket, _] in buckets(event.offset, event.len, 65536) {
                members.insert(bucket);
            }
        }
        let visits: Vec<_> = visits
            .into_iter()
            .map(|(bucket, requests)| [bucket, requests])
            .collect();
        let members: Vec<_> = members.into_iter().collect();
        println!(
            "{{\"type\":\"bank_summary\",\"bank\":\"{bank}\",\"bucket_4k_request_counts\":{visits:?},\"buckets_64k\":{members:?}}}"
        );
        for (access, (requests, bytes)) in counts {
            println!(
                "{{\"type\":\"access_summary\",\"bank\":\"{bank}\",\"access\":\"{access}\",\"requests\":{requests},\"requested_bytes\":{bytes}}}"
            );
        }
    }
}

fn run_map(storage: Storage) -> Result<()> {
    let (mut store, trace) = store()?;
    let actor = map_root::create(&mut store, storage)?;
    let population = shuffled(SIZE);
    for keys in population.chunks(512) {
        actor.update(&mut store, |app| app.fill(keys))?;
    }
    // Untimed verification follows the ordinary runner's Map key sequence.
    for keys in population.chunks(512) {
        assert_eq!(
            actor.read(&store, |app| app.get(keys))?,
            keys.iter()
                .map(|key| Some(ordinal(*key)))
                .collect::<Vec<_>>()
        );
    }
    for (name, keys) in [
        ("get_hit_single", vec![key_of(SIZE / 2)]),
        (
            "get_hit_batch32",
            spread().into_iter().map(key_of).collect(),
        ),
    ] {
        trace.begin();
        let values = actor.read(&store, |app| app.get(&keys))?;
        let events = trace.end();
        assert_eq!(
            values,
            keys.iter()
                .map(|key| Some(ordinal(*key)))
                .collect::<Vec<_>>()
        );
        report("map", storage, name, &keys, &values, events);
    }
    Ok(())
}
fn run_hash(storage: Storage) -> Result<()> {
    let (mut store, trace) = store()?;
    let actor = hash_root::create(&mut store, storage)?;
    // initial_requests("hash-map", size): shuffle full-width keys, then ordinal.
    let population: Vec<_> = shuffled(SIZE).into_iter().map(ordinal).collect();
    for keys in population.chunks(512) {
        actor.update(&mut store, |app| app.fill(keys))?;
    }
    for start in (0..SIZE).step_by(512) {
        let keys: Vec<_> = (start..SIZE.min(start + 512)).collect();
        assert_eq!(
            actor.read(&store, |app| app.get(&keys))?,
            keys.iter().copied().map(Some).collect::<Vec<_>>()
        );
    }
    for (name, keys) in [
        ("get_hit_single", vec![SIZE / 2]),
        ("get_hit_batch32", spread()),
    ] {
        trace.begin();
        let values = actor.read(&store, |app| app.get(&keys))?;
        let events = trace.end();
        assert_eq!(values, keys.iter().copied().map(Some).collect::<Vec<_>>());
        report("hash-map", storage, name, &keys, &values, events);
    }
    Ok(())
}
fn main() -> Result<()> {
    println!(
        "{{\"type\":\"diagnostic\",\"baseline_commit\":\"{BASELINE}\",\"matched_ic_run\":\"2026-10-17-045958\",\"model\":\"native backing offsets; no charged IC region or instruction inference\",\"retained_with_bytes\":\"lend\",\"stable_with_bytes\":\"copy\",\"scope\":\"fresh Actor::read per case; open Store and bound Actor reused within fixture\"}}"
    );
    for storage in [Storage::Retained, Storage::Stable] {
        run_map(storage)?;
        run_hash(storage)?;
    }
    Ok(())
}
