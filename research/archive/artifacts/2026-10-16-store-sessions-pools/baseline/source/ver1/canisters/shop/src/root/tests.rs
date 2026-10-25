//! Composition and lifecycle proofs; child internals are tested by the child.
use super::*;
use cdk_rsx_store::{HybridMemory, Store, VecMemory};
#[test]
fn fresh_v2_and_same_version_install_keep_current_root() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let app = create(
        &mut store,
        (crate::api::InitArgs {
            name: "New market".into(),
            banner: "Fresh V2".into(),
        },),
    )?;
    app.update(&mut store, |s| s.pricing().set_currency("GEM"))?;
    let before = store.stats()?.live_resources;
    __cdk_rsx_actor::upgrade(&mut store)?;
    let app = open(&store)?;
    assert_eq!(app.read(&store, |s| s.pricing().currency())?, "GEM");
    assert_eq!(app.read(&store, |s| s.settings().banner())?, "Fresh V2");
    assert_eq!(store.stats()?.live_resources, before);
    assert_eq!(store.stats()?.retired_resources, 0);
    Ok(())
}
