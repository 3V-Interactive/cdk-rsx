use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

fn symbol(
    e: &mut RatelessEncoder,
    a: &mut dyn Storage,
    w: &mut Workspace<'_>,
    budget: u32,
) -> RatelessSymbol {
    loop {
        let p = e.next(a, budget, w).unwrap();
        assert!(p.work <= budget);
        if let Some(s) = p.symbol {
            return s;
        }
    }
}
fn config(a: usize, b: usize) -> DecodeConfig {
    DecodeConfig {
        source_version: 40,
        target_version: 41,
        seed: 1234,
        source_items: a as u32,
        target_items: b as u32,
        max_symbols: 2048,
        max_differences: (a + b) as u32,
    }
}
fn encoder(
    storage: &mut dyn Storage,
    version: u64,
    seed: u64,
    ids: &[u64],
    w: &mut Workspace<'_>,
) -> RatelessEncoder {
    let mut e = RatelessEncoder::new(storage, version, seed, ids.len() as u32, 2048).unwrap();
    e.add_sorted(storage, ids, w).unwrap();
    e
}
fn run(a: &[u64], b: &[u64], budget: u32, seed: u64) {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut x = encoder(&mut arena, 40, seed, a, &mut w);
    let mut y = encoder(&mut arena, 41, seed, b, &mut w);
    let mut cfg = config(a.len(), b.len());
    cfg.seed = seed;
    let mut d = RatelessDecoder::new(&mut arena, cfg).unwrap();
    for _ in 0..cfg.max_symbols {
        let source = symbol(&mut x, &mut arena, &mut w, budget);
        let target = symbol(&mut y, &mut arena, &mut w, budget);
        d.feed(&arena, source, target, &mut w).unwrap();
        while d.status() == DecodeStatus::Working {
            let p = d.advance(&mut arena, budget, &mut w).unwrap();
            assert!(p.work <= budget);
        }
        if d.status() == DecodeStatus::Complete {
            break;
        }
        assert_eq!(d.status(), DecodeStatus::AwaitingSymbol);
        assert!(d.difference(&arena, 0, &mut w).is_err());
    }
    assert_eq!(d.status(), DecodeStatus::Complete);
    let a: BTreeSet<_> = a.iter().copied().collect();
    let b: BTreeSet<_> = b.iter().copied().collect();
    let expected: BTreeSet<_> = a
        .difference(&b)
        .map(|x| (*x, 1))
        .chain(b.difference(&a).map(|x| (*x, -1)))
        .collect();
    let actual: BTreeSet<_> = (0..d.recovered())
        .map(|i| d.difference(&arena, i, &mut w).unwrap().unwrap())
        .collect();
    assert_eq!(expected, actual);
    assert_eq!(d.difference(&arena, d.recovered(), &mut w).unwrap(), None);
}

#[test]
fn official_mapping_expression_vectors() {
    // Independent fixture from pinned authors' mapping.go, evaluated by Python
    // math using the Go expression verbatim (not this mapper or stream heap).
    for (seed, expected) in [
        (123456789, [0, 1, 2, 6, 8, 13, 30, 39, 43, 58, 133, 208]),
        (1, [0, 1, 2, 3, 6, 11, 19, 44, 116, 122, 341, 972]),
        (
            0x1234_5678_9abc_def0,
            [0, 1, 2, 6, 10, 31, 83, 271, 465, 673, 1085, 6250],
        ),
    ] {
        let mut e = (0, seed, seed, 0, 1);
        for next in expected {
            assert_eq!(e.3, next);
            advance(&mut e);
        }
    }
    // A zero hash remains bounded, and rounded near-maximum PRNG output cannot
    // yield a repeated mapped index/infinite encoder loop.
    let mut zero = (0, 0, 0, 0, 1);
    advance(&mut zero);
    assert!(zero.3 > 0);
    let mut end = (0, 0, u64::MAX, u64::MAX - 1, 1);
    advance(&mut end);
    assert_eq!(end.3, u64::MAX);
}

// Independent specialization of the published XXH64 short-input path.
fn ref_hash(id: u64, seed: u64) -> u64 {
    let mut h = seed.wrapping_add(0x27d4_eb2f_1656_67c5).wrapping_add(8);
    h ^= id
        .wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        .rotate_left(31)
        .wrapping_mul(0x9e37_79b1_85eb_ca87);
    h = h
        .rotate_left(27)
        .wrapping_mul(0x9e37_79b1_85eb_ca87)
        .wrapping_add(0x85eb_ca77_c2b2_ae63);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h ^= h >> 29;
    h = h.wrapping_mul(0x1656_67b1_9e37_79f9);
    h ^ (h >> 32)
}
#[test]
fn complete_symbol_sequence_matches_direct_reference() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let ids: Vec<_> = (0..127).map(|i| i * 100003).collect();
    let mut e = encoder(&mut arena, 40, 1234, &ids, &mut w);
    let mut state: Vec<_> = ids
        .iter()
        .map(|&id| (id, ref_hash(id, 1234), 0u64))
        .collect();
    for i in 0..256 {
        let mut expected = CodedSymbol::default();
        for (id, prng, next) in &mut state {
            if *next == i {
                expected.xor ^= *id;
                expected.checksum ^= ref_hash(*id, 1234);
                expected.count += 1;
                *prng = prng.wrapping_mul(0xda94_2042_e4dd_58b5);
                // Same author expression; direct per-element model has no heap.
                *next += (((*next as f64) + 1.5)
                    * ((1u64 << 32) as f64 / ((*prng as f64) + 1.0).sqrt() - 1.0))
                    .ceil() as u64;
            }
        }
        let got = symbol(&mut e, &mut arena, &mut w, 7);
        assert_eq!(got.index, i as u32);
        assert_eq!(got.coded, expected);
    }
}
#[test]
fn exact_signed_set_differences_across_streams() {
    run(&[], &[], 1, 0);
    run(&[0], &[], 1, 17);
    run(&[], &[0], 3, 1234);
    run(&[0, 2, 3, u64::MAX], &[0, 1, 3], 1, 1234);
    for seed in 0..12 {
        let a: Vec<_> = (0..90)
            .filter(|i| (i * 31 + seed) % 7 != 0)
            .map(|i| i * 1009)
            .collect();
        let b: Vec<_> = (0..100)
            .filter(|i| (i * 17 + seed) % 11 != 0)
            .map(|i| i * 1009)
            .collect();
        run(&a, &b, 13, seed);
    }
}
#[test]
fn admission_errors_do_not_publish_or_advance() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut b = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut x = RatelessEncoder::new(&mut a, 40, 1234, 4, 10).unwrap();
    assert!(x.add_sorted(&mut a, &[2, 2], &mut w).is_err());
    assert_eq!(x.source_items(), 0);
    x.add_sorted(&mut a, &[1, 2], &mut w).unwrap();
    assert!(x.add_sorted(&mut a, &[2, 3], &mut w).is_err());
    assert_eq!(x.source_items(), 2);
    assert!(x.next(&mut b, 1, &mut w).is_err());
    assert_eq!(x.next_index(), 0);
    assert!(x.next(&mut a, 0, &mut w).is_err());
    let source = symbol(&mut x, &mut a, &mut w, 1);
    assert!(x.add_sorted(&mut a, &[3], &mut w).is_err());
    let mut y = encoder(&mut a, 41, 1234, &[3], &mut w);
    let target = symbol(&mut y, &mut a, &mut w, 1);
    let mut d = RatelessDecoder::new(&mut a, config(2, 1)).unwrap();
    for bad in [
        RatelessSymbol { index: 1, ..source },
        RatelessSymbol {
            version: 41,
            ..source
        },
        RatelessSymbol { seed: 0, ..source },
        RatelessSymbol {
            source_items: 5,
            ..source
        },
        RatelessSymbol {
            coded: CodedSymbol {
                count: -1,
                ..source.coded
            },
            ..source
        },
    ] {
        assert!(d.feed(&a, bad, target, &mut w).is_err());
        assert_eq!(d.status(), DecodeStatus::AwaitingSymbol);
        assert_eq!(d.received(), 0);
    }
    assert!(d.feed(&b, source, target, &mut w).is_err());
    d.feed(&a, source, target, &mut w).unwrap();
    assert!(d.feed(&a, source, target, &mut w).is_err());
    assert!(d.advance(&mut b, 1, &mut w).is_err());
    assert_eq!(d.received(), 0);
}
#[test]
fn incomplete_or_corrupted_stream_never_exposes_difference() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut cfg = config(2, 2);
    cfg.max_symbols = 1;
    let mut x = encoder(&mut a, 40, 1234, &[1, 2], &mut w);
    let mut y = encoder(&mut a, 41, 1234, &[3, 4], &mut w);
    let source = symbol(&mut x, &mut a, &mut w, 1);
    let target = symbol(&mut y, &mut a, &mut w, 1);
    let mut d = RatelessDecoder::new(&mut a, cfg).unwrap();
    d.feed(&a, source, target, &mut w).unwrap();
    while d.status() == DecodeStatus::Working {
        d.advance(&mut a, 1, &mut w).unwrap();
    }
    assert_eq!(d.status(), DecodeStatus::SymbolLimit);
    assert!(d.difference(&a, 0, &mut w).is_err());
    // Checksum cancellation with a nonzero XOR is not an empty symbol.
    let mut d = RatelessDecoder::new(&mut a, cfg).unwrap();
    let forged = RatelessSymbol {
        coded: CodedSymbol {
            checksum: target.coded.checksum,
            xor: target.coded.xor ^ 9,
            count: 2,
        },
        ..source
    };
    d.feed(&a, forged, target, &mut w).unwrap();
    while d.status() == DecodeStatus::Working {
        d.advance(&mut a, 1, &mut w).unwrap();
    }
    assert_eq!(d.status(), DecodeStatus::SymbolLimit);
    cfg = config(1, 0);
    cfg.max_differences = 0;
    let mut x = encoder(&mut a, 40, 1234, &[123], &mut w);
    let mut y = encoder(&mut a, 41, 1234, &[], &mut w);
    let mut d = RatelessDecoder::new(&mut a, cfg).unwrap();
    let source = symbol(&mut x, &mut a, &mut w, 1);
    let target = symbol(&mut y, &mut a, &mut w, 1);
    d.feed(&a, source, target, &mut w).unwrap();
    while d.status() == DecodeStatus::Working {
        d.advance(&mut a, 1, &mut w).unwrap();
    }
    assert_eq!(d.status(), DecodeStatus::DifferenceLimit);
    assert_eq!(d.recovered(), 0);
}
#[test]
fn retained_partial_encoder_and_decoder_survive_provider_reopen() {
    fn retained<T: NyxusData>() {}
    retained::<RatelessEncoder>();
    retained::<RatelessDecoder>();
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut x = encoder(&mut a, 40, 1234, &[1, 2, 3], &mut w);
    let mut y = encoder(&mut a, 41, 1234, &[2, 4, 5], &mut w);
    let mut d = RatelessDecoder::new(&mut a, config(3, 3)).unwrap();
    assert_eq!(x.next(&mut a, 1, &mut w).unwrap().symbol, None);
    let root = a.root();
    let memory = a.into_memory().unwrap();
    let mut a = Arena::open(memory, root).unwrap();
    loop {
        let s = symbol(&mut x, &mut a, &mut w, 1);
        let t = symbol(&mut y, &mut a, &mut w, 1);
        d.feed(&a, s, t, &mut w).unwrap();
        while d.status() == DecodeStatus::Working {
            d.advance(&mut a, 1, &mut w).unwrap();
            let root = a.root();
            let memory = a.into_memory().unwrap();
            a = Arena::open(memory, root).unwrap();
        }
        if d.status() == DecodeStatus::Complete {
            break;
        }
        assert_eq!(d.status(), DecodeStatus::AwaitingSymbol);
    }
    let result: BTreeSet<_> = (0..d.recovered())
        .map(|i| d.difference(&a, i, &mut w).unwrap().unwrap())
        .collect();
    assert_eq!(result, BTreeSet::from([(1, 1), (3, 1), (4, -1), (5, -1)]));
}

struct Counted {
    bytes: VecMemory,
    reads: Rc<RefCell<Vec<usize>>>,
    writes: Rc<RefCell<Vec<usize>>>,
}
// SAFETY: exclusively owned provider; shared data is an observation log only.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.bytes.grow_to(n)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.reads.borrow_mut().push(out.len());
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes.borrow_mut().push(bytes.len());
        self.bytes.write(at, bytes)
    }
}
#[test]
fn narrow_record_reads_and_owned_drop() {
    let reads = Rc::new(RefCell::new(Vec::new()));
    let mut a = Arena::format(Counted {
        bytes: VecMemory::new(),
        reads: reads.clone(),
        writes: Rc::default(),
    })
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut e = encoder(&mut a, 40, 1234, &[1, 2, 3], &mut w);
    let root = a.root();
    assert_eq!(root.allocated_blocks(), 1);
    reads.borrow_mut().clear();
    e.next(&mut a, 1, &mut w).unwrap();
    assert_eq!(*reads.borrow(), [40, 80, 40]);
    drop(e);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn sibling_grouping_preserves_scalar_heap_order_across_node_boundaries() {
    let reads = Rc::new(RefCell::new(Vec::new()));
    let mut arena = Arena::format(Counted {
        bytes: VecMemory::new(),
        reads: reads.clone(),
        writes: Rc::default(),
    })
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut heap = FixedVec::new(&mut arena).unwrap();
    let path = [0, 2, 5, 11, 24, 50, 101];
    let mut reference: Vec<Entry> = (0..205)
        .map(|i| {
            let priority = path
                .iter()
                .position(|&p| p == i)
                .map_or(100 + i, |p| p as u64);
            (i, i + 1, i + 2, priority, 1)
        })
        .collect();
    for entry in &reference {
        heap.push(&mut arena, entry, &mut workspace).unwrap();
    }
    let value = (999, 1000, 1001, u64::MAX, -1);
    // Scalar binary-heap replacement from the pre-grouping implementation.
    let mut at = 0;
    while at * 2 + 1 < reference.len() {
        let mut child = at * 2 + 1;
        if child + 1 < reference.len() && reference[child + 1].3 < reference[child].3 {
            child += 1;
        }
        if reference[child].3 >= value.3 {
            break;
        }
        reference[at] = reference[child];
        at = child;
    }
    reference[at] = value;
    reads.borrow_mut().clear();
    fix_head(&mut heap, &mut arena, value, &mut workspace);
    let traffic = reads.borrow().clone();
    assert!(traffic.contains(&80));
    assert!(
        traffic.windows(2).any(|pair| pair == [40, 40]),
        "siblings 101/102 straddle a 40-byte-record node"
    );
    assert!(traffic.iter().all(|&len| len == 40 || len == 80));
    for (index, expected) in reference.into_iter().enumerate() {
        assert_eq!(
            heap.get(&arena, index as u64, &mut workspace).unwrap(),
            Some(expected)
        );
    }
}

#[test]
fn snapshot_import_batches_exact_entries_across_node_edges_without_reads() {
    let reads = Rc::new(RefCell::new(Vec::new()));
    let writes = Rc::new(RefCell::new(Vec::new()));
    let mut arena = Arena::format(Counted {
        bytes: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
    })
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut encoder = RatelessEncoder::new(&mut arena, 40, 1234, 4096, 2048).unwrap();
    for range in [0..1u64, 1..101, 101..307, 307..4096] {
        reads.borrow_mut().clear();
        writes.borrow_mut().clear();
        let ids: Vec<_> = range.clone().collect();
        encoder.add_sorted(&mut arena, &ids, &mut w).unwrap();
        assert!(reads.borrow().is_empty());
        assert_eq!(
            writes.borrow().iter().sum::<usize>(),
            ids.len() * Entry::WIDTH
        );
        assert!(
            writes.borrow().len()
                <= ids.len().div_ceil(32)
                    + ids
                        .len()
                        .div_ceil(FixedVec::<Entry>::VALUES_PER_NODE as usize)
        );
        for id in range {
            let h = ref_hash(id, 1234);
            assert_eq!(
                encoder.heap.get(&arena, id, &mut w).unwrap(),
                Some((id, h, h, 0, 1))
            );
        }
    }
    assert_eq!(encoder.source_items(), 4096);
}

#[test]
fn malicious_duplicate_identity_blocks_with_bounded_progress() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut cfg = config(2, 0);
    cfg.max_symbols = 4;
    let mut d = RatelessDecoder::new(&mut a, cfg).unwrap();
    let empty = RatelessSymbol {
        version: 41,
        seed: 1234,
        index: 0,
        source_items: 0,
        coded: CodedSymbol::default(),
    };
    // A hostile source advertises a two-element multiset [id,id], violating the
    // admitted set contract. Its symbol-zero XOR/checksum cancel but count=2.
    let source = RatelessSymbol {
        version: 40,
        seed: 1234,
        index: 0,
        source_items: 2,
        coded: CodedSymbol {
            xor: 0,
            checksum: 0,
            count: 2,
        },
    };
    d.feed(&a, source, empty, &mut w).unwrap();
    while d.status() == DecodeStatus::Working {
        assert!(d.advance(&mut a, 1, &mut w).unwrap().work <= 1);
    }
    assert_eq!(d.status(), DecodeStatus::AwaitingSymbol);
    let id = (0..100)
        .find(|&id| {
            let h = checksum(id, 1234);
            let mut entry = (id, h, h, 0, 1);
            advance(&mut entry);
            entry.3 == 1
        })
        .unwrap();
    let source = RatelessSymbol {
        index: 1,
        coded: CodedSymbol {
            xor: id,
            checksum: checksum(id, 1234),
            count: 1,
        },
        ..source
    };
    d.feed(&a, source, RatelessSymbol { index: 1, ..empty }, &mut w)
        .unwrap();
    for _ in 0..32 {
        if d.status() != DecodeStatus::Working {
            break;
        }
        assert!(d.advance(&mut a, 1, &mut w).unwrap().work <= 1);
    }
    assert_eq!(d.status(), DecodeStatus::InvalidStream);
    assert!(d.difference(&a, 0, &mut w).is_err());
}

struct FailWrite<'a> {
    inner: &'a mut dyn Storage,
}
impl Storage for FailWrite<'_> {
    fn root(&self) -> crate::Root {
        self.inner.root()
    }
    fn allocate(&mut self, id: crate::CollectionId) -> Result<crate::Block> {
        self.inner.allocate(id)
    }
    fn validate(&self, id: crate::CollectionId) -> Result<()> {
        self.inner.validate(id)
    }
    fn read(&self, block: crate::BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(block, at, out)
    }
    fn write(&mut self, _block: crate::BlockRef<'_>, _at: u64, _bytes: &[u8]) -> Result<()> {
        Err(Error::Capacity)
    }
    fn read_collection(
        &self,
        block: crate::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        _block: crate::CollectionBlockRef<'_>,
        _at: u64,
        _bytes: &[u8],
    ) -> Result<()> {
        Err(Error::Capacity)
    }
}
#[test]
fn mutation_fault_traps_during_snapshot_import() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut e = RatelessEncoder::new(&mut a, 1, 1, 10, 100).unwrap();
    let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.add_sorted(&mut FailWrite { inner: &mut a }, &[1, 2, 3], &mut w)
    }));
    assert!(trapped.is_err());
    // The aborted image is discarded; actual rollback belongs to the IC fixture.
}

#[test]
fn million_item_admission_is_explicit_and_lazy() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let e = RatelessEncoder::new(&mut a, 1, 2, 1_048_576, 4_194_304).unwrap();
    assert_eq!(e.allocated_blocks(), 0);
    assert!(RatelessEncoder::new(&mut a, 1, 2, 1_048_577, 1).is_err());
    let config = DecodeConfig {
        source_version: 1,
        target_version: 2,
        seed: 3,
        source_items: 1_048_576,
        target_items: 1_048_576,
        max_symbols: 4_194_304,
        max_differences: 2_097_152,
    };
    let decoder = RatelessDecoder::new(&mut a, config).unwrap();
    assert_eq!(decoder.allocated_blocks(), 0);
    assert!(
        RatelessDecoder::new(
            &mut a,
            DecodeConfig {
                max_symbols: 4_194_305,
                ..config
            }
        )
        .is_err()
    );
}
