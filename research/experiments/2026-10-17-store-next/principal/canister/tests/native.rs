use cdk_rsx_principal_probe::root;
use cdk_rsx_store::codec::Principal;
use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory};

#[test]
fn ordinary_service_operations_cover_both_storage_tiers() -> Result<()> {
    for stable in [false, true] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let actor = root::create(&mut store, (stable,))?;
        actor.update(&mut store, |app| app.prepare(40))?;
        for index in 0..40 {
            assert_eq!(
                actor.read(&store, |app| app.read_case(3, index))?,
                index * 3
            );
            assert_eq!(
                actor.read(&store, |app| app.read_case(4, index))?,
                index * 3
            );
        }
        assert!(actor.read(&store, |app| app.authorized(Principal::anonymous()))?);
        assert!(!actor.read(&store, |app| app.authorized(Principal::from_slice(&[99])))?);
        actor.update(&mut store, |app| {
            app.write_case(0, 0, 7)?;
            app.write_case(1, 7, 100)?;
            app.write_case(2, 7, 100)?;
            app.write_case(3, 0, 8)
        })?;
        let state = actor.read(&store, |app| app.snapshot())?;
        assert_eq!(state.0, cdk_rsx_principal_probe::state::key(7));
        assert_eq!(state.1, [8, 40, 40, 2419, 2419, 4096, 123]);
    }
    Ok(())
}
