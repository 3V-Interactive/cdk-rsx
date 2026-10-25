use cdk_rsx_collections::hylix::{Blob, SharedCell, retire};
use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, Error, HylixValue, Result, Storage, decode, encode, using, using_read,
    with_storage,
};
use cdk_rsx_platform::memory::VecMemory;
use std::{cell::RefCell, collections::HashSet, rc::Rc};

const CONTRACT: [u8; 32] = [0x5c; 32];
fn fresh() -> Arena<VecMemory> {
    Arena::format(VecMemory::new(), CONTRACT).unwrap()
}

#[derive(Default)]
struct Counts {
    live: HashSet<Block>,
    allocations: usize,
    frees: usize,
    reads: std::vec::Vec<(Block, u64, usize)>,
}
struct Observed {
    arena: Arena<VecMemory>,
    counts: Rc<RefCell<Counts>>,
}
impl Storage for Observed {
    fn frame_begin(&self, write: bool) -> Result<()> {
        self.arena.frame_begin(write)
    }
    fn frame_finish(&mut self) -> Result<()> {
        self.arena.frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.frame_discard();
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        let block = self.arena.allocate(len)?;
        let mut counts = self.counts.borrow_mut();
        counts.allocations += 1;
        assert!(counts.live.insert(block));
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        self.arena.deallocate(block)?;
        let mut counts = self.counts.borrow_mut();
        counts.frees += 1;
        assert!(counts.live.remove(&block));
        Ok(())
    }
    fn resize(&mut self, _: Block, _: u64) -> Result<Block> {
        unreachable!()
    }
    fn len(&self, block: Block) -> Result<u64> {
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.counts.borrow_mut().reads.push((block, at, out.len()));
        self.arena.read(block, at, out)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.counts.borrow_mut().reads.push((block, at, len));
        self.arena.read_with(block, at, len, visit)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.arena.write(block, at, bytes)
    }
}
fn observed() -> (Observed, Rc<RefCell<Counts>>) {
    let counts = Rc::new(RefCell::new(Counts::default()));
    (
        Observed {
            arena: fresh(),
            counts: counts.clone(),
        },
        counts,
    )
}
fn block<T: HylixValue>(cell: &SharedCell<T>) -> Block {
    decode(&encode(cell)).unwrap()
}

#[test]
fn one_allocation_one_payload_read_and_exact_positional_recipe() {
    let (mut storage, counts) = observed();
    using(&mut storage, || {
        let cell = SharedCell::new(19u64);
        assert_eq!(counts.borrow().allocations, 1);
        assert_eq!(SharedCell::<u64>::SIZE, Block::SIZE);
        let block = block(&cell);
        with_storage(|storage| {
            assert_eq!(storage.len(block)?, 16);
            let mut bytes = [0; 16];
            storage.read(block, 0, &mut bytes)?;
            assert_eq!(&bytes[..8], &1u64.to_le_bytes());
            assert_eq!(&bytes[8..], &19u64.to_le_bytes());
            Ok(())
        })?;
        counts.borrow_mut().reads.clear();
        assert_eq!(*cell.read(), 19);
        assert_eq!(counts.borrow().reads, [(block, 8, 8)]);
        *cell.edit() += 4;
        assert_eq!(*cell.read(), 23);
        retire(cell);
        assert_eq!(counts.borrow().allocations, counts.borrow().frees);
        assert!(counts.borrow().live.is_empty());
        Ok(())
    })
    .unwrap();
}

thread_local! {
    static CONSTRUCTOR_DROPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[derive(Codec)]
struct ConstructorDropProbe {
    probe: bool,
}
impl Drop for ConstructorDropProbe {
    fn drop(&mut self) {
        if self.probe {
            cdk_rsx_engine_hylix::with_storage_read(|_| Ok(()))
                .expect("constructor released provider loan before T::Drop");
            CONSTRUCTOR_DROPS.set(CONSTRUCTOR_DROPS.get() + 1);
        }
    }
}
// SAFETY: owns no persistent children. The transient observer is disabled on
// explicit retirement, whose callback already receives its provider access.
unsafe impl HylixValue for ConstructorDropProbe {
    fn retire(mut self, _: &mut dyn Storage) -> Result<()> {
        self.probe = false;
        Ok(())
    }
}
#[test]
fn constructor_drops_its_input_after_the_exclusive_provider_loan() {
    let mut storage = fresh();
    using(&mut storage, || {
        let before = CONSTRUCTOR_DROPS.get();
        let cell = SharedCell::new(ConstructorDropProbe { probe: true });
        assert_eq!(CONSTRUCTOR_DROPS.get(), before + 1);
        retire(cell);
        Ok(())
    })
    .unwrap();
}

#[test]
fn snapshots_do_not_retain_and_shared_owners_reopen_from_stable_bytes() {
    let mut storage = fresh();
    let (first, second) = using(&mut storage, || {
        let first = SharedCell::new(41u64);
        let snapshot = first.snapshot().clone();
        assert_eq!(snapshot.strong_count(), 1);
        let second = snapshot.share();
        assert_eq!(first.strong_count(), 2);
        assert!(SharedCell::ptr_eq(&first, &second));
        assert_eq!(first.identity(), second.identity());
        let other = SharedCell::new(41u64);
        assert_ne!(first.identity(), other.identity());
        retire(other);
        Ok((encode(&first), encode(&second)))
    })
    .unwrap();
    let mut storage = Arena::open(storage.into_memory(), CONTRACT).unwrap();
    let first: SharedCell<u64> = decode(&first).unwrap();
    let second: SharedCell<u64> = decode(&second).unwrap();
    using_read(&storage, || {
        assert_eq!(*first.snapshot().read(), 41);
        assert_eq!(first.strong_count(), 2);
        assert!(second.try_edit().is_err());
        assert!(with_storage(|storage| second.retain(storage)).is_err());
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        *second.edit() = 42;
        assert_eq!(*first.read(), 42);
        retire(first);
        assert_eq!(second.strong_count(), 1);
        retire(second);
        Ok(())
    })
    .unwrap();
}

#[test]
fn nonfinal_edges_share_and_retire_while_payload_readers_or_writer_are_live() {
    let (mut storage, counts) = observed();
    using(&mut storage, || {
        let first = SharedCell::new(1u64);
        let second = first.share();
        let read = first.read();
        let another_read = second.read();
        assert!(first.try_edit().is_err());
        let third = second.share();
        retire(third);
        assert_eq!(second.strong_count(), 2);
        drop(another_read);
        retire(second);
        assert_eq!(*read, 1);
        assert_eq!(first.strong_count(), 1);
        drop(read);
        let mut write = first.edit();
        assert!(first.try_read().is_err());
        assert!(first.try_edit().is_err());
        let second = first.share();
        retire(second);
        *write = 2;
        drop(write);
        assert_eq!(*first.read(), 2);
        retire(first);
        assert!(counts.borrow().live.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn final_retirement_rejects_before_changing_count_or_nested_owners() {
    let (mut storage, counts) = observed();
    using(&mut storage, || {
        let cell = SharedCell::new(Blob::from_slice(b"still owned"));
        let carrier = encode(&cell);
        for write in [false, true] {
            // This trusted fixture retains the original edge descriptor across
            // a rejected retirement. No second edge is retired on success.
            let attempt: SharedCell<Blob> = decode(&carrier)?;
            let before = counts.borrow().frees;
            if write {
                let held = cell.edit();
                assert!(matches!(
                    with_storage(|storage| attempt.retire(storage)),
                    Err(Error::InvalidInput("stable cell already borrowed"))
                ));
                assert_eq!(held.to_transient(), b"still owned");
            } else {
                let held = cell.read();
                assert!(matches!(
                    with_storage(|storage| attempt.retire(storage)),
                    Err(Error::InvalidInput("stable cell already borrowed"))
                ));
                assert_eq!(held.to_transient(), b"still owned");
            }
            assert_eq!(cell.strong_count(), 1);
            assert_eq!(counts.borrow().frees, before);
        }
        retire(cell);
        assert_eq!(counts.borrow().allocations, 2);
        assert_eq!(counts.borrow().frees, 2);
        Ok(())
    })
    .unwrap();
}

#[test]
fn overflow_and_invalid_zero_counts_never_change_the_saved_count() {
    let mut storage = fresh();
    using(&mut storage, || {
        let cell = SharedCell::new(7u64);
        let block = block(&cell);
        with_storage(|storage| {
            storage.write(block, 0, &u64::MAX.to_le_bytes())?;
            assert!(matches!(cell.retain(storage), Err(Error::Overflow)));
            assert_eq!(
                cdk_rsx_engine_hylix::read_value::<u64>(storage, block, 0)?,
                u64::MAX
            );
            storage.write(block, 0, &0u64.to_le_bytes())?;
            assert!(matches!(
                cell.retain(storage),
                Err(Error::Corrupt("stable shared cell count"))
            ));
            let attempt: SharedCell<u64> = decode(&encode(&cell))?;
            assert!(matches!(
                attempt.retire(storage),
                Err(Error::Corrupt("stable shared cell count"))
            ));
            assert_eq!(
                cdk_rsx_engine_hylix::read_value::<u64>(storage, block, 0)?,
                0
            );
            storage.write(block, 0, &1u64.to_le_bytes())
        })?;
        retire(cell);
        assert!(decode::<SharedCell<u64>>(&encode(&Block::NULL)).is_err());
        Ok(())
    })
    .unwrap();
}

#[test]
fn reuse_changes_identity_and_stale_handles_reject_even_zero_sized_payloads() {
    let mut storage = fresh();
    using(&mut storage, || {
        let cell = SharedCell::new(());
        let before = block(&cell);
        let stale: SharedCell<()> = decode(&encode(&cell))?;
        assert_eq!(*cell.read(), ());
        retire(cell);
        let next = SharedCell::new(());
        let after = block(&next);
        assert_eq!(before.offset(), after.offset());
        assert_ne!(before.generation(), after.generation());
        assert_ne!(stale.identity(), next.identity());
        assert!(stale.try_read().is_err());
        assert!(stale.try_edit().is_err());
        assert!(with_storage(|storage| stale.retain(storage)).is_err());
        assert!(with_storage(|storage| stale.retire(storage)).is_err());
        retire(next);
        Ok(())
    })
    .unwrap();
}

#[derive(Codec)]
struct Nested(Blob);
// SAFETY: delegates its one actual nested edge, after the decode slice ended.
unsafe impl HylixValue for Nested {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        // Recursive allocation uses mutable provider access. A read_with slice
        // pin retained through this callback would reject the write.
        let temporary = storage.allocate(1)?;
        storage.write(temporary, 0, &[9])?;
        storage.deallocate(temporary)?;
        self.0.retire(storage)
    }
}
#[test]
fn nested_retirement_runs_after_provider_read_pin_ends() {
    let (mut storage, counts) = observed();
    using(&mut storage, || {
        retire(SharedCell::new(Nested(Blob::from_slice(b"child"))));
        assert!(counts.borrow().live.is_empty());
        assert_eq!(counts.borrow().allocations, counts.borrow().frees);
        Ok(())
    })
    .unwrap();
}

#[test]
fn escaped_writer_cannot_publish_after_complete_host_rollback() {
    let mut first = fresh();
    let mut second = fresh();
    let left = using(&mut first, || Ok(SharedCell::new(11u64))).unwrap();
    let right = using(&mut second, || Ok(SharedCell::new(22u64))).unwrap();
    assert_eq!(encode(&left), encode(&right));
    let image = first.into_memory();
    let mut first = Arena::open(image.clone(), CONTRACT).unwrap();
    let mut escaped = None;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut first, || {
                let mut edit = left.edit();
                *edit = 999;
                escaped = Some(edit);
                Ok(())
            })
        }))
        .is_err()
    );
    assert!(using(&mut second, || Ok(())).is_err());
    first = Arena::open(image, CONTRACT).unwrap();
    // SAFETY: restored the complete failed provider image above. The other
    // provider and its native descriptors were unchanged by the failed frame.
    unsafe {
        cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap();
    }
    using(&mut second, || {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(escaped.take())))
                .is_err()
        );
        assert_eq!(*right.read(), 22);
        retire(right);
        Ok(())
    })
    .unwrap();
    drop(escaped);
    using(&mut first, || {
        assert_eq!(*left.read(), 11);
        retire(left);
        Ok(())
    })
    .unwrap();
}
