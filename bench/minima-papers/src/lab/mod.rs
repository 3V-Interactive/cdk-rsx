//! The lab owns every descriptor and exact admission/probe invariant.
use cdk_rsx_engine_minima::BlockRef;
pub mod memory;
use crate::{
    api::{Measurement, SignedId, State},
    root::Provider,
};
use cdk_rsx_collections::nyxus::Box;
use cdk_rsx_collections_minima::{
    Block, CodedSymbol, CollectionId, CutSample, CutScratch, DecodeConfig, DecodeStatus,
    EdgeChange, EdgeUpdate, FrozenPhobic, FrozenRibbon, NodeBuffer, PhobicBuildConfig,
    RatelessDecoder, RatelessEncoder, RatelessSymbol, RibbonBuildConfig, Root, Storage,
    aeris::{AerisInsert, AerisRefinement},
    breadcrumb::BreadcrumbInsert,
    exaloglog::ExaLogLogBatchEntry,
    memento::MementoInsert,
    omni_sketch::OmniPredicate,
    qsketch::QSketchBatchEntry,
    set_sketch::SetSketchBatchEntry,
    zor::{FrozenZor, ZorBuildConfig},
};
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope};
#[cfg(feature = "io-counts")]
use core::cell::Cell;
use memory::current as Mem;
use std::cell::{RefCell, RefMut};
type ScratchAllocator = std::alloc::Global;
type ScratchBox = std::boxed::Box<[NodeBuffer; 2], ScratchAllocator>;

/// Fixed transient workspace, owned only by the bound service. Bytes retain no
/// authority and are overwritten by each operation's normal reads/encodes.
pub(crate) struct ScratchPool(RefCell<ScratchBox>);
impl ScratchPool {
    pub(crate) fn new_in(allocator: ScratchAllocator) -> Self {
        // Initialization runs once at binding, never when an existing pool is
        // borrowed. Both slots are valid initialized bytes before any loan.
        let buffers = ScratchBox::new_in([NodeBuffer::new(), NodeBuffer::new()], allocator);
        Self(RefCell::new(buffers))
    }
    fn borrow(&self) -> RefMut<'_, [NodeBuffer; 2]> {
        RefMut::map(
            self.0.try_borrow_mut().expect("nested Minima scratch loan"),
            |buffers| &mut **buffers,
        )
    }
}
pub(crate) const N: u32 = 2048;
const EXTRA_INDEX: u64 = N as u64 + 17;

pub(crate) const LAB_POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xff; 32]
} else {
    cdk_rsx_engine_minima::contract(
        "MinimaPapersLab/v1",
        &[include_str!("mod.rs"), include_str!("memory/v1.rs")],
        &[],
    )
};
fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
fn key(i: u64) -> u64 {
    i * 2 + 2
}
fn value(i: u64, epoch: u64) -> u64 {
    i.rotate_left(17) ^ 0xd6e8_feb8_6659_fd93 ^ epoch
}
fn index(start: u64, i: u16) -> u64 {
    start.wrapping_add(u64::from(i) * 104729) % u64::from(N)
}
fn attributes(i: u64) -> [u64; 3] {
    [i % 8, (i / 8) % 8, i % 13]
}
fn decoder_state(state: DecodeStatus) -> u8 {
    match state {
        DecodeStatus::AwaitingSymbol => 0,
        DecodeStatus::Working => 1,
        DecodeStatus::Complete => 2,
        DecodeStatus::SymbolLimit => 3,
        DecodeStatus::DifferenceLimit => 4,
        DecodeStatus::InvalidStream => 5,
    }
}
fn saved(s: RatelessSymbol) -> Mem::SavedSymbol {
    Mem::SavedSymbol {
        version: s.version,
        seed: s.seed,
        index: s.index,
        source_items: s.source_items,
        xor: s.coded.xor,
        checksum: s.coded.checksum,
        count: s.coded.count,
    }
}
fn unsaved(s: &Mem::SavedSymbol) -> RatelessSymbol {
    RatelessSymbol {
        version: s.version,
        seed: s.seed,
        index: s.index,
        source_items: s.source_items,
        coded: CodedSymbol {
            xor: s.xor,
            checksum: s.checksum,
            count: s.count,
        },
    }
}

#[derive(Clone, Copy, Default)]
struct Traffic {
    reads: u64,
    writes: u64,
    read_bytes: u64,
    write_bytes: u64,
}
struct MeasuredStorage<'a> {
    inner: &'a mut dyn Storage,
    #[cfg(feature = "io-counts")]
    traffic: Cell<Traffic>,
}
impl<'a> MeasuredStorage<'a> {
    fn new(inner: &'a mut dyn Storage) -> Self {
        Self {
            inner,
            #[cfg(feature = "io-counts")]
            traffic: Cell::new(Traffic::default()),
        }
    }
    fn traffic(&self) -> Traffic {
        #[cfg(feature = "io-counts")]
        {
            self.traffic.get()
        }
        #[cfg(not(feature = "io-counts"))]
        {
            Traffic::default()
        }
    }
}
impl Storage for MeasuredStorage<'_> {
    fn root(&self) -> Root {
        self.inner.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.inner.same_root(root)
    }
    fn allocate(&mut self, id: CollectionId) -> cdk_rsx_engine_minima::Result<Block> {
        self.inner.allocate(id)
    }
    fn allocate_collection<'a>(
        &mut self,
        collection: &'a cdk_rsx_engine_minima::Collection,
    ) -> cdk_rsx_engine_minima::Result<cdk_rsx_engine_minima::CollectionAllocation<'a>> {
        self.inner.allocate_collection(collection)
    }
    fn grow_collection(
        &mut self,
        collection: &mut cdk_rsx_engine_minima::Collection,
        blocks: usize,
    ) -> cdk_rsx_engine_minima::Result<()> {
        self.inner.grow_collection(collection, blocks)
    }
    fn validate(&self, id: CollectionId) -> cdk_rsx_engine_minima::Result<()> {
        self.inner.validate(id)
    }
    fn read(
        &self,
        block: BlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.reads += 1;
            t.read_bytes += out.len() as u64;
            self.traffic.set(t);
        }
        self.inner.read(block, at, out)
    }
    fn write(
        &mut self,
        block: BlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.writes += 1;
            t.write_bytes += bytes.len() as u64;
            self.traffic.set(t);
        }
        self.inner.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.reads += 1;
            t.read_bytes += out.len() as u64;
            self.traffic.set(t);
        }
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.writes += 1;
            t.write_bytes += bytes.len() as u64;
            self.traffic.set(t);
        }
        self.inner.write_collection(block, at, bytes)
    }
}
fn report(
    began: u64,
    storage: &MeasuredStorage<'_>,
    checksum: u64,
    found: u32,
    estimate: f64,
    auxiliary: f64,
    work: u32,
    state: u8,
) -> Measurement {
    let t = storage.traffic();
    Measurement {
        checksum,
        found,
        estimate,
        auxiliary,
        work,
        state,
        body_instructions: instructions() - began,
        stable_reads: t.reads,
        stable_writes: t.writes,
        stable_read_bytes: t.read_bytes,
        stable_write_bytes: t.write_bytes,
    }
}
#[cdk_rsx::service(memory=Mem,view=View)]
pub(crate) struct Lab {
    provider: Provider,
    scratch: ScratchPool,
}

pub(crate) fn descriptor<A: Access>(scope: &A, reference: ModuleRef<Mem::Memory>) -> Result<Root> {
    Ok(reference.read(scope, &Mem::KEY)?.root.clone())
}
impl<A: Access> View<'_, A> {
    pub(crate) fn status(&self) -> Result<State> {
        let d = self.memory.read()?;
        let blocks = [
            d.ribbon.as_ref().map_or(0, |x| x.block_count() as u64),
            (d.source.as_ref().map_or(0, |x| x.allocated_blocks())
                + d.target.as_ref().map_or(0, |x| x.allocated_blocks())
                + d.decoder.as_ref().map_or(0, |x| x.allocated_blocks())) as u64,
            d.memento.block_count() as u64,
            (d.set.allocated_blocks() + d.set_other.allocated_blocks()) as u64,
            d.breadcrumb.block_count() as u64,
            d.qsketch.allocated_blocks() as u64,
            d.omni.allocated_blocks() as u64,
            d.dd.allocated_blocks() as u64,
            d.exa.allocated_blocks() as u64,
            d.zor.as_ref().map_or(0, |x| x.block_count() as u64),
            (d.aeris.block_count() + d.aeris_probe.block_count()) as u64,
            d.graph.allocated_blocks() as u64,
            d.phobic.as_ref().map_or(0, |x| x.block_count() as u64),
        ];
        Ok(State {
            seeded: d.seeded,
            frozen: d.frozen,
            extra_live: d.extra_live,
            static_epoch: d.static_epoch,
            blocks,
            total_blocks: d.root.allocated_blocks(),
            memento_count: d.memento.len(),
            breadcrumb_count: d.breadcrumb.len(),
            dd_count: d.dd.len(),
            omni_count: d.omni.count(),
            graph_pending: d.graph.pending_endpoints(),
            graph_revision: d.graph.revision(),
            rateless_received: d.decoder.as_ref().map_or(0, |x| x.received()),
            rateless_recovered: d.decoder.as_ref().map_or(0, |x| x.recovered()),
            rateless_state: d.decoder.as_ref().map_or(0, |x| decoder_state(x.status())),
        })
    }
    pub(crate) fn phobic_indices(&self, start: u32, count: u16) -> Result<Vec<u64>> {
        if count == 0
            || count > 128
            || start
                .checked_add(u32::from(count))
                .is_none_or(|end| end > N)
        {
            return Err(Error::Arena);
        }
        let d = self.memory.read()?;
        let a = self.service.provider.borrow();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let p = d.phobic.as_ref().ok_or(Error::NotInstalled)?;
        Ok((start..start + u32::from(count))
            .map(|i| {
                p.index(&*a, &key(u64::from(i)), &mut w)
                    .expect("PHOBIC read")
                    .expect("PHOBIC populated")
            })
            .collect())
    }
    pub(crate) fn rateless_difference(&self) -> Result<Vec<SignedId>> {
        let d = self.memory.read()?;
        let a = self.service.provider.borrow();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let decoder = d.decoder.as_ref().ok_or(Error::NotInstalled)?;
        if decoder.status() != DecodeStatus::Complete {
            return Err(Error::Arena);
        }
        assert!(decoder.recovered() <= 192);
        Ok((0..decoder.recovered())
            .map(|i| {
                let (id, sign) = decoder
                    .difference(&*a, i, &mut w)
                    .expect("difference read")
                    .expect("live difference");
                SignedId { id, sign }
            })
            .collect())
    }
    pub(crate) fn probe_status(&self) -> Result<Vec<u64>> {
        let d = self.memory.read()?;
        if !d.probe_ready {
            return Ok(vec![0]);
        }
        let a = self.service.provider.borrow();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        Ok(vec![
            d.probe_query,
            u64::from(
                d.aeris_probe
                    .may_contain(&*a, d.probe_query, &mut w)
                    .expect("probe query"),
            ),
            u64::from(d.probe_refined),
            d.aeris_probe.refinement_count(),
            u64::from(
                d.aeris_probe
                    .may_contain(&*a, d.probe_keys[0], &mut w)
                    .expect("probe member"),
            ),
            u64::from(
                d.aeris_probe
                    .may_contain(&*a, d.probe_keys[1], &mut w)
                    .expect("probe member"),
            ),
        ])
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, start: u32, count: u16) -> Result<Measurement> {
        let began = instructions();
        let mut d = self.memory.write()?;
        if d.frozen
            || count == 0
            || count > 32
            || start != d.seeded
            || start
                .checked_add(u32::from(count))
                .is_none_or(|end| end > N)
        {
            return Err(Error::Arena);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut s = MeasuredStorage::new(&mut *a);
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        for i in start..start + u32::from(count) {
            let id = key(u64::from(i));
            assert_eq!(
                d.memento
                    .try_insert(&mut s, id, &mut w)
                    .expect("Memento insert"),
                MementoInsert::Inserted
            );
            assert_eq!(
                d.breadcrumb
                    .try_insert(&mut s, &id, &mut w)
                    .expect("Breadcrumb insert"),
                BreadcrumbInsert::Inserted
            );
            assert_eq!(
                d.aeris
                    .try_insert(&mut s, id, &mut w)
                    .expect("Aeris insert"),
                AerisInsert::Inserted
            );
            d.set
                .observe(&mut s, &id, &mut w)
                .expect("SetSketch observe");
            d.set_other
                .observe(&mut s, &key(u64::from(i) + u64::from(N) / 2), &mut w)
                .expect("SetSketch other observe");
            d.qsketch
                .observe(&mut s, &id, &mut w)
                .expect("QSketch observe");
            d.dd.observe(&mut s, f64::from(i + 1), &mut w)
                .expect("DDSketch observe");
            d.exa
                .observe(&mut s, &id, &mut w)
                .expect("ExaLogLog observe");
            d.omni
                .append(&mut s, &id, &attributes(u64::from(i)), &mut w)
                .expect("OmniSketch append");
        }
        d.seeded += u32::from(count);
        Ok(report(
            began,
            &s,
            u64::from(d.seeded),
            u32::from(count),
            0.0,
            0.0,
            0,
            0,
        ))
    }
    pub(crate) fn freeze(&self) -> Result<Measurement> {
        let began = instructions();
        let mut d = self.memory.write()?;
        if d.seeded != N || d.frozen {
            return Err(Error::Arena);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut s = MeasuredStorage::new(&mut *a);
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        build_statics(&mut d, &mut s, &mut w);
        let edges: Vec<_> = (0..63)
            .map(|u| EdgeUpdate {
                u,
                v: u + 1,
                change: EdgeChange::Insert,
            })
            .collect();
        d.graph
            .ingest(&mut s, &edges, &mut w)
            .expect("path graph ingest");
        d.probe_keys = [272, 901];
        d.probe_query = 277;
        for k in [272, 901] {
            assert_eq!(
                d.aeris_probe
                    .try_insert(&mut s, k, &mut w)
                    .expect("adaptive probe member"),
                AerisInsert::Inserted
            );
        }
        assert!(
            d.aeris_probe
                .may_contain(&s, 277, &mut w)
                .expect("adaptive false positive")
        );
        d.probe_ready = true;
        d.frozen = true;
        Ok(report(began, &s, u64::from(N), N, 0.0, 0.0, 0, 0))
    }
    pub(crate) fn measure(
        &self,
        kind: u8,
        mode: u8,
        start: u64,
        count: u16,
    ) -> Result<Measurement> {
        if kind >= 13 || mode > 2 || count == 0 || count > if kind == 1 { 4096 } else { 32 } {
            return Err(Error::Arena);
        }
        let began = instructions();
        let mut d = self.memory.write()?;
        if !d.frozen {
            return Err(Error::NotInstalled);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut s = MeasuredStorage::new(&mut *a);
        let mut scratch = self.service.scratch.borrow();
        let [buffer, other_buffer] = &mut *scratch;
        let mut w = buffer.workspace();
        let (mut checksum, mut found, mut estimate, mut auxiliary, mut work, mut state) =
            (0u64, 0u32, 0.0, 0.0, 0u32, 0u8);
        match kind {
            0 => {
                let x = d.ribbon.as_ref().ok_or(Error::NotInstalled)?;
                for i in 0..count {
                    let n = index(start, i);
                    let bytes = x.retrieve(&s, &key(n), &mut w).expect("Ribbon retrieve");
                    checksum = checksum.wrapping_add(u64::from_le_bytes(bytes));
                    found += 1;
                }
            }
            1 => {
                let p = rateless_step(&mut d, &mut s, u32::from(count), &mut w);
                work = p.0;
                state = p.1;
                checksum = u64::from(d.decoder.as_ref().unwrap().received());
                found = d.decoder.as_ref().unwrap().recovered();
            }
            2 => {
                for i in 0..count {
                    let id = key(index(start, i));
                    let yes = if mode == 0 {
                        d.memento.may_contain(&s, id, &mut w)
                    } else {
                        d.memento.may_contain_range(&s, id, id + 15, &mut w)
                    }
                    .expect("Memento query");
                    found += u32::from(yes);
                    checksum += u64::from(yes);
                }
            }
            3 => {
                if mode == 1 {
                    if count == 1 {
                        checksum += u64::from(
                            d.set
                                .observe(&mut s, &key(index(start, 0)), &mut w)
                                .expect("SetSketch duplicate")
                                .registers_increased,
                        );
                        found = 1;
                    } else {
                        let mut keys = [0u64; 32];
                        for (i, item) in keys[..count as usize].iter_mut().enumerate() {
                            *item = key(index(start, i as u16));
                        }
                        let mut entries: [SetSketchBatchEntry; 32] =
                            core::array::from_fn(|_| Default::default());
                        checksum += u64::from(
                            d.set
                                .observe_many(
                                    &mut s,
                                    &keys[..count as usize],
                                    &mut entries[..count as usize],
                                    &mut w,
                                )
                                .expect("SetSketch duplicate batch")
                                .registers_increased,
                        );
                        found = u32::from(count);
                    }
                } else if mode == 2 {
                    let mut other_w = other_buffer.workspace();
                    let e = d
                        .set
                        .joint(&s, &d.set_other, &mut other_w, &mut w)
                        .expect("SetSketch joint");
                    estimate = e.jaccard;
                    auxiliary = e.intersection;
                    found = 1;
                } else {
                    let e = d.set.estimate(&s, &mut w).expect("SetSketch estimate");
                    estimate = e.estimate;
                    auxiliary = e.nominal_relative_error;
                    found = 1;
                }
            }
            4 => {
                for i in 0..count {
                    let id = key(index(start, i));
                    if mode == 0 {
                        let yes = d
                            .breadcrumb
                            .may_contain(&s, &id, &mut w)
                            .expect("Breadcrumb lookup");
                        found += u32::from(yes);
                        checksum += u64::from(yes);
                    } else {
                        let n = d
                            .breadcrumb
                            .count(&s, &id, &mut w)
                            .expect("Breadcrumb count");
                        found += u32::from(n != 0);
                        checksum += n;
                    }
                }
            }
            5 => {
                if mode == 1 {
                    if count == 1 {
                        checksum += u64::from(
                            d.qsketch
                                .observe(&mut s, &key(index(start, 0)), &mut w)
                                .expect("QSketch duplicate")
                                .registers_increased,
                        );
                        found = 1;
                    } else {
                        let mut keys = [0u64; 32];
                        for (i, item) in keys[..count as usize].iter_mut().enumerate() {
                            *item = key(index(start, i as u16));
                        }
                        let mut entries: [QSketchBatchEntry; 32] =
                            core::array::from_fn(|_| Default::default());
                        checksum += u64::from(
                            d.qsketch
                                .observe_many(
                                    &mut s,
                                    &keys[..count as usize],
                                    &mut entries[..count as usize],
                                    &mut w,
                                )
                                .expect("QSketch duplicate batch")
                                .registers_increased,
                        );
                        found = u32::from(count);
                    }
                } else {
                    let e = d.qsketch.estimate(&s, &mut w).expect("QSketch estimate");
                    estimate = e.estimate;
                    auxiliary = f64::from(e.upper_registers);
                    found = 1;
                }
            }
            6 => {
                for i in 0..count {
                    let n = index(start, i);
                    let predicates = [
                        OmniPredicate {
                            attribute: 0,
                            value: n % 8,
                        },
                        OmniPredicate {
                            attribute: 1,
                            value: (n / 8) % 8,
                        },
                    ];
                    let e = d
                        .omni
                        .query(&s, &predicates, &mut w)
                        .expect("OmniSketch query");
                    estimate += e.estimate;
                    auxiliary += f64::from(e.intersection_samples);
                    checksum += e.max_cell_count;
                    found += 1;
                }
            }
            7 => {
                if count == 1 {
                    estimate =
                        d.dd.quantile(&s, start % 101, 100, &mut w)
                            .expect("DDSketch quantile")
                            .expect("populated DDSketch");
                    found = 1;
                } else {
                    // Prepare and sort exactly the original probabilities in
                    // the measured endpoint, with scratch bounded by its 32
                    // query limit. Restore original addition order below.
                    let mut probabilities: [(u64, u64); 32] =
                        core::array::from_fn(|i| (start.wrapping_add(i as u64 * 17) % 101, 100));
                    let selected = &mut probabilities[..usize::from(count)];
                    selected.sort_unstable_by_key(|p| p.0);
                    let mut values = [None; 32];
                    d.dd.quantiles_many(&s, selected, &mut values[..usize::from(count)], &mut w)
                        .expect("DDSketch quantiles");
                    for i in 0..count {
                        let numerator = start.wrapping_add(u64::from(i) * 17) % 101;
                        // Any repeated numerator denotes the same rational
                        // probability, so any matching output is identical.
                        let at = selected
                            .binary_search_by_key(&numerator, |p| p.0)
                            .expect("prepared DDSketch probability");
                        estimate += values[at].expect("populated DDSketch");
                        found += 1;
                    }
                }
            }
            8 => {
                if mode == 1 {
                    if count == 1 {
                        checksum += u64::from(
                            d.exa
                                .observe(&mut s, &key(index(start, 0)), &mut w)
                                .expect("ExaLogLog duplicate"),
                        );
                        found += 1;
                    } else {
                        let keys: [u64; 32] = core::array::from_fn(|i| key(index(start, i as u16)));
                        let mut grouped = [ExaLogLogBatchEntry::default(); 32];
                        let update = d
                            .exa
                            .observe_many(&mut s, &keys[..usize::from(count)], &mut grouped, &mut w)
                            .expect("ExaLogLog duplicates");
                        // index() selects only already-seeded IDs, so all
                        // scalar intermediate changes and final changes are 0.
                        assert_eq!(update.registers_changed, 0);
                        checksum += u64::from(update.registers_changed);
                        found += update.observations;
                    }
                } else {
                    let e = d.exa.estimate(&s, &mut w).expect("ExaLogLog estimate");
                    estimate = e.estimate;
                    auxiliary = f64::from(e.zero_registers);
                    found = 1;
                }
            }
            9 => {
                let x = d.zor.as_ref().ok_or(Error::NotInstalled)?;
                for i in 0..count {
                    let yes = x
                        .may_contain(&s, &key(index(start, i)), &mut w)
                        .expect("ZOR query");
                    found += u32::from(yes);
                    checksum += u64::from(yes);
                }
            }
            10 => {
                for i in 0..count {
                    let id = key(index(start, i));
                    let yes = if mode == 0 {
                        d.aeris.may_contain(&s, id, &mut w)
                    } else {
                        d.aeris.may_contain_range(&s, id, id + 15, &mut w)
                    }
                    .expect("Aeris query");
                    found += u32::from(yes);
                    checksum += u64::from(yes);
                }
            }
            11 => {
                let mut scratch = CutScratch::new();
                let vertices: [u32; 64] = core::array::from_fn(|i| i as u32);
                if count == 1 {
                    let end = start % 63 + 1;
                    let e = d
                        .graph
                        .sample_cut(&s, &vertices[..end as usize], &mut scratch, &mut w)
                        .expect("graph cut sample");
                    if let CutSample::Edge { u, v } = e.sample {
                        checksum = checksum.wrapping_add((u64::from(u) << 32) | u64::from(v));
                        found += 1;
                    }
                } else {
                    // Prepare the same prefix requests inside the measured
                    // endpoint, then restore their original order for folding.
                    let mut requests = [(0u32, 0usize); 32];
                    for (i, request) in requests[..count as usize].iter_mut().enumerate() {
                        *request = ((start.wrapping_add(i as u64 * 17) % 63 + 1) as u32, i);
                    }
                    requests[..count as usize].sort_unstable_by_key(|request| request.0);
                    let mut prefixes = [0u32; 32];
                    for (prefix, request) in prefixes.iter_mut().zip(&requests[..count as usize]) {
                        *prefix = request.0;
                    }
                    let mut samples = [CutSample::NoSample; 32];
                    d.graph
                        .sample_prefixes(
                            &s,
                            &vertices,
                            &prefixes[..count as usize],
                            &mut samples[..count as usize],
                            &mut scratch,
                            &mut w,
                        )
                        .expect("graph prefix cut samples");
                    let mut ordered = [CutSample::NoSample; 32];
                    for (sample, request) in samples.iter().zip(&requests[..count as usize]) {
                        ordered[request.1] = *sample;
                    }
                    for sample in &ordered[..count as usize] {
                        if let CutSample::Edge { u, v } = *sample {
                            checksum = checksum.wrapping_add((u64::from(u) << 32) | u64::from(v));
                            found += 1;
                        }
                    }
                }
            }
            12 => {
                let x = d.phobic.as_ref().ok_or(Error::NotInstalled)?;
                for i in 0..count {
                    let n = x
                        .index(&s, &key(index(start, i)), &mut w)
                        .expect("PHOBIC member index")
                        .expect("PHOBIC populated");
                    checksum = checksum.wrapping_add(n);
                    found += 1;
                }
            }
            _ => unreachable!(),
        }
        Ok(report(
            began, &s, checksum, found, estimate, auxiliary, work, state,
        ))
    }
    pub(crate) fn rateless_reset(&self) -> Result<()> {
        let mut d = self.memory.write()?;
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let mut source = RatelessEncoder::new(&mut *a, 40, 109, 96, 256).expect("source owner");
        let mut target = RatelessEncoder::new(&mut *a, 41, 109, 96, 256).expect("target owner");
        source
            .add_sorted(&mut *a, &(0..96).collect::<Vec<_>>(), &mut w)
            .expect("source snapshot");
        target
            .add_sorted(&mut *a, &(32..128).collect::<Vec<_>>(), &mut w)
            .expect("target snapshot");
        let decoder = RatelessDecoder::new(
            &mut *a,
            DecodeConfig {
                source_version: 40,
                target_version: 41,
                seed: 109,
                source_items: 96,
                target_items: 96,
                max_symbols: 256,
                max_differences: 192,
            },
        )
        .expect("decoder owner");
        d.source = Some(Box::new(source));
        d.target = Some(Box::new(target));
        d.decoder = Some(Box::new(decoder));
        d.saved_source = Mem::SavedSymbol::default();
        d.source_ready = false;
        Ok(())
    }
    pub(crate) fn graph_flush(&self, groups: u16) -> Result<Measurement> {
        let began = instructions();
        let mut d = self.memory.write()?;
        let mut a = self.service.provider.borrow_mut();
        let mut s = MeasuredStorage::new(&mut *a);
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let p = d
            .graph
            .flush(&mut s, u32::from(groups), &mut w)
            .expect("bounded graph flush");
        Ok(report(
            began,
            &s,
            u64::from(p.pending_endpoints),
            p.groups_visited,
            0.0,
            0.0,
            p.groups_visited,
            u8::from(p.done),
        ))
    }
    pub(crate) fn mutate(&self, trap: bool) -> Result<()> {
        let mut d = self.memory.write()?;
        if !d.frozen || d.extra_live {
            return Err(Error::Arena);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let id = key(EXTRA_INDEX);
        assert_eq!(
            d.memento
                .try_insert(&mut *a, id, &mut w)
                .expect("Memento extra"),
            MementoInsert::Inserted
        );
        assert_eq!(
            d.breadcrumb
                .try_insert(&mut *a, &id, &mut w)
                .expect("Breadcrumb extra"),
            BreadcrumbInsert::Inserted
        );
        assert_eq!(
            d.aeris
                .try_insert(&mut *a, id, &mut w)
                .expect("Aeris extra"),
            AerisInsert::Inserted
        );
        d.set
            .observe(&mut *a, &id, &mut w)
            .expect("SetSketch extra");
        d.qsketch
            .observe(&mut *a, &id, &mut w)
            .expect("QSketch extra");
        d.exa
            .observe(&mut *a, &id, &mut w)
            .expect("ExaLogLog extra");
        d.dd.observe(&mut *a, 5000.0, &mut w)
            .expect("DDSketch extra");
        d.omni
            .append(&mut *a, &id, &attributes(EXTRA_INDEX), &mut w)
            .expect("OmniSketch extra");
        d.graph
            .ingest(
                &mut *a,
                &[EdgeUpdate {
                    u: 0,
                    v: 63,
                    change: EdgeChange::Insert,
                }],
                &mut w,
            )
            .expect("graph extra");
        d.extra_live = true;
        if trap {
            cdk_rsx::trap("paper collection mutation rollback");
        }
        Ok(())
    }
    pub(crate) fn rebuild_static(&self, trap: bool) -> Result<()> {
        let mut d = self.memory.write()?;
        if !d.frozen {
            return Err(Error::Arena);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        d.static_epoch = d.static_epoch.checked_add(1).expect("static epoch");
        build_statics(&mut d, &mut *a, &mut w);
        if trap {
            cdk_rsx::trap("paper static rebuild rollback");
        }
        Ok(())
    }
    pub(crate) fn delete_roundtrip(&self) -> Result<[u64; 6]> {
        let mut d = self.memory.write()?;
        if !d.frozen {
            return Err(Error::NotInstalled);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let id = key(17);
        let mut backing: Vec<_> = (0..u64::from(N)).map(key).collect();
        if d.extra_live {
            backing.push(key(EXTRA_INDEX));
        }
        let before = [d.memento.len(), d.breadcrumb.len(), d.aeris.len()];
        assert!(backing.binary_search(&id).is_ok());
        let m = d
            .memento
            .remove_known_present(&mut *a, id, &mut w)
            .expect("known Memento deletion");
        let b = d
            .breadcrumb
            .remove_known_present(&mut *a, &id, &mut w)
            .expect("known Breadcrumb deletion");
        let ar = d
            .aeris
            .remove_known_present(&mut *a, id, &backing, &mut w)
            .expect("known Aeris deletion with complete backing");
        assert!(m && b && ar);
        backing.retain(|k| *k != id);
        assert_eq!(
            [d.memento.len(), d.breadcrumb.len(), d.aeris.len()],
            [before[0] - 1, before[1] - 1, before[2] - 1]
        );
        assert_eq!(
            d.memento
                .try_insert(&mut *a, id, &mut w)
                .expect("Memento reinsert"),
            MementoInsert::Inserted
        );
        assert_eq!(
            d.breadcrumb
                .try_insert(&mut *a, &id, &mut w)
                .expect("Breadcrumb reinsert"),
            BreadcrumbInsert::Inserted
        );
        assert_eq!(
            d.aeris
                .try_insert(&mut *a, id, &mut w)
                .expect("Aeris reinsert"),
            AerisInsert::Inserted
        );
        assert!(
            d.memento
                .may_contain(&*a, id, &mut w)
                .expect("Memento restored member")
        );
        assert!(
            d.breadcrumb
                .may_contain(&*a, &id, &mut w)
                .expect("Breadcrumb restored member")
        );
        assert!(
            d.aeris
                .may_contain(&*a, id, &mut w)
                .expect("Aeris restored member")
        );
        Ok([
            u64::from(m),
            u64::from(b),
            u64::from(ar),
            d.memento.len(),
            d.breadcrumb.len(),
            d.aeris.len(),
        ])
    }
    pub(crate) fn reject_build(&self) -> Result<[u64; 3]> {
        let mut d = self.memory.write()?;
        if !d.frozen {
            return Err(Error::NotInstalled);
        }
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        let epoch = d.static_epoch;
        let ribbon = d.ribbon.as_mut().unwrap().replace(
            &mut *a,
            (0..u64::from(N))
                .map(|i| (key(i), value(i, epoch).to_le_bytes()))
                .collect(),
            RibbonBuildConfig {
                max_entries: 0,
                ..RibbonBuildConfig::default()
            },
            &mut w,
        );
        let phobic = d.phobic.as_mut().unwrap().replace(
            &mut *a,
            (0..u64::from(N)).map(key).collect(),
            PhobicBuildConfig {
                max_entries: 0,
                ..PhobicBuildConfig::default()
            },
            &mut w,
        );
        let zor = d.zor.as_mut().unwrap().replace(
            &mut *a,
            (0..u64::from(N)).map(key).collect(),
            ZorBuildConfig {
                max_entries: 0,
                ..ZorBuildConfig::default()
            },
            &mut w,
        );
        assert!(ribbon.is_err() && phobic.is_err() && zor.is_err());
        Ok([
            u64::from(ribbon.is_err()),
            u64::from(phobic.is_err()),
            u64::from(zor.is_err()),
        ])
    }
    pub(crate) fn refine_probe(&self) -> Result<Vec<u64>> {
        let mut d = self.memory.write()?;
        let mut a = self.service.provider.borrow_mut();
        let mut scratch = self.service.scratch.borrow();
        let buffer = &mut scratch[0];
        let mut w = buffer.workspace();
        if !d.probe_ready {
            return Err(Error::NotInstalled);
        }
        let q = d.probe_query;
        let backing = d.probe_keys;
        assert!(!backing.contains(&q));
        let before = d
            .aeris_probe
            .may_contain(&*a, q, &mut w)
            .expect("probe before");
        assert_eq!(
            d.aeris_probe
                .refine_false_positive(&mut *a, q, q, &backing, &mut w)
                .expect("Aeris refinement"),
            AerisRefinement::Refined
        );
        let after = d
            .aeris_probe
            .may_contain(&*a, q, &mut w)
            .expect("probe after");
        assert!(before && !after);
        d.probe_refined = true;
        Ok(vec![
            q,
            u64::from(before),
            u64::from(after),
            d.aeris_probe.refinement_count(),
        ])
    }
}

fn build_statics(
    d: &mut Mem::Data,
    s: &mut dyn Storage,
    w: &mut cdk_rsx_collections_minima::Workspace<'_>,
) {
    let entries = (0..u64::from(N))
        .map(|i| (key(i), value(i, d.static_epoch).to_le_bytes()))
        .collect();
    let ribbon = FrozenRibbon::build(
        s,
        entries,
        RibbonBuildConfig {
            max_entries: N as usize,
            max_rows: 8192,
            max_work_bytes: 256 * 1024,
            max_reductions: 4_000_000,
            ..RibbonBuildConfig::default()
        },
        w,
    )
    .expect("Ribbon construction");
    let phobic = FrozenPhobic::build(
        s,
        (0..u64::from(N)).map(key).collect(),
        PhobicBuildConfig::default(),
        w,
    )
    .expect("PHOBIC construction");
    let zor = FrozenZor::build(
        s,
        (0..u64::from(N)).map(key).collect(),
        ZorBuildConfig::default(),
        w,
    )
    .expect("ZOR construction");
    d.ribbon = Some(Box::new(ribbon));
    d.phobic = Some(Box::new(phobic));
    d.zor = Some(Box::new(zor));
}
fn rateless_step(
    d: &mut Mem::Data,
    s: &mut dyn Storage,
    budget: u32,
    w: &mut cdk_rsx_collections_minima::Workspace<'_>,
) -> (u32, u8) {
    let decoder = d.decoder.as_mut().expect("initialized Rateless session");
    if decoder.status() == DecodeStatus::Working {
        let p = decoder.advance(s, budget, w).expect("bounded decode");
        return (p.work, decoder_state(p.status));
    }
    if decoder.status() != DecodeStatus::AwaitingSymbol {
        return (0, decoder_state(decoder.status()));
    }
    if !d.source_ready {
        let p = d
            .source
            .as_mut()
            .unwrap()
            .next(s, budget, w)
            .expect("source symbol progress");
        if let Some(symbol) = p.symbol {
            d.saved_source = saved(symbol);
            d.source_ready = true;
        }
        return (p.work, decoder_state(decoder.status()));
    }
    let p = d
        .target
        .as_mut()
        .unwrap()
        .next(s, budget, w)
        .expect("target symbol progress");
    if let Some(target) = p.symbol {
        decoder
            .feed(s, unsaved(&d.saved_source), target, w)
            .expect("paired symbol admission");
        d.saved_source = Mem::SavedSymbol::default();
        d.source_ready = false;
    }
    (p.work, decoder_state(decoder.status()))
}

#[cfg(all(test, not(target_family = "wasm")))]
mod scratch_tests {
    use super::*;
    use std::{any::TypeId, panic::AssertUnwindSafe, rc::Rc};

    #[test]
    fn grouped_paper_endpoints_match_scalar_queries_in_original_order() {
        let provider = Rc::new(RefCell::new(
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::VecMemory::new()).unwrap(),
        ));
        let actor = cdk_rsx_store::Store::default()
            .install(&Mem::KEY, |scope| {
                memory::new(scope, &mut *provider.borrow_mut())
            })
            .unwrap();
        let lab = Lab::bind(
            actor.root(),
            provider,
            ScratchPool::new_in(ScratchAllocator::default()),
        );
        actor
            .with(|scope, _| {
                let view = lab.view(scope);
                let mut d = view.memory.write()?;
                let mut storage = lab.provider.borrow_mut();
                let mut buffer = NodeBuffer::new();
                let mut workspace = buffer.workspace();
                for i in 0..N {
                    d.dd.observe(&mut *storage, f64::from(i + 1), &mut workspace)
                        .unwrap();
                    d.exa
                        .observe(&mut *storage, &key(u64::from(i)), &mut workspace)
                        .unwrap();
                }
                d.frozen = true;
                Ok(())
            })
            .unwrap();
        for start in [0, 100, 2047, u64::MAX - 31, u64::MAX - 17, u64::MAX] {
            for count in 1..=32 {
                let expected = actor
                    .read(|scope, _| {
                        let view = lab.view(scope);
                        let d = view.memory.read()?;
                        let storage = lab.provider.borrow();
                        let mut buffer = NodeBuffer::new();
                        let mut workspace = buffer.workspace();
                        let mut sum = 0.0;
                        for i in 0..count {
                            let numerator = start.wrapping_add(u64::from(i) * 17) % 101;
                            sum +=
                                d.dd.quantile(&*storage, numerator, 100, &mut workspace)
                                    .unwrap()
                                    .unwrap();
                        }
                        Ok(sum)
                    })
                    .unwrap();
                let quantiles = actor
                    .with(|scope, _| lab.view(scope).measure(7, 0, start, count))
                    .unwrap();
                assert_eq!(quantiles.estimate.to_bits(), expected.to_bits());
                assert_eq!(quantiles.found, u32::from(count));
                let duplicates = actor
                    .with(|scope, _| lab.view(scope).measure(8, 1, start, count))
                    .unwrap();
                assert_eq!(duplicates.checksum, 0);
                assert_eq!(duplicates.found, u32::from(count));
            }
        }
    }

    #[test]
    fn slots_reuse_initialized_bytes_and_the_selected_allocator() {
        let pool = ScratchPool::new_in(ScratchAllocator::default());
        let pointer;
        {
            let mut slots = pool.borrow();
            assert!(
                slots
                    .iter()
                    .all(|slot| slot.0.iter().all(|byte| *byte == 0))
            );
            pointer = slots[0].0.as_ptr() as usize;
            let retained = cdk_rsx_engine_nyxus::contains(
                pointer..pointer + core::mem::size_of::<[NodeBuffer; 2]>(),
            );
            assert_eq!(
                retained,
                TypeId::of::<ScratchAllocator>() == TypeId::of::<cdk_rsx_engine_nyxus::Nyxus>(),
            );
            let [first, second] = &mut *slots;
            first.workspace().bytes_mut().fill(3);
            second.workspace().bytes_mut().fill(7);
        }
        let slots = pool.borrow();
        assert_eq!(slots[0].0.as_ptr() as usize, pointer);
        assert!(slots[0].0.iter().all(|byte| *byte == 3));
        assert!(slots[1].0.iter().all(|byte| *byte == 7));
    }

    #[test]
    fn a_nested_loan_rejects_without_replacing_live_scratch() {
        let pool = ScratchPool::new_in(ScratchAllocator::default());
        let mut outer = pool.borrow();
        outer[0].0[0] = 19;
        assert!(std::panic::catch_unwind(AssertUnwindSafe(|| pool.borrow())).is_err());
        assert_eq!(outer[0].0[0], 19);
        drop(outer);
        assert_eq!(pool.borrow()[0].0[0], 19);
    }

    #[test]
    fn dropping_the_transient_service_releases_its_provider_lease() {
        let provider = Rc::new(RefCell::new(
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::VecMemory::new()).unwrap(),
        ));
        let actor = cdk_rsx_store::Store::default()
            .install(&Mem::KEY, |scope| {
                memory::new(scope, &mut *provider.borrow_mut())
            })
            .unwrap();
        let descriptor = provider.borrow().root();
        let image = provider.borrow().with_memory(Clone::clone);
        let weak = Rc::downgrade(&provider);
        let lab = Lab::bind(
            actor.root(),
            provider,
            ScratchPool::new_in(ScratchAllocator::default()),
        );
        lab.scratch.borrow()[0].0[0] = 23;
        assert!(weak.upgrade().is_some());
        drop(lab);
        assert!(weak.upgrade().is_none());
        let reopened = cdk_rsx_engine_minima::Arena::open(image, descriptor).unwrap();
        drop(reopened);
    }
}
