use crate::{root, scores::MAX_PLAYERS};
use cdk_rsx_store::{Error, Result, Store, VecMemory};
#[test]
fn scores_survive_reopening_the_backing_memory() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let app = root::create(&mut store, ())?;
    app.update(&mut store, |scores| scores.put(42, 100))?;
    let store = Store::open(store.into_memory())?;
    let app = root::open(&store)?;
    assert_eq!(app.read(&store, |scores| scores.get(42))?, Some(100));
    Ok(())
}
#[test]
fn full_map_allows_replacement_and_removal_but_rejects_new_keys() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let app = root::create(&mut store, ())?;
    app.update(&mut store, |scores| {
        for player in 0..MAX_PLAYERS {
            scores.put(player, 1)?;
        }
        Ok(())
    })?;
    assert_eq!(
        app.update(&mut store, |s| s.put(MAX_PLAYERS, 9)),
        Err(Error::Capacity)
    );
    app.update(&mut store, |s| s.put(42, 100))?;
    assert_eq!(app.read(&store, |s| s.get(42))?, Some(100));
    assert_eq!(app.read(&store, |s| s.count())?, MAX_PLAYERS);
    app.update(&mut store, |s| {
        s.remove(42)?;
        s.put(MAX_PLAYERS, 9)
    })?;
    Ok(())
}
