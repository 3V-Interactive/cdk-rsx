use super::*;
use crate::VecMemory;

const OWNER: OwnerId = OwnerId(71);

#[test]
fn constructor_accepts_new_nested_graph_and_adopts_frozen_handles() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let adopted = store.write(OWNER, |tx| Object::new(tx, 10u64)).unwrap();
    let root = store
        .write(OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            let children = Object::new(&mut birth, (None::<Object<u64>>, None::<Object<u64>>))?;
            let child = Object::new(&mut birth, 20u64)?;
            children.set(&mut birth, (Some(adopted), None))?;
            children.set(&mut birth, (Some(adopted), Some(child)))?;
            let root = Object::new(&mut birth, children)?;
            birth.validate_result(&root)?;
            Ok(root)
        })
        .unwrap();
    store
        .read(OWNER, |read| {
            let (adopted, child) = root.get(read)?.get(read)?;
            assert_eq!(adopted.unwrap().get(read)?, 10);
            assert_eq!(child.unwrap().get(read)?, 20);
            assert_eq!(read.inbound_refs(adopted.unwrap().resource())?, 1);
            Ok(())
        })
        .unwrap();
}

#[test]
fn caught_source_write_rejects_the_command_and_rolls_back_births() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let source = store.write(OWNER, |tx| Object::new(tx, 10u64)).unwrap();
    let baseline = store.stats().unwrap().live_resources;
    let expected = Error::InvalidInput("upgrade constructor cannot mutate existing resources");
    assert_eq!(
        crate::test_host::write(&mut store, OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            let value = source.get(&birth)? + 1;
            let child = Object::new(&mut birth, value)?;
            assert_eq!(source.set(&mut birth, 99), Err(expected.clone()));
            let _ = birth.validate_result(&child);
            Ok(())
        }),
        Err(expected)
    );
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.read(OWNER, |read| source.get(read)).unwrap(), 10);
}

#[test]
fn discarded_new_resource_cannot_commit_even_if_error_is_caught() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let expected = Error::InvalidInput("upgrade constructor discarded a new resource");
    assert_eq!(
        crate::test_host::write(&mut store, OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            let _discarded = Object::new(&mut birth, 20u64)?;
            assert_eq!(birth.validate_result(&0u64), Err(expected.clone()));
            Ok(())
        }),
        Err(expected)
    );
    assert_eq!(store.stats().unwrap().live_resources, 0);
}

#[test]
fn constructor_reachability_tracks_duplicate_edges_and_explicit_retirement() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    store
        .write(OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            let child = Object::new(&mut birth, 20u64)?;
            let root = Object::new(&mut birth, (Some(child), Some(child)))?;
            root.set(&mut birth, (None, Some(child)))?;
            let temporary = Object::new(&mut birth, 30u64)?;
            birth.retire(temporary.resource())?;
            birth.validate_result(&root)
        })
        .unwrap();
}

#[test]
fn constructor_cannot_reclaim_or_recursively_dispose_adopted_source() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let source = store.write(OWNER, |tx| Object::new(tx, 10u64)).unwrap();
    assert_eq!(
        crate::test_host::write(&mut store, OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            let root = Object::new(&mut birth, source)?;
            birth.dispose(root.resource())
        }),
        Err(Error::InvalidInput(
            "upgrade constructor cannot dispose resources"
        ))
    );
    assert_eq!(
        crate::test_host::write(&mut store, OWNER, |tx| {
            let mut birth = BirthWrite::new(tx);
            birth.reclaim_step(1)
        }),
        Err(Error::InvalidInput(
            "upgrade constructor cannot reclaim resources"
        ))
    );
    assert_eq!(store.read(OWNER, |read| source.get(read)).unwrap(), 10);
}
