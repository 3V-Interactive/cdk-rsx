use cdk_rsx_collections::{Cell, NodeStore};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(195);

#[test]
fn cursor_streams_sorted_nodes_and_resumes_after_a_removed_id() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (nodes, ids) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let nodes = NodeStore::<u64>::new(tx)?;
                let mut ids = Vec::new();
                for value in 0..500 {
                    ids.push(nodes.insert(tx, value)?);
                }
                assert!(nodes.remove(tx, ids[155])?);
                Ok((nodes, ids))
            })
        })?;
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            let mut cursor = nodes.cursor(read)?;
            for value in 0..500 {
                if value != 155 {
                    assert_eq!(cursor.next(read)?, Some((ids[value], value as u64)));
                }
            }
            assert_eq!(cursor.next(read)?, None);
            assert_eq!(cursor.next(read)?, None);
            let mut resumed = nodes.cursor_from(read, Some(ids[155]))?;
            assert_eq!(resumed.next(read)?, Some((ids[156], 156)));
            let mut end = nodes.cursor_from(read, Some(ids[499]))?;
            assert_eq!(end.next(read)?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn cursor_checks_namespace_revision_and_owner() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (nodes, other, id, other_id) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let nodes = NodeStore::<u64>::new(tx)?;
                let other = NodeStore::<u64>::new(tx)?;
                let id = nodes.insert(tx, 1)?;
                let other_id = other.insert(tx, 2)?;
                Ok((nodes, other, id, other_id))
            })
        })?;
        assert!(matches!(
            store.read(OWNER, |read| nodes.cursor_from(read, Some(other_id))),
            Err(Error::InvalidInput("node ID belongs to another store"))
        ));
        assert!(matches!(
            store.read(OwnerId(196), |read| nodes.cursor(read)),
            Err(Error::WrongOwner)
        ));
        let mut cursor = store.read(OWNER, |read| nodes.cursor(read))?;
        store.write(OWNER, |tx| other.insert(tx, 3))?;
        assert_eq!(store.read(OWNER, |read| cursor.next(read))?, Some((id, 1)));
        let mut cursor = store.read(OWNER, |read| nodes.cursor(read))?;
        store.write(OWNER, |tx| {
            nodes.edit(tx, id, |value| {
                *value = 4;
                Ok(())
            })
        })?;
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |read| cursor.next_id(read)),
            Err(Error::StaleCursor)
        );
    }
    Ok(())
}

/// Node-ID traversal must never attempt value decoding.
struct DecodeBomb(u64);
impl Codec for DecodeBomb {
    const SCHEMA: u64 = 0x1950_0001;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("value decoder must not run"))
    }
}

#[test]
fn id_only_cursor_never_decodes_values() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (nodes, ids) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let nodes = NodeStore::new(tx)?;
                let ids = (0..100)
                    .map(|value| nodes.insert(tx, DecodeBomb(value)))
                    .collect::<Result<Vec<_>>>()?;
                Ok((nodes, ids))
            })
        })?;
        store.read(OWNER, |read| {
            let mut cursor = nodes.cursor(read)?;
            for id in &ids {
                assert_eq!(cursor.next_id(read)?, Some(*id));
            }
            assert_eq!(cursor.next_id(read)?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn cursor_snapshots_do_not_add_reference_pins() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (nodes, child) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let nodes = NodeStore::new(tx)?;
                let child = Cell::new(tx, 7_u64)?;
                nodes.insert(tx, child)?;
                nodes.insert(tx, child)?;
                Ok((nodes, child))
            })
        })?;
        store.read(OWNER, |read| {
            let before = read.inbound_refs(child.resource())?;
            assert_eq!(before, 2);
            let mut cursor = nodes.cursor(read)?;
            assert_eq!(cursor.next(read)?.unwrap().1, child);
            assert_eq!(cursor.next(read)?.unwrap().1, child);
            assert_eq!(read.inbound_refs(child.resource())?, before);
            Ok(())
        })?;
    }
    Ok(())
}
