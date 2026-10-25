//! Decoded traversal frames carry identities, never authority to read a node.
use cdk_rsx_collections::spatial::{RTree, Rect, SearchCursor};
use cdk_rsx_store::codec::to_bytes;
use cdk_rsx_store::{
    BlockId, Codec, Error, HybridMemory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(748);
// SearchCursor::encode: tree identity, revision, query, frame count; each frame
// then stores offset, incarnation, next entry, and depth (8 + 8 + 1 + 1).
const CURSOR_HEADER: usize = ResourceId::ENCODED_SIZE + 8 + 32 + 1;
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}
fn all() -> Rect {
    Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX).unwrap()
}
fn saved_cursor(store: &Store<Backing>, tree: RTree) -> Result<Vec<u8>> {
    let page = store.read(OWNER, |read| tree.search_page(read, all(), 1, 64, None))?;
    to_bytes(&page.next.expect("fixture must leave a continuation"))
}
fn frames(template: &[u8], nodes: &[BlockId]) -> Result<SearchCursor> {
    let mut bytes = template[..CURSOR_HEADER].to_vec();
    bytes[CURSOR_HEADER - 1] = nodes.len() as u8;
    for node in nodes {
        bytes.extend_from_slice(&node.offset.to_le_bytes());
        bytes.extend_from_slice(&node.incarnation.to_le_bytes());
        bytes.extend_from_slice(&[0, 0]);
    }
    SearchCursor::decode(&bytes)
}

#[test]
fn decoded_frames_check_resource_ownership_and_complete_node_extent() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let (tree, foreign, short) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let tree = RTree::create(write)?;
                tree.insert(write, Rect::point(1, 0), 1)?;
                tree.insert(write, Rect::point(2, 0), 2)?;
                let foreign = RTree::create(write)?;
                foreign.insert(write, Rect::point(99, 0), 99)?;
                // Same resource, live identity, valid one-entry node prefix,
                // but insufficient allocation for the required 400-byte node.
                let short = write.alloc(tree.id(), 64)?;
                let mut bytes = [0; 64];
                bytes[..4].copy_from_slice(b"RTN1");
                bytes[4] = 1;
                bytes[5] = 1;
                bytes[48..56].copy_from_slice(&777u64.to_le_bytes());
                write.write_block(tree.id(), short, 0, &bytes)?;
                Ok((tree, foreign, short))
            })
        })?;
        let template = saved_cursor(&store, tree)?;
        let (own_root, foreign_root) = store.read(OWNER, |read| {
            assert!(read.block_len(tree.id(), short)? < 400);
            let page = foreign.search_page(read, all(), 8, 1, None)?;
            assert_eq!(page.entries[0].value, 99);
            Ok((
                read.meta(tree.id())?.root.unwrap(),
                read.meta(foreign.id())?.root.unwrap(),
            ))
        })?;
        let forged = frames(&template, &[foreign_root])?;
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    8,
                    1,
                    Some(forged)
                ))
                .unwrap_err(),
            Error::WrongOwner
        );
        let short_cursor = frames(&template, &[short])?;
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    8,
                    1,
                    Some(short_cursor)
                ))
                .unwrap_err(),
            Error::Corrupt("block allocation length")
        );

        // Validating the top frame must not authorize a pending decoded frame.
        let pending = frames(&template, &[foreign_root, own_root])?;
        let page = store.read(OWNER, |read| {
            tree.search_page(read, all(), 8, 1, Some(pending))
        })?;
        assert_eq!(
            page.entries
                .iter()
                .map(|entry| entry.value)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        let pending = page.next.expect("foreign frame must still be pending");
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    8,
                    1,
                    Some(pending)
                ))
                .unwrap_err(),
            Error::WrongOwner
        );
    }
    Ok(())
}

#[test]
fn decoded_frames_reject_reused_incarnations_and_retired_trees() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let tree = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let tree = RTree::create(write)?;
                for value in 0..2 {
                    tree.insert(write, Rect::point(value as i64, 0), value)?;
                }
                Ok(tree)
            })
        })?;
        let original = store
            .read(OWNER, |read| tree.search_page(read, all(), 1, 1, None))?
            .next
            .unwrap();
        let stale = to_bytes(&original)?;
        let old_root = store.read(OWNER, |read| Ok(read.meta(tree.id())?.root.unwrap()))?;
        store.write(OWNER, |write| {
            for value in 0..2 {
                assert!(tree.remove(write, Rect::point(value as i64, 0), value)?);
            }
            for value in 10..12 {
                tree.insert(write, Rect::point(value as i64, 0), value)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        let new_root = store.read(OWNER, |read| Ok(read.meta(tree.id())?.root.unwrap()))?;
        assert_eq!(
            new_root.offset, old_root.offset,
            "fixture must reuse the allocation"
        );
        assert_ne!(new_root.incarnation, old_root.incarnation);
        let stale = SearchCursor::decode(&stale)?;
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(stale)
                ))
                .unwrap_err(),
            Error::StaleCursor
        );
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(original)
                ))
                .unwrap_err(),
            Error::StaleCursor
        );
        let current = saved_cursor(&store, tree)?;
        // Match the current tree revision, retaining only the old block identity.
        let reused = frames(&current, &[old_root])?;
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(reused)
                ))
                .unwrap_err(),
            Error::StaleHandle
        );
        store.write(OWNER, |write| tree.retire(write))?;
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(SearchCursor::decode(&current)?)
                ))
                .unwrap_err(),
            Error::Retired
        );
        while store.stats()?.retired_resources != 0 {
            store.write(OWNER, |write| write.reclaim_step(16))?;
        }
        assert_eq!(
            store
                .read(OWNER, |read| tree.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(SearchCursor::decode(&current)?)
                ))
                .unwrap_err(),
            Error::StaleHandle
        );
    }
    Ok(())
}

#[test]
fn every_tiny_page_can_roundtrip_its_cursor_and_reopen() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let tree = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let tree = RTree::create(write)?;
                for value in 0..193 {
                    tree.insert(
                        write,
                        Rect::point(value as i64 % 17, value as i64 / 17),
                        value,
                    )?;
                }
                Ok(tree)
            })
        })?;
        let mut cursor = None;
        let mut values = Vec::new();
        let mut multiple_frames = false;
        for page_number in 0..5_000 {
            store = Store::open(store.into_memory())?;
            let page = store.read(OWNER, |read| {
                tree.search_page(read, all(), 2, 1, cursor.take())
            })?;
            assert!(page.entries.len() <= 2 && page.visited_nodes <= 1);
            values.extend(page.entries.into_iter().map(|entry| entry.value));
            let Some(next) = page.next else { break };
            let bytes = to_bytes(&next)?;
            multiple_frames |= bytes[CURSOR_HEADER - 1] > 1;
            cursor = Some(SearchCursor::decode(&bytes)?);
            assert!(page_number < 4_999, "query must finish under tiny budgets");
        }
        assert!(multiple_frames);
        values.sort_unstable();
        assert_eq!(values, (0..193).collect::<Vec<_>>());
    }
    Ok(())
}

#[test]
fn in_memory_cursor_authority_cannot_cross_store_identity() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let populated = || -> Result<_> {
            let mut store = store();
            let tree = store.write(OWNER, |write| {
                write.with_storage(placement, |write| {
                    let tree = RTree::create(write)?;
                    tree.insert(write, Rect::point(1, 0), 1)?;
                    tree.insert(write, Rect::point(2, 0), 2)?;
                    Ok(tree)
                })
            })?;
            Ok((store, tree))
        };
        let (left, first) = populated()?;
        let (right, second) = populated()?;
        assert_eq!(first.id().slot(), second.id().slot());
        assert_eq!(first.id().serial(), second.id().serial());
        let cursor = left
            .read(OWNER, |read| first.search_page(read, all(), 1, 1, None))?
            .next
            .unwrap();
        // No serialization: the continuation retains its admitted-frame state.
        assert_eq!(
            right
                .read(OWNER, |read| second.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(cursor.clone())
                ))
                .unwrap_err(),
            Error::StaleCursor
        );
        assert_eq!(
            right
                .read(OWNER, |read| first.search_page(
                    read,
                    all(),
                    1,
                    1,
                    Some(cursor)
                ))
                .unwrap_err(),
            Error::WrongStore
        );
    }
    Ok(())
}
