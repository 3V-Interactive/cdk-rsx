use super::*;
use cdk_rsx_store::binding::Actor;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{ResourceId, Store, StoreRead, VecMemory};

fn populated() -> (
    Store<VecMemory>,
    Actor<crate::root::memory::current::Memory, World>,
    Rect,
    Vec<u8>,
) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let world = crate::root::create(&mut store, ()).unwrap();
    for id in 0..24 {
        world
            .update(&mut store, |app| {
                app.spawn(id, "Tree", Rect::point(id as i64, 0))
            })
            .unwrap();
    }
    let area = Rect::new(0, -1, 30, 1).unwrap();
    let bytes = world
        .read(&store, |app| app.query(area, 2, 2, None))
        .unwrap()
        .next
        .unwrap()
        .to_bytes()
        .unwrap();
    (store, world, area, bytes)
}

#[test]
fn public_continuation_roundtrips_and_rejects_changed_query_and_revision() {
    let (mut store, world, area, bytes) = populated();
    let cursor = QueryCursor::from_bytes(&bytes).unwrap();
    let page = world
        .read(&store, |app| app.query(area, 2, 2, Some(cursor)))
        .unwrap();
    assert!(!page.entities.is_empty());
    assert!(page.entities.len() <= 2);
    assert!(page.visited_index_nodes <= 2);

    let changed_area = Rect::point(0, 0);
    assert!(matches!(
        world.read(&store, |app| app.query(
            changed_area,
            2,
            2,
            Some(QueryCursor::from_bytes(&bytes).unwrap())
        )),
        Err(Error::InvalidInput("cursor query changed"))
    ));
    world
        .update(&mut store, |app| app.move_entity(0, Rect::point(100, 100)))
        .unwrap();
    assert!(matches!(
        world.read(&store, |app| app.query(
            area,
            2,
            2,
            Some(QueryCursor::from_bytes(&bytes).unwrap())
        )),
        Err(Error::StaleCursor)
    ));
}

#[test]
fn untrusted_continuation_cannot_select_another_index_or_allocation() {
    let (store, world, area, bytes) = populated();
    let module = Module::<crate::root::memory::current::Memory>::open(&store).unwrap();
    let memory = world.read(&store, |app| app.memory.get()).unwrap();
    let (other_resource, other_block) = store
        .read(module.owner(), |read| {
            let cell = memory.entities.get(read, &0)?.unwrap();
            Ok((cell.resource(), read.meta(cell.resource())?.root.unwrap()))
        })
        .unwrap();

    let mut wrong_index = bytes.clone();
    let mut encoded_resource = Vec::new();
    other_resource.encode(&mut encoded_resource).unwrap();
    wrong_index[..ResourceId::ENCODED_SIZE].copy_from_slice(&encoded_resource);
    assert!(matches!(
        world.read(&store, |app| app.query(
            area,
            2,
            2,
            Some(QueryCursor::from_bytes(&wrong_index).unwrap())
        )),
        Err(Error::StaleCursor)
    ));

    // Keep the correct tree/query/revision while redirecting the next frame to
    // an entity's allocation owned by the very same module. Block ownership,
    // not merely module ownership, must stop this before any node is decoded.
    let mut wrong_block = bytes;
    let last_frame = wrong_block.len() - 18;
    wrong_block[last_frame..last_frame + 8].copy_from_slice(&other_block.offset.to_le_bytes());
    wrong_block[last_frame + 8..last_frame + 16]
        .copy_from_slice(&other_block.incarnation.to_le_bytes());
    assert!(matches!(
        world.read(&store, |app| app.query(
            area,
            2,
            2,
            Some(QueryCursor::from_bytes(&wrong_block).unwrap())
        )),
        Err(Error::WrongOwner)
    ));
}

#[test]
fn untrusted_continuation_size_and_shape_are_bounded() {
    assert!(QueryCursor::from_bytes(&[0; 10]).is_err());
    assert!(QueryCursor::from_bytes(&vec![0; SearchCursor::MAX_SIZE + 1]).is_err());
    let (_, _, _, mut bytes) = populated();
    let last_frame = bytes.len() - 18;
    bytes[last_frame + 16] = 255;
    assert!(QueryCursor::from_bytes(&bytes).is_err());
}
