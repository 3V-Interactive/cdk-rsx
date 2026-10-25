//! Native application-composition fixture; deployed counterparts are in bench/.
#![cfg(feature = "derive")]
#[path = "new_collections_app/mod.rs"]
mod app;
use app::root;
use cdk_rsx_store::{HybridMemory, Result, Storage, Store, VecMemory};
#[test]
fn new_collections_move_opaque_child_and_release_last_attachment() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let actor = root::create(&mut store, storage)?;
        let note = actor.update(&mut store, |app| app.catalog().add(7, 10))?;
        actor.update(&mut store, |app| app.catalog().set(7, 20))?;
        actor.read(&store, |app| {
            assert_eq!(app.catalog().value(7)?, Some(20));
            assert_eq!(app.catalog().path_value("notes/seven")?, None);
            assert!(app.catalog().is_pinned(7)?);
            assert_eq!(app.catalog().value(999)?, None);
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            app.catalog().move_to_path(7, "notes/seven")
        })?;
        store = Store::open(store.into_memory())?;
        let actor = root::open(&store)?;
        actor.read(&store, |app| {
            assert_eq!(app.catalog().value(7)?, None);
            assert_eq!(app.catalog().path_value("notes/seven")?, Some(21));
            assert_eq!(app.catalog().read_note(note)?, 21);
            assert!(!app.catalog().is_pinned(7)?);
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            assert!(app.catalog().unlink_path("notes/seven")?);
            Ok(())
        })?;
        for _ in 0..32 {
            actor.update(&mut store, |app| app.catalog().reclaim())?;
            if store.stats()?.retired_resources == 0 {
                break;
            }
        }
        assert!(
            actor
                .read(&store, |app| app.catalog().read_note(note))
                .is_err()
        );
    }
    Ok(())
}
