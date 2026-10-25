//! Research-only tracing. No runtime instrumentation is added to the SDK.
use cdk_rsx_collections::{Map, UpgradeCollections};
use cdk_rsx_store::{
    binding::{Access, Actor, Binding, MutAccess},
    memory::Memory as Backend,
    module::{self, Module},
    HybridMemory, MemoryContract, Persistent, Result, Storage, Store, StoreId, StoreRead,
    StoreWrite, VecMemory,
};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::{BTreeMap, BTreeSet}, rc::Rc};

const SOURCE: &str = "6c8f9990839637badef9fdd8a98ada9b6f39571e";
type Payload = [u8; 2048];
type Target = (u64, Payload);
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Memory {
        pub items: Map<u64, u64>,
        pub changed: Map<u64, Payload>,
        pub kept: Map<u64, Payload>,
        pub kept_alias: Option<Map<u64, Payload>>,
        pub changed_alias: Option<Map<u64, Payload>>,
    }
    cdk_rsx_store::actor_memory!(Memory);
}
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Memory {
        pub items: Map<u64, u64>,
        pub changed: Map<u64, Target>,
        pub kept: Map<u64, Payload>,
        pub kept_alias: Option<Map<u64, Payload>>,
        pub changed_alias: Option<Map<u64, Target>>,
        pub forbidden_source: Option<Map<u64, Payload>>,
        pub proof: [u64; 4],
    }
}
fn bytes(key: u64) -> Payload {
    let mut b = [0; 2048];
    for (i, v) in b.iter_mut().enumerate() { *v = (key.wrapping_mul(31).wrapping_add(i as u64 * 13) & 255) as u8; }
    b[..8].copy_from_slice(&key.to_le_bytes()); b
}
fn mapped(mut b: Payload) -> Result<Target> {
    let key = u64::from_le_bytes(b[..8].try_into().unwrap());
    for byte in &mut b { *byte ^= 0xa5; }
    Ok((key * 17 + 3, b))
}
fn altered(key: u64) -> Target {
    let mut v = mapped(bytes(key)).unwrap(); v.0 += 1;
    for b in &mut v.1 { *b ^= 0x5a; } v
}
fn proof(read: &dyn StoreRead, old: &v1::Memory) -> Result<[u64; 4]> {
    let n = old.changed.len(read)?;
    let value = |key| -> Result<u64> { Ok(old.changed.get(read, &key)?.map(|v| u64::from_le_bytes(v[..8].try_into().unwrap())).unwrap_or(0)) };
    Ok([n, value(0)?, value(n / 2)?, value(n.saturating_sub(1))?])
}
fn ordinary(cx: &mut module::UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    let p = proof(cx.read(), old)?;
    let changed = cx.rebuild_map(old.changed, mapped)?;
    assert_eq!(proof(cx.read(), old)?, p);
    Ok(v2::Memory { items: old.items, changed, kept: old.kept, kept_alias: old.kept_alias,
        changed_alias: old.changed_alias.map(|m| cx.rebuild_map(m, mapped)).transpose()?, forbidden_source: None, proof: p })
}
fn consuming(cx: &mut module::consuming::Context<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    let p = proof(cx.read(), old)?;
    let changed = cx.consume(cdk_rsx_collections::map::consuming::MapConsumption::new(old.changed, mapped))?;
    assert_eq!(proof(cx.read(), old)?, p);
    Ok(v2::Memory { items: old.items, changed, kept: old.kept, kept_alias: old.kept_alias,
        changed_alias: None, forbidden_source: None, proof: p })
}
struct Catalog { module: Module<v2::Memory> }
struct View<A: Access> { memory: v2::MemoryView<A> }
impl Binding for Catalog {
    type View<'a, A: Access> = View<A>;
    fn view<A: Access>(&self, access: A) -> View<A> {
        View { memory: v2::MemoryView::__from_bound(self.module.view(access)) }
    }
}
impl<A: MutAccess> View<A> {
    fn operation(&self, op: &str, n: u64) -> Result<()> {
        let map = self.memory.changed()?;
        match op {
            "insert_maximum" => map.put(n * 4, altered(n * 4))?,
            "remove" => assert!(map.remove(&((n / 2) * 4))?),
            _ => unreachable!(),
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Event { kind: &'static str, tier: u8, offset: u64, len: u64 }
#[derive(Default, Debug)]
struct Recorder { enabled: bool, events: Vec<Event> }
#[derive(Clone, Debug)]
struct TraceMemory { inner: VecMemory, tier: u8, recorder: Rc<RefCell<Recorder>> }
impl TraceMemory {
    fn event(&self, kind: &'static str, offset: u64, len: usize) {
        if self.recorder.borrow().enabled && len != 0 {
            self.recorder.borrow_mut().events.push(Event { kind, tier: self.tier, offset, len: len as u64 });
        }
    }
}
impl Backend for TraceMemory {
    fn fresh_store_id(&self) -> Result<StoreId> { Ok(StoreId::from_bytes([0x53; 16])) }
    fn expected_store_id(&self) -> Option<StoreId> { Some(StoreId::from_bytes([0x53; 16])) }
    fn len(&self) -> u64 { self.inner.len() }
    fn grow_to(&mut self, n: u64) -> Result<()> { self.event("grow", self.len(), (n - self.len()) as usize); self.inner.grow_to(n) }
    fn read(&self, o: u64, out: &mut [u8]) -> Result<()> { self.event("read", o, out.len()); self.inner.read(o, out) }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> { self.event("write", o, b.len()); self.inner.write(o, b) }
    fn with_bytes<T>(&self, o: u64, n: usize, scratch: &mut Vec<u8>, f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        self.event("lend", o, n); self.inner.with_bytes(o, n, scratch, f)
    }
}
type Memory = HybridMemory<TraceMemory, TraceMemory>;
fn empty() -> Memory {
    let r = Rc::new(RefCell::new(Recorder::default()));
    HybridMemory::new(TraceMemory { inner: VecMemory::new(), tier: 0, recorder: r.clone() }, TraceMemory { inner: VecMemory::new(), tier: 1, recorder: r })
}
fn recorder(m: &Memory) -> Rc<RefCell<Recorder>> { m.retained().recorder.clone() }
fn u64_at(b: &[u8], at: u64) -> u64 { u64::from_le_bytes(b[at as usize..at as usize + 8].try_into().unwrap()) }
fn u32_at(b: &[u8], at: u64) -> u32 { u32::from_le_bytes(b[at as usize..at as usize + 4].try_into().unwrap()) }

#[derive(Clone, Debug)]
struct Interval { tier: u8, start: u64, end: u64, category: String }
#[derive(Clone, Debug)]
struct Block { tier: u8, start: u64, capacity: u64, len: u64, incarnation: u64, slot: u64, serial: u64, flags: u8, category: String, count: Option<u16>, slab: Option<u64>, slab_capacity: Option<u32>, first_key: Option<u64>, last_key: Option<u64> }
impl Block {
    fn value(&self) -> Value { json!({"placement": self.tier,"offset":self.start,"capacity":self.capacity,"len":self.len,"incarnation":self.incarnation,"slot":self.slot,"serial":self.serial,"flags":self.flags,"category":self.category,"count":self.count,"slab_offset":self.slab,"slab_capacity":self.slab_capacity,"first_key":self.first_key,"last_key":self.last_key}) }
}
fn walk(b: &[u8], tier: u8, data: u64, buddy: u64, relative: u64, order: u64, node: usize, out: &mut Vec<Block>) {
    match b[buddy as usize + node] {
        1 | 0 => (),
        2 => {
            assert!(order != 0);
            walk(b, tier, data, buddy, relative, order - 1, 2 * node + 1, out);
            walk(b, tier, data, buddy, relative + (256 << (order - 1)), order - 1, 2 * node + 2, out);
        }
        3 => {
            let p = data + relative;
            assert_eq!(b[p as usize + 28], order as u8);
            out.push(Block { tier, start: p, capacity: 256 << order, len: u32_at(b, p + 24) as u64,
                incarnation: u64_at(b, p), slot: u64_at(b, p + 8), serial: u64_at(b, p + 16), flags: b[p as usize + 29],
                category: String::new(), count: None, slab: None, slab_capacity: None, first_key: None, last_key: None });
        }
        x => panic!("bad buddy state {x}"),
    }
}
fn inventory(m: &Memory, target: (u64, u64)) -> (Vec<Interval>, Vec<Block>) {
    const ARENA: u64 = 1 << 20;
    const META: u64 = 32 * 512 + 32 * 8192;
    const STRIDE: u64 = META + 32 * ARENA;
    let mut intervals = vec![];
    let mut blocks = vec![];
    let retained = m.retained().inner.as_bytes();
    for tier in 0..2u8 {
        let b = if tier == 0 { retained } else { m.stable().inner.as_bytes() };
        if b.is_empty() { continue; }
        intervals.push(Interval { tier, start: 0, end: 512, category: "store_header".into() });
        let arenas = u64_at(retained, if tier == 0 {88} else {152});
        for arena in 0..arenas {
            let band = 512 + (arena / 32) * STRIDE;
            let slot = arena % 32;
            let live = band + slot * 512;
            let buddy = if slot == 0 {band + 16384} else {band + 24576 + ARENA + (slot - 1) * 8192};
            let data = if slot == 0 {band + 24576} else {band + META + slot * ARENA};
            intervals.push(Interval { tier, start: live, end: live + 512, category: "live_start_authority".into() });
            intervals.push(Interval { tier, start: buddy, end: buddy + 8192, category: "buddy_state".into() });
            walk(b, tier, data, buddy, 0, 12, 0, &mut blocks);
        }
    }
    for block in &mut blocks {
        let b = if block.tier == 0 { retained } else {m.stable().inner.as_bytes()};
        let p = block.start + 64;
        let cat = if block.flags == 1 {
            if u64_at(b, p + 8) == 1 {"index_group_control"} else {"payload_group_control"}
        } else if block.slot == 0 && block.serial == 0 {
            if block.len == 64 * 240 {"descriptor_page"} else {"directory_or_owner_metadata"}
        } else if (block.slot, block.serial) == target {
            if block.len >= 48 && u32_at(b, p) == 0x534d5042 {
                block.count = Some(u16::from_le_bytes(b[p as usize + 5..p as usize + 7].try_into().unwrap()));
                if b[p as usize + 4] == 0 {
                    block.slab_capacity = Some(u32_at(b, p + 28));
                    block.slab = Some(u64_at(b, p + 32));
                    let count = block.count.unwrap() as u64;
                    if count != 0 {
                        // This fixture has canonical fixed eight-byte u64 keys.
                        assert_eq!(u16::from_le_bytes(b[p as usize + 48..p as usize + 50].try_into().unwrap()), 8);
                        block.first_key = Some(u64_at(b, p + 60));
                        block.last_key = Some(u64_at(b, p + 60 + (count - 1) * 20));
                    }
                    "target_leaf"
                } else { "target_branch" }
            } else {"target_payload"}
        } else {"other_resource_payload"};
        block.category = cat.into();
        intervals.push(Interval { tier: block.tier, start: block.start, end: p, category: format!("allocation_header/{cat}") });
        intervals.push(Interval { tier: block.tier, start: p, end: block.start + block.capacity, category: cat.into() });
    }
    intervals.sort_by_key(|v| (v.tier, v.start));
    for v in intervals.windows(2) { assert!(v[0].tier != v[1].tier || v[0].end <= v[1].start); }
    (intervals, blocks)
}
fn find<'a>(intervals: &'a [Interval], tier: u8, at: u64) -> Option<&'a Interval> {
    let i = intervals.partition_point(|v| (v.tier, v.start) <= (tier, at));
    i.checked_sub(1).and_then(|i| intervals.get(i)).filter(|v| v.tier == tier && at < v.end)
}
#[derive(Default)]
struct Summary { calls: u64, bytes: u64, pages: BTreeSet<u64>, regions: BTreeSet<u64> }
impl Summary {
    fn add(&mut self, tier: u8, at: u64, len: u64, call: bool) {
        self.calls += u64::from(call); self.bytes += len;
        // Retained backend uses ARENA_BASE(16MiB)+ANCHOR_SIZE(64)+offset.
        // The 16MiB base is aligned to both granularities; preserve +64 here.
        let physical = at + if tier == 0 {64} else {0};
        self.pages.extend(physical / 4096..=(physical + len - 1) / 4096);
        self.regions.extend(physical / 65536..=(physical + len - 1) / 65536);
    }
    fn value(&self) -> Value { json!({"calls":self.calls,"bytes":self.bytes,"pages_4k_count":self.pages.len(),"pages_4k":self.pages,"regions_64k_count":self.regions.len(),"regions_64k":self.regions}) }
}
fn summarize(events: &[Event], before: &[Interval], after: &[Interval]) -> Value {
    let mut all: BTreeMap<(u8, &str), Summary> = BTreeMap::new();
    let mut classified: BTreeMap<(u8, &str, String), Summary> = BTreeMap::new();
    for e in events {
        all.entry((e.tier, e.kind)).or_default().add(e.tier, e.offset, e.len, true);
        let mut at = e.offset;
        while at < e.offset + e.len {
            let interval = find(after, e.tier, at).or_else(|| find(before, e.tier, at));
            let (cat, end) = interval.map(|i| (i.category.clone(), i.end.min(e.offset + e.len)))
                .unwrap_or_else(|| ("allocator_free_or_unused".into(), (at + 1).min(e.offset + e.len)));
            classified.entry((e.tier, e.kind, cat)).or_default().add(e.tier, at, end - at, at == e.offset);
            at = end;
        }
    }
    json!({"totals":all.into_iter().map(|((tier, kind), v)|json!({"placement":tier,"kind":kind,"summary":v.value()})).collect::<Vec<_>>(),
        "categories":classified.into_iter().map(|((tier, kind, category), v)|json!({"placement":tier,"kind":kind,"category":category,"summary":v.value()})).collect::<Vec<_>>()})
}
fn seed(n: u64, placement: Storage) -> Result<Memory> {
    let mut store = Store::format(empty())?;
    let root = module::initialize_actor::<v1::Memory, _>(&mut store, |w| w.with_storage(placement, |w| {
        let kept = Map::new(w)?;
        Ok(v1::Memory {items: Map::new(w)?, changed: Map::new(w)?, kept, kept_alias: Some(kept), changed_alias: None})
    }))?;
    root.update(&mut store, |w, m| { for i in 0..100 {m.items.put(w, i*2, (i*2)*3+7)?;} Ok(()) })?;
    for start in (0..n).step_by(256) {
        root.update(&mut store, |w, m| {for i in start..(start+256).min(n) {m.changed.put(w,i*4,bytes(i*4))?;} Ok(())})?;
    }
    let kept = if n == 49152 {16384} else {0};
    for start in (0..kept).step_by(256) {
        root.update(&mut store, |w, m| {for i in start..(start+256).min(kept) {m.kept.put(w,i,bytes(i))?;} Ok(())})?;
    }
    Ok(store.into_memory())
}
fn run(n: u64, placement: Storage) -> Result<Value> {
    eprintln!("seed {placement:?}/{n}");
    let source = seed(n, placement)?;
    let source_rightmost = {
        let store = Store::open(source.clone())?;
        let id = Module::<v1::Memory>::open(&store)?.read(&store, |_,m| Ok(m.changed.id()))?;
        let (_, blocks) = inventory(store.memory(), (id.slot(), id.serial()));
        let leaf = blocks.iter().filter(|b| b.category=="target_leaf").max_by_key(|b|b.last_key).unwrap();
        let slab = blocks.iter().find(|b|b.tier==leaf.tier && Some(b.start)==leaf.slab.map(|o|o&!(1<<63))).unwrap();
        json!({"leaf":leaf.value(),"payload_slab":slab.value()})
    };
    let mut rows = vec![];
    for mode in ["ordinary", "consuming"] {
        eprintln!("convert {placement:?}/{n}/{mode}");
        let mut store = Store::open(source.clone())?;
        let root = if mode == "ordinary" {module::upgrade_actor::<v1::Memory, v2::Memory, _>(&mut store, ordinary)?}
            else {module::consuming::upgrade_actor::<v1::Memory, v2::Memory, _>(&mut store, consuming)?};
        let target = root.read(&store, |_, m| Ok(m.changed.id()))?;
        let initial_stats = format!("{:?}", store.stats()?);
        let image = store.into_memory();
        for op in ["insert_maximum", "remove"] {
            let mut store = Store::open(image.clone())?;
            let root = Module::<v2::Memory>::open(&store)?;
            let actor = Actor::bind(&store, root, |module, _| Ok(Catalog {module}))?;
            let (before, blocks_before) = inventory(store.memory(), (target.slot(), target.serial()));
            let rec = recorder(store.memory());
            {let mut r = rec.borrow_mut(); r.events.clear(); r.enabled = true;}
            actor.update(&mut store, |view| view.operation(op, n))?;
            rec.borrow_mut().enabled = false;
            let events = rec.borrow().events.clone();
            let (after, blocks_after) = inventory(store.memory(), (target.slot(), target.serial()));
            let expected_len = if op == "remove" {n-1} else {n+1};
            root.read(&store, |r,m| {
                assert_eq!(m.changed.len(r)?, expected_len);
                if op == "remove" { assert!(m.changed.get(r, &((n/2)*4))?.is_none()); }
                else { assert_eq!(m.changed.get(r, &(n*4))?, Some(altered(n*4))); }
                assert_eq!(m.kept.len(r)?, if n==49152 {16384} else {0});
                if n==49152 { assert_eq!(m.kept.get(r, &8192)?, Some(bytes(8192))); }
                assert_eq!(m.kept_alias.unwrap().id(), m.kept.id());
                Ok(())
            })?;
            let target_blocks = |blocks: &[Block]| blocks.iter().filter(|b| b.slot==target.slot() && b.serial==target.serial()).map(Block::value).collect::<Vec<_>>();
            rows.push(json!({"placement":format!("{placement:?}"),"population":n,"mode":mode,"operation":op,
                "stats_before":initial_stats,"stats_after":format!("{:?}",store.stats()?),
                "retained_capacity":store.memory().retained().inner.len(),"stable_capacity":store.memory().stable().inner.len(),
                "target_slot":target.slot(),"target_serial":target.serial(),"source_rightmost":source_rightmost,"summary":summarize(&events,&before,&after),
                "events":events.iter().map(|e|json!({"placement":e.tier,"kind":e.kind,"offset":e.offset,"len":e.len})).collect::<Vec<_>>(),
                "target_blocks_before":target_blocks(&blocks_before),"target_blocks_after":target_blocks(&blocks_after)}));
        }
    }
    Ok(json!(rows))
}
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let n = args.get(1).map(|s|s.parse::<u64>().unwrap()).unwrap_or(100);
    let placement = if args.get(2).is_some_and(|s|s=="stable") {Storage::Stable} else {Storage::Retained};
    let rows = run(n, placement)?;
    println!("{}",serde_json::to_string(&json!({"source_commit":SOURCE,"scope":"Actor::update binding projection; persistent backend read/lend/write ranges only; no transient heap or IC instruction attribution","retained_anchor":64,"rows":rows})).unwrap());
    Ok(())
}
