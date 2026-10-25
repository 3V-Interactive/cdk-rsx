use cdk_rsx_store::collections::spatial::Rect;
use cdk_rsx_store::{Error, Store, VecMemory};

#[test]
fn spatial_index_and_entity_records_reopen_consistently() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let world = world_canister::root::create(&mut store, ()).unwrap();
    for id in 0..24 {
        world
            .update(&mut store, |app| {
                app.spawn(id, &format!("Tree {id}"), Rect::point(id as i64, 0))
            })
            .unwrap();
    }
    let region = Rect::new(0, -1, 15, 1).unwrap();
    let stale = world
        .read(&store, |app| app.query(region, 2, 1, None))
        .unwrap()
        .next
        .unwrap();
    world
        .update(&mut store, |app| app.move_entity(2, Rect::point(100, 100)))
        .unwrap();
    assert!(matches!(
        world.read(&store, |app| app.query(region, 2, 1, Some(stale))),
        Err(Error::StaleCursor)
    ));
    assert!(world.update(&mut store, |app| app.remove(3)).unwrap());
    for _ in 0..128 {
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
        world.update(&mut store, |app| app.reclaim(8)).unwrap();
    }
    assert_eq!(store.stats().unwrap().retired_resources, 0);

    let store = Store::open(VecMemory::from_bytes(store.into_memory().into_bytes())).unwrap();
    let world = world_canister::root::open(&store).unwrap();
    let mut cursor = None;
    let mut ids = Vec::new();
    let mut pages = 0;
    loop {
        let page = world
            .read(&store, |app| app.query(region, 3, 2, cursor))
            .unwrap();
        pages += 1;
        ids.extend(page.entities.into_iter().map(|entity| entity.id));
        cursor = page.next;
        if cursor.is_none() {
            break;
        }
        assert!(pages < 100, "bounded world traversal must terminate");
    }
    ids.sort_unstable();
    let expected: Vec<u64> = (0..=15).filter(|id| *id != 2 && *id != 3).collect();
    assert_eq!(ids, expected);
    assert_eq!(ids.len(), 14);
    assert!(pages > 1);
}
