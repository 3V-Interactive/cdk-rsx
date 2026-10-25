//! Fixed-width separator movement preserves ordering and leaf-owned references.
use cdk_rsx_collections::{Cell, Map};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use core::{cmp::Ordering, ops::Bound::Unbounded};

const OWNER: OwnerId = OwnerId(749);
const COUNT: u64 = 4_096;

// Deliberately neither Clone nor Copy. Equal keys may carry different handles,
// and the ordering is the reverse of its integer's ordinary order.
#[derive(Debug)]
struct Key {
    rank: u64,
    child: Cell<u64>,
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        other.rank.cmp(&self.rank)
    }
}
impl Codec for Key {
    const SCHEMA: u64 = 0x5041_434b_5245_464b;
    const MAX_SIZE: usize = <(u64, Cell<u64>)>::MAX_SIZE;
    // Both tuple fields are fixed; its length prefixes are fixed too.
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = <Cell<u64> as Codec>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        (self.rank, self.child).encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let (rank, child) = <(u64, Cell<u64>)>::decode(bytes)?;
        Ok(Self { rank, child })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.child.visit_references(visitor);
    }
    // Use Codec's default compare_encoded, which decodes and calls our Ord.
}
const _: () = assert!(Key::FIXED_SIZE.is_some());

#[test]
fn fixed_reference_keys_survive_splits_merges_reopen_and_root_collapse() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let a = Cell::new(tx, 11u64)?;
                let b = Cell::new(tx, 22u64)?;
                let map = Map::<Key, u64>::new(tx)?;
                for rank in 0..COUNT {
                    assert!(map.insert(tx, Key { rank, child: a }, rank)?);
                }
                assert_eq!(tx.inbound_refs(a.resource())?, COUNT);
                let mut stale = map.reverse_cursor(tx, Unbounded)?;
                assert!(!map.insert(
                    tx,
                    Key {
                        rank: COUNT / 2,
                        child: b
                    },
                    99
                )?);
                assert!(matches!(stale.next(tx), Err(Error::StaleCursor)));
                assert_eq!(tx.inbound_refs(a.resource())?, COUNT - 1);
                assert_eq!(tx.inbound_refs(b.resource())?, 1);
                Ok((map, a, b))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            let mut forward = map.cursor(read, Unbounded)?;
            let mut reverse = map.reverse_cursor(read, Unbounded)?;
            for ordinal in 0..COUNT {
                assert_eq!(forward.next_key(read)?.unwrap().rank, COUNT - 1 - ordinal);
                assert_eq!(reverse.next_key(read)?.unwrap().rank, ordinal);
            }
            let (stored, value) = map
                .get_key_value(
                    read,
                    &Key {
                        rank: COUNT / 2,
                        child: a,
                    },
                )?
                .unwrap();
            assert_eq!(stored.child.resource(), b.resource());
            assert_eq!(value, 99);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            for rank in 0..COUNT {
                if rank % 64 != 0 {
                    assert!(map.remove(tx, &Key { rank, child: a })?);
                }
            }
            assert_eq!(map.len(tx)?, COUNT / 64);
            assert_eq!(tx.inbound_refs(a.resource())?, COUNT / 64 - 1);
            assert_eq!(tx.inbound_refs(b.resource())?, 1);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.write(OWNER, |tx| {
            for ordinal in (0..COUNT / 64).rev() {
                let rank = ordinal * 64;
                let (key, _) = map.pop_first(tx)?.unwrap();
                assert_eq!(key.rank, rank);
            }
            assert!(map.is_empty(tx)?);
            assert_eq!(map.pop_last(tx)?, None);
            assert_eq!(tx.inbound_refs(a.resource())?, 0);
            assert_eq!(tx.inbound_refs(b.resource())?, 0);
            Ok(())
        })?;
    }
    Ok(())
}
