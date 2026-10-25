mod support;
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::collections::log::AppendLog;
use cdk_rsx_store::collections::sequence::{Deque, HistoryRing};
use cdk_rsx_store::{
    Codec, Error, FixedCodec, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};

const OWNER: OwnerId = OwnerId(713);
thread_local! {
    static VECTOR_ENCODINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DECODINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Fixed<const N: usize>([u8; N]);
impl<const N: usize> Codec for Fixed<N> {
    const SCHEMA: u64 = 0x343430000 + N as u64;
    const MAX_SIZE: usize = N;
    const FIXED_SIZE: Option<usize> = Some(N);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        VECTOR_ENCODINGS.with(|calls| calls.set(calls.get() + 1));
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != N {
            return Err(Error::Codec("fixed test length"));
        }
        out.copy_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        DECODINGS.with(|calls| calls.set(calls.get() + 1));
        Ok(Self(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("fixed test length"))?,
        ))
    }
}
impl<const N: usize> FixedCodec for Fixed<N> {
    const SIZE: usize = N;
}

fn check_encoding<const N: usize>(placement: Storage) -> Result<()> {
    VECTOR_ENCODINGS.with(|calls| calls.set(0));
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let (cell, queue, ring, log) = store.write(OWNER, |w| {
        w.with_storage(placement, |w| {
            let cell = Cell::new(w, Fixed([1; N]))?;
            cell.set(w, Fixed([2; N]))?;
            let queue = Deque::<Fixed<N>>::new(w)?;
            queue.push_back(w, Fixed([3; N]))?;
            queue.push_front(w, Fixed([4; N]))?;
            let ring = HistoryRing::<Fixed<N>>::new(w, 1)?;
            ring.push(w, Fixed([5; N]))?;
            ring.push(w, Fixed([6; N]))?;
            let log = AppendLog::<Fixed<N>>::new(w)?;
            log.append(w, Fixed([7; N]))?;
            Ok((cell, queue, ring, log))
        })
    })?;
    let vector_encodings = VECTOR_ENCODINGS.with(|calls| calls.get());
    if N <= 128 {
        assert_eq!(vector_encodings, 0);
    } else {
        assert!(vector_encodings > 0);
    }
    let mut store = Store::open(store.into_memory())?;
    store.write(OWNER, |w| {
        assert_eq!(cell.get(w)?, Fixed([2; N]));
        assert_eq!(queue.pop_front(w)?, Some(Fixed([4; N])));
        assert_eq!(queue.pop_back(w)?, Some(Fixed([3; N])));
        assert_eq!(ring.get(w, 1)?, Some(Fixed([6; N])));
        assert_eq!(log.get(w, 0)?, Some(Fixed([7; N])));
        assert!(log.prune_before(w, 1, 1)?.done);
        assert_eq!(log.append(w, Fixed([8; N]))?, 1);
        Ok(())
    })
}

#[test]
fn fixed_encoding_uses_stack_and_preserves_inline_external_boundaries() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        check_encoding::<0>(placement)?;
        check_encoding::<8>(placement)?;
        check_encoding::<64>(placement)?;
        check_encoding::<65>(placement)?;
        check_encoding::<128>(placement)?;
        check_encoding::<129>(placement)?;
    }
    Ok(())
}

#[test]
fn nonallocating_leaf_mutations_publish_one_revision_and_invalidate_cursors() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        store.write(OWNER, |w| {
            w.with_storage(placement, |w| {
                let cell = Cell::new(w, 1u64)?;
                let before = w.meta(cell.resource())?.revision;
                cell.set(w, 2)?;
                assert_eq!(w.meta(cell.resource())?.revision, before + 1);
                let queue = Deque::<u64>::new(w)?;
                queue.push_back(w, 1)?;
                let before = w.meta(queue.id())?.revision;
                let mut cursor = queue.cursor(w)?;
                queue.push_back(w, 2)?;
                assert_eq!(w.meta(queue.id())?.revision, before + 1);
                assert_eq!(cursor.next(w), Err(Error::StaleCursor));
                let ring = HistoryRing::<()>::new(w, 8)?;
                for _ in 0..8 {
                    ring.push(w, ())?;
                }
                let before = w.meta(ring.id())?.revision;
                let mut cursor = ring.cursor(w)?;
                ring.push(w, ())?;
                assert_eq!(w.meta(ring.id())?.revision, before + 1);
                assert_eq!(cursor.next(w), Err(Error::StaleCursor));
                let log = AppendLog::<u64>::new(w)?;
                for n in 0..8 {
                    log.append(w, n)?;
                }
                let before = w.meta(log.id())?.revision;
                assert_eq!(log.prune_before(w, 3, 3)?.removed, 3);
                assert_eq!(w.meta(log.id())?.revision, before + 1);
                assert_eq!(log.read_page(w, 3, 5)?.entries, vec![3, 4, 5, 6, 7]);
                Ok(())
            })
        })?;
    }
    Ok(())
}

#[test]
fn fused_ring_preserves_same_child_disposal_and_duplicate_pins() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (child, ring) = store.write(OWNER, |w| {
            w.with_storage(placement, |w| {
                let child = Cell::new(w, 42u64)?;
                let ring = HistoryRing::new(w, 1)?;
                ring.push(w, (Some(child), Some(child)))?;
                child.dispose(w)?;
                assert_eq!(w.inbound_refs(child.resource())?, 2);
                ring.push(w, (Some(child), Some(child)))?;
                assert_eq!(w.inbound_refs(child.resource())?, 2);
                Ok((child, ring))
            })
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |r| child.get(r))?, 42);
        store.write(OWNER, |w| {
            ring.push(w, (Some(child), None))?;
            assert_eq!(w.inbound_refs(child.resource())?, 1);
            Ok(())
        })?;
        assert_eq!(store.read(OWNER, |r| child.get(r))?, 42);
        store.write(OWNER, |w| {
            ring.push(w, (None, None))?;
            Ok(())
        })?;
        assert!(store.read(OWNER, |r| child.get(r)).is_err());
    }
    Ok(())
}

#[test]
fn ring_overflow_trap_restores_both_arenas_and_retained_values() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let ring = store.write(OWNER, |w| {
            w.with_storage(placement, |w| {
                let ring = HistoryRing::new(w, 1)?;
                ring.push(w, 17u64)?;
                let mut meta = w.meta(ring.id())?;
                meta.aux[1] = u64::MAX;
                w.set_meta(ring.id(), meta)?;
                Ok(ring)
            })
        })?;
        let before = store.stats()?;
        assert_eq!(
            support::write(&mut store, OWNER, |w| ring.push(w, 18)),
            Err(Error::Overflow)
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.read(OWNER, |r| ring.get(r, u64::MAX - 1))?, Some(17));
    }
    Ok(())
}

#[test]
fn discarding_leaf_entries_skips_decode_but_returned_values_decode() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        store.write(OWNER, |w| {
            w.with_storage(placement, |w| {
                let ring = HistoryRing::new(w, 8)?;
                let log = AppendLog::new(w)?;
                let queue = Deque::new(w)?;
                for n in 0..8 {
                    ring.push(w, Fixed([n; 8]))?;
                    log.append(w, Fixed([n; 8]))?;
                    queue.push_back(w, Fixed([n; 8]))?;
                }
                DECODINGS.with(|calls| calls.set(0));
                ring.push(w, Fixed([8; 8]))?;
                log.prune_before(w, 8, 8)?;
                assert_eq!(DECODINGS.with(|calls| calls.get()), 0);
                assert_eq!(queue.pop_front(w)?, Some(Fixed([0; 8])));
                assert_eq!(DECODINGS.with(|calls| calls.get()), 1);
                Ok(())
            })
        })?;
    }
    Ok(())
}

#[test]
fn narrow_header_publication_survives_both_endpoint_churn_and_reuse() -> Result<()> {
    use std::collections::VecDeque;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let queue = store.write(OWNER, |w| {
            w.with_storage(placement, |w| Deque::<u64>::new(w))
        })?;
        let empty_blocks = store.stats()?.allocated_blocks;
        let mut expected = VecDeque::new();
        for round in 0..3u64 {
            store.write(OWNER, |w| {
                for n in 0..1100u64 {
                    let value = round * 1100 + n;
                    if n % 2 == 0 {
                        queue.push_front(w, value)?;
                        expected.push_front(value);
                    } else {
                        queue.push_back(w, value)?;
                        expected.push_back(value);
                    }
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(
                    queue.cursor(r)?.read_page(r, 1100)?,
                    expected.iter().copied().collect::<Vec<_>>()
                );
                Ok(())
            })?;
            store.write(OWNER, |w| {
                for n in 0..1100 {
                    if n % 2 == 0 {
                        assert_eq!(queue.pop_front(w)?, expected.pop_front());
                    } else {
                        assert_eq!(queue.pop_back(w)?, expected.pop_back());
                    }
                }
                assert!(queue.is_empty(w)?);
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            // The shared chunk/index class retains one control and one empty slab.
            assert_eq!(store.stats()?.allocated_blocks, empty_blocks + 2);
        }
    }
    Ok(())
}
