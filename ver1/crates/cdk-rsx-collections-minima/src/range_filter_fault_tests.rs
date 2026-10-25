//! Fault boundaries shared by the three independently implemented filters.
use crate::aeris::{AerisConfig, AerisFilter, AerisInsert};
use crate::breadcrumb::{BreadcrumbConfig, BreadcrumbFilter, BreadcrumbInsert};
use crate::memento::{MementoConfig, MementoFilter, MementoInsert};
use crate::{Arena, Block, CollectionId, Error, NodeBuffer, Result, Root, Storage};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

struct FaultStorage<'a> {
    arena: &'a mut Arena<VecMemory>,
    fail_reads: bool,
    fail_allocation: bool,
    fail_write: Option<usize>,
    writes: usize,
}
impl Storage for FaultStorage<'_> {
    fn root(&self) -> Root {
        self.arena.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.arena.same_root(root)
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        if self.fail_allocation {
            return Err(Error::Capacity);
        }
        self.arena.allocate(owner)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.arena.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        if self.fail_reads {
            return Err(Error::InvalidInput("injected range-filter read"));
        }
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        if self.fail_write == Some(self.writes) {
            return Err(Error::Capacity);
        }
        self.arena.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        if self.fail_reads {
            return Err(Error::InvalidInput("injected range-filter read"));
        }
        self.arena.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.writes += 1;
        if self.fail_write == Some(self.writes) {
            return Err(Error::Capacity);
        }
        self.arena.write_collection(block, at, bytes)
    }
}
fn image(arena: &Arena<VecMemory>) -> Vec<u8> {
    arena.with_memory(|m| {
        let mut out = vec![0; m.len() as usize];
        m.read(0, &mut out).unwrap();
        out
    })
}
fn memento() -> MementoConfig {
    MementoConfig {
        quotient_bits: 8,
        fingerprint_bits: 8,
        max_range_len: 16,
        max_keys: 512,
        max_shift_slots: 256,
        seed: 99,
    }
}
fn breadcrumb() -> BreadcrumbConfig {
    BreadcrumbConfig {
        primary_buckets: 4,
        seed: 77,
    }
}
fn aeris() -> AerisConfig {
    AerisConfig {
        quotient_bits: 8,
        remainder_bits: 2,
        max_range_len: 16,
        max_keys: 512,
        max_shift_slots: 256,
        max_fingerprint_bits: 128,
        seed: 99,
    }
}

#[test]
fn shared_aeris_identity_and_unchanged_breadcrumb_primary_skip_payload_writes() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut adaptive = AerisFilter::new(&mut arena, aeris()).unwrap();
    assert_eq!(
        adaptive.try_insert(&mut arena, 277, &mut w).unwrap(),
        AerisInsert::Inserted
    );
    let before = image(&arena);
    let slots = adaptive.encoded_slots();
    {
        let mut faulty = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: false,
            fail_write: Some(1),
            writes: 0,
        };
        assert_eq!(
            adaptive.try_insert(&mut faulty, 901, &mut w).unwrap(),
            AerisInsert::Inserted
        );
        assert_eq!(faulty.writes, 0);
    }
    assert_eq!(adaptive.len(), 2);
    assert_eq!(adaptive.encoded_slots(), slots);
    assert_eq!(image(&arena), before);
    assert!(
        adaptive
            .remove_known_present(&mut arena, 277, &[277, 901], &mut w)
            .unwrap()
    );
    assert!(adaptive.may_contain(&arena, 901, &mut w).unwrap());

    let mut breadcrumb = BreadcrumbFilter::new(&mut arena, breadcrumb()).unwrap();
    for _ in 0..crate::breadcrumb::BREADCRUMB_PRIMARY_CAPACITY {
        assert_eq!(
            breadcrumb.try_insert(&mut arena, &42u64, &mut w).unwrap(),
            BreadcrumbInsert::Inserted
        );
    }
    let mut faulty = FaultStorage {
        arena: &mut arena,
        fail_reads: false,
        fail_allocation: false,
        fail_write: Some(2),
        writes: 0,
    };
    assert_eq!(
        breadcrumb.try_insert(&mut faulty, &42, &mut w).unwrap(),
        BreadcrumbInsert::Inserted
    );
    assert_eq!(faulty.writes, 1);
    assert_eq!(
        breadcrumb.count(&faulty, &42, &mut w).unwrap(),
        crate::breadcrumb::BREADCRUMB_PRIMARY_CAPACITY as u64 + 1
    );
}

#[test]
fn preflight_provider_read_rejections_leave_all_three_filters_and_bytes_unchanged() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut m = MementoFilter::new(&mut arena, memento()).unwrap();
    let mut b = BreadcrumbFilter::new(&mut arena, breadcrumb()).unwrap();
    let mut a = AerisFilter::new(&mut arena, aeris()).unwrap();
    assert_eq!(
        m.try_insert(&mut arena, 42, &mut w).unwrap(),
        MementoInsert::Inserted
    );
    assert_eq!(
        b.try_insert(&mut arena, &42u64, &mut w).unwrap(),
        BreadcrumbInsert::Inserted
    );
    for key in [272, 901] {
        assert_eq!(
            a.try_insert(&mut arena, key, &mut w).unwrap(),
            AerisInsert::Inserted
        );
    }
    let before = image(&arena);
    let control = (
        m.len(),
        m.encoded_slots(),
        b.len(),
        a.len(),
        a.encoded_slots(),
        a.refinement_count(),
    );
    {
        let mut faulty = FaultStorage {
            arena: &mut arena,
            fail_reads: true,
            fail_allocation: false,
            fail_write: None,
            writes: 0,
        };
        assert!(m.try_insert(&mut faulty, 43, &mut w).is_err());
        assert!(m.remove_known_present(&mut faulty, 42, &mut w).is_err());
        assert!(b.try_insert(&mut faulty, &43, &mut w).is_err());
        assert!(b.remove_known_present(&mut faulty, &42, &mut w).is_err());
        assert!(a.try_insert(&mut faulty, 43, &mut w).is_err());
        assert!(
            a.remove_known_present(&mut faulty, 272, &[272, 901], &mut w)
                .is_err()
        );
        assert!(
            a.refine_false_positive(&mut faulty, 277, 277, &[272, 901], &mut w)
                .is_err()
        );
        assert_eq!(faulty.writes, 0);
    }
    assert_eq!(image(&arena), before);
    assert_eq!(
        (
            m.len(),
            m.encoded_slots(),
            b.len(),
            a.len(),
            a.encoded_slots(),
            a.refinement_count()
        ),
        control
    );
    assert!(m.may_contain(&arena, 42, &mut w).unwrap());
    assert!(b.may_contain(&arena, &42, &mut w).unwrap());
    assert!(a.may_contain(&arena, 272, &mut w).unwrap());
    assert!(a.may_contain(&arena, 901, &mut w).unwrap());
}

#[test]
fn late_mutation_faults_abort_instead_of_returning_a_partial_success_or_error() {
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = MementoFilter::new(&mut arena, memento()).unwrap();
        let mut faulty = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: false,
            fail_write: Some(2),
            writes: 0,
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| filter.try_insert(
                &mut faulty,
                42,
                &mut w
            )))
            .is_err()
        );
        assert_eq!(faulty.writes, 2);
    }
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = BreadcrumbFilter::new(&mut arena, breadcrumb()).unwrap();
        for _ in 0..48 {
            assert_eq!(
                filter.try_insert(&mut arena, &0u64, &mut w).unwrap(),
                BreadcrumbInsert::Inserted
            );
        }
        let original = crate::hash::xxh64(&0u64.to_le_bytes(), 77);
        let key = (1..100_000u64)
            .find(|key| {
                let hash = crate::hash::xxh64(&key.to_le_bytes(), 77);
                (hash >> 12) & 3 == (original >> 12) & 3 && hash & 4095 < original & 4095
            })
            .unwrap();
        let mut faulty = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: false,
            fail_write: Some(2),
            writes: 0,
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| filter.try_insert(
                &mut faulty,
                &key,
                &mut w
            )))
            .is_err()
        );
        assert_eq!(faulty.writes, 2);
    }
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = AerisFilter::new(&mut arena, aeris()).unwrap();
        let mut faulty = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: false,
            fail_write: Some(2),
            writes: 0,
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| filter.try_insert(
                &mut faulty,
                42,
                &mut w
            )))
            .is_err()
        );
        assert_eq!(faulty.writes, 2);
    }
    // Native catch_unwind sees the execution's aborted partial image. These
    // tests establish the trap boundary, not IC rollback or a local undo scheme.
}

struct ReadStorage<'a> {
    arena: &'a Arena<VecMemory>,
    reads: RefCell<Vec<(u64, usize)>>,
}
impl Storage for ReadStorage<'_> {
    fn root(&self) -> Root {
        self.arena.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.arena.same_root(root)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.arena.validate(owner)
    }
    fn allocate(&mut self, _: CollectionId) -> Result<Block> {
        panic!("read path allocated backing")
    }
    fn write(&mut self, _: BlockRef<'_>, _: u64, _: &[u8]) -> Result<()> {
        panic!("read path changed backing")
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.reads.borrow_mut().push((at, out.len()));
        self.arena.read(block, at, out)
    }
    fn write_collection(
        &mut self,
        _: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        _: u64,
        _: &[u8],
    ) -> Result<()> {
        panic!("read path changed backing")
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.reads.borrow_mut().push((at, out.len()));
        self.arena.read_collection(block, at, out)
    }
}

#[test]
fn complete_aeris_preflight_reads_each_payload_node_once_without_image_padding() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let config = AerisConfig {
        quotient_bits: 12,
        remainder_bits: 20,
        ..aeris()
    };
    let mut filter = AerisFilter::new(&mut arena, config).unwrap();
    let keys: Vec<_> = (0..128).map(|key| key * 37).collect();
    assert!(
        filter
            .try_insert_many(&mut arena, &keys, &mut w)
            .unwrap()
            .iter()
            .all(|result| *result == AerisInsert::Inserted)
    );
    let before = image(&arena);
    let mut storage = ReadStorage {
        arena: &arena,
        reads: RefCell::new(Vec::new()),
    };
    assert_eq!(
        filter
            .refine_false_positive(&mut storage, keys[0], keys[0], &keys, &mut w)
            .unwrap(),
        crate::aeris::AerisRefinement::NotFalsePositive
    );
    let reads = storage.reads.take();
    let metadata_bytes = (4096usize + config.max_shift_slots as usize).div_ceil(64) * 24;
    assert_eq!(reads[0].1, metadata_bytes);
    let mut source_nodes = std::collections::BTreeSet::new();
    for (at, bytes) in &reads {
        assert_ne!(*bytes, 0);
        assert_eq!(*at / 4096, (*at + *bytes as u64 - 1) / 4096);
        assert!(source_nodes.insert(*at / 4096), "repeated source node");
    }
    assert!(reads.len() > 2, "fixture must span payload nodes");
    assert!(reads.iter().map(|(_, bytes)| bytes).sum::<usize>() < filter.payload_bytes() as usize);
    assert_eq!(filter.len(), keys.len() as u64);
    assert_eq!(image(&arena), before);
    eprintln!("Aeris complete preflight reads={reads:?}");
}

#[test]
fn point_queries_borrow_metadata_and_only_the_selected_run_payload() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut m = MementoFilter::new(
        &mut arena,
        MementoConfig {
            quotient_bits: 12,
            fingerprint_bits: 16,
            ..memento()
        },
    )
    .unwrap();
    let mut a = AerisFilter::new(
        &mut arena,
        AerisConfig {
            quotient_bits: 12,
            remainder_bits: 8,
            ..aeris()
        },
    )
    .unwrap();
    let mut b = BreadcrumbFilter::<u64>::new(
        &mut arena,
        BreadcrumbConfig {
            primary_buckets: 256,
            ..breadcrumb()
        },
    )
    .unwrap();
    for key in 0..128u64 {
        assert_eq!(
            m.try_insert(&mut arena, key, &mut w).unwrap(),
            MementoInsert::Inserted
        );
        assert_eq!(
            a.try_insert(&mut arena, key, &mut w).unwrap(),
            AerisInsert::Inserted
        );
        assert_eq!(
            b.try_insert(&mut arena, &key, &mut w).unwrap(),
            BreadcrumbInsert::Inserted
        );
    }
    let storage = ReadStorage {
        arena: &arena,
        reads: RefCell::new(Vec::new()),
    };
    assert!(m.may_contain_range(&storage, 1, 0, &mut w).is_err());
    assert!(a.may_contain_range(&storage, 0, 16, &mut w).is_err());
    assert!(storage.reads.borrow().is_empty());
    assert!(m.may_contain(&storage, 42, &mut w).unwrap());
    let memento_reads = storage.reads.take();
    assert_eq!(memento_reads.len(), 2);
    assert!(memento_reads.iter().map(|(_, bytes)| bytes).sum::<usize>() <= 1088 + 64);
    assert!(a.may_contain(&storage, 42, &mut w).unwrap());
    let aeris_reads = storage.reads.take();
    assert_eq!(aeris_reads.len(), 2);
    assert!(aeris_reads.iter().map(|(_, bytes)| bytes).sum::<usize>() <= 1632 + 64);
    assert!(b.may_contain(&storage, &42, &mut w).unwrap());
    assert_eq!(
        storage
            .reads
            .take()
            .iter()
            .map(|(_, bytes)| bytes)
            .sum::<usize>(),
        64
    );
    let mut cursor = Some(0);
    let mut enumerated = 0;
    while let Some(at) = cursor {
        cursor = b
            .scan_fingerprints(&storage, at, 256, |_| enumerated += 1, &mut w)
            .unwrap();
    }
    let scan_reads = storage.reads.take();
    assert_eq!(enumerated, 128);
    assert_eq!(scan_reads.len(), 6);
    assert_eq!(
        scan_reads.iter().map(|(_, bytes)| bytes).sum::<usize>(),
        384 * 64
    );
    assert!(
        scan_reads
            .iter()
            .all(|(at, bytes)| *at / 4096 == (*at + *bytes as u64 - 1) / 4096)
    );
    eprintln!(
        "memento point reads={memento_reads:?}; Aeris point reads={aeris_reads:?}; Breadcrumb scan reads={scan_reads:?}"
    );
}

#[test]
fn bulk_allocation_rejections_trap_before_any_payload_write() {
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut x = MementoFilter::new(&mut arena, memento()).unwrap();
        let mut fault = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: true,
            fail_write: None,
            writes: 0,
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| x.try_insert_many(
                &mut fault,
                &[16, 32],
                &mut w
            )))
            .is_err()
        );
        assert_eq!(fault.writes, 0);
    }
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut x = AerisFilter::new(&mut arena, aeris()).unwrap();
        let mut fault = FaultStorage {
            arena: &mut arena,
            fail_reads: false,
            fail_allocation: true,
            fail_write: None,
            writes: 0,
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| x.try_insert_many(
                &mut fault,
                &[16, 32],
                &mut w
            )))
            .is_err()
        );
        assert_eq!(fault.writes, 0);
    }
}

#[test]
fn bulk_insert_and_remove_late_write_faults_abort_all_four_entry_points() {
    let keys = [16, 32, 48];
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    for removing in [false, true] {
        {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut x = MementoFilter::new(&mut arena, memento()).unwrap();
            if removing {
                assert!(
                    x.try_insert_many(&mut arena, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|r| *r == MementoInsert::Inserted)
                );
            }
            let mut fault = FaultStorage {
                arena: &mut arena,
                fail_reads: false,
                fail_allocation: false,
                fail_write: Some(2),
                writes: 0,
            };
            let failure = catch_unwind(AssertUnwindSafe(|| {
                if removing {
                    x.remove_known_present_many(&mut fault, &keys, &mut w)
                        .map(|_| ())
                } else {
                    x.try_insert_many(&mut fault, &keys, &mut w).map(|_| ())
                }
            }));
            assert!(failure.is_err());
            assert_eq!(fault.writes, 2, "failure follows the first payload write");
        }
        {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut x = AerisFilter::new(&mut arena, aeris()).unwrap();
            if removing {
                assert!(
                    x.try_insert_many(&mut arena, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|r| *r == AerisInsert::Inserted)
                );
            }
            let mut fault = FaultStorage {
                arena: &mut arena,
                fail_reads: false,
                fail_allocation: false,
                fail_write: Some(2),
                writes: 0,
            };
            let failure = catch_unwind(AssertUnwindSafe(|| {
                if removing {
                    x.remove_known_present_many(&mut fault, &keys, &keys, &mut w)
                        .map(|_| ())
                } else {
                    x.try_insert_many(&mut fault, &keys, &mut w).map(|_| ())
                }
            }));
            assert!(failure.is_err());
            assert_eq!(fault.writes, 2, "failure follows the first payload write");
        }
    }
    // Every aborted native image is disposed. Catching a panic is not rollback.
}

#[test]
fn bulk_last_backing_key_mismatch_rejects_before_any_publication() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut x = AerisFilter::new(&mut arena, aeris()).unwrap();
    let keys = [16, 32, 48];
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert!(
        x.try_insert_many(&mut arena, &keys, &mut w)
            .unwrap()
            .iter()
            .all(|r| *r == AerisInsert::Inserted)
    );
    let before = image(&arena);
    let mut fault = FaultStorage {
        arena: &mut arena,
        fail_reads: false,
        fail_allocation: false,
        fail_write: None,
        writes: 0,
    };
    // Equal-length backing: only the last identity is wrong. Its memento 15
    // cannot match any admitted key's memento 0, even on a hash collision.
    assert!(
        x.remove_known_present_many(&mut fault, &[16, 32], &[16, 32, u64::MAX], &mut w)
            .is_err()
    );
    assert_eq!(fault.writes, 0);
    drop(fault);
    assert_eq!(x.len(), 3);
    assert_eq!(before, image(&arena));
}
