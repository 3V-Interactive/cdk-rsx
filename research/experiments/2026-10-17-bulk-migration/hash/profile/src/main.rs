//! Native kernel profile. Counters are path evidence, not IC performance.
use cdk_rsx_collections::{
    HashMap, UpgradeCollections,
    hashing::{StableHash, canonical_hash},
};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Codec, FixedCodec, HybridMemory, Memory, MemoryContract, Persistent, Result, Storage, Store,
    StoreId, VecMemory,
};
use serde::Serialize;
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy, Default, Serialize)]
struct Counts {
    reads: u64,
    read_bytes: u64,
    borrows: u64,
    borrowed_bytes: u64,
    writes: u64,
    written_bytes: u64,
    grows: u64,
    hashes: u64,
    equalities: u64,
    key_encodes: u64,
    key_decodes: u64,
}
thread_local! { static CODEC: Cell<Counts> = Cell::new(Counts::default()); }
fn count(f: impl FnOnce(&mut Counts)) {
    CODEC.with(|s| {
        let mut v = s.get();
        f(&mut v);
        s.set(v);
    });
}
struct Metered {
    inner: VecMemory,
    counts: Rc<Cell<Counts>>,
}
impl Memory for Metered {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.inner.expected_store_id()
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        let mut c = self.counts.get();
        c.grows += 1;
        self.counts.set(c);
        self.inner.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let mut c = self.counts.get();
        c.reads += 1;
        c.read_bytes += out.len() as u64;
        self.counts.set(c);
        self.inner.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let mut c = self.counts.get();
        c.writes += 1;
        c.written_bytes += bytes.len() as u64;
        self.counts.set(c);
        self.inner.write(at, bytes)
    }
    fn with_bytes<T>(
        &self,
        at: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let mut c = self.counts.get();
        c.borrows += 1;
        c.borrowed_bytes += len as u64;
        self.counts.set(c);
        self.inner.with_bytes(at, len, scratch, f)
    }
}
#[derive(Clone, Copy)]
struct Key(u64);
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        count(|c| c.equalities += 1);
        self.0 == other.0
    }
}
impl Eq for Key {}
impl Codec for Key {
    const SCHEMA: u64 = u64::SCHEMA;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        count(|c| c.key_encodes += 1);
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        count(|c| c.key_decodes += 1);
        u64::decode(bytes).map(Self)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        count(|c| c.key_encodes += 1);
        self.0.encode_fixed(out)
    }
}
impl FixedCodec for Key {
    const SIZE: usize = 8;
}
impl StableHash for Key {
    fn stable_hash(&self) -> Result<u64> {
        count(|c| c.hashes += 1);
        canonical_hash(self)
    }
}
#[derive(Persistent)]
struct Old {
    map: HashMap<Key, u64>,
}
impl MemoryContract for Old {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct New {
    map: HashMap<Key, u64>,
}
impl MemoryContract for New {
    const VERSION: u32 = 2;
}
fn convert(cx: &mut UpgradeContext<'_>, old: &Old) -> Result<New> {
    Ok(New {
        map: cx.rebuild_hash_map(old.map, |value| Ok(value + 1))?,
    })
}
const PLAN: UpgradePlan<Old, New> = UpgradePlan::new([17; 32], convert);
fn run(population: u64, placement: Storage, budget: u32) -> Result<serde_json::Value> {
    let counts = Rc::new(Cell::new(Counts::default()));
    let memory = HybridMemory::new(
        Metered {
            inner: VecMemory::new(),
            counts: counts.clone(),
        },
        Metered {
            inner: VecMemory::new(),
            counts: counts.clone(),
        },
    );
    let mut store = Store::format(memory)?;
    let root = Module::create(&mut store, |write| {
        use cdk_rsx_store::StoreWrite;
        write.with_storage(placement, |write| {
            let map = HashMap::new(write)?;
            for n in 0..population {
                map.put(write, Key(n), n * 3)?;
            }
            Ok(Old { map })
        })
    })?;
    let before = store.stats()?;
    counts.set(Counts::default());
    CODEC.with(|s| s.set(Counts::default()));
    let job = PLAN.begin(&root, &mut store)?;
    let mut steps = 0;
    loop {
        steps += 1;
        let p = job.step(&mut store, WorkBudget::new(budget, 1024 * 1024))?;
        if p.phase == MigrationPhase::Complete {
            break;
        }
    }
    let physical = counts.get();
    let codec = CODEC.with(Cell::get);
    let after = store.stats()?;
    let target = Module::<New>::open(&store)?;
    target.read(&store, |read, saved| {
        for key in 0..population {
            assert_eq!(saved.map.get(read, &Key(key))?, Some(key * 3 + 1));
        }
        Ok(())
    })?;
    Ok(
        serde_json::json!({"population":population,"placement":format!("{placement:?}"),"budget":budget,"steps":steps,"memory":physical,"codec":codec,"before_allocated_bytes":before.allocated_bytes,"after_allocated_bytes":after.allocated_bytes,"before_logical_bytes":before.logical_bytes,"after_logical_bytes":after.logical_bytes}),
    )
}
fn main() -> Result<()> {
    let mut results = Vec::new();
    for placement in [Storage::Retained, Storage::Stable] {
        for population in [100, 10000] {
            for budget in [32, 256] {
                results.push(run(population, placement, budget)?);
            }
        }
    }
    println!("{}", serde_json::to_string_pretty(&results).unwrap());
    Ok(())
}
