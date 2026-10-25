use cdk_rsx_principal_sequence_probe::root;
use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory};

#[test]
fn ordinary_sequence_operations_match_on_both_storage_tiers() -> Result<()> {
    for stable in [false, true] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let actor = root::create(&mut store, (stable, 100))?;
        actor.update(&mut store, |app| app.prepare(0, 100))?;
        for kind in [0, 1, 2, 6, 7, 8] {
            assert_eq!(actor.read(&store, |app| app.read_case(kind, 50, 32))?, 1600);
        }
        for kind in [3, 4, 5, 9, 10, 11] {
            assert_eq!(actor.read(&store, |app| app.read_case(kind, 0, 100))?, 4950);
        }
        actor.update(&mut store, |app| {
            for kind in 0..12 {
                assert_eq!(app.write_case(kind, 100, 1)?, 100);
            }
            Ok(())
        })?;
        assert_eq!(
            actor.read(&store, |app| app.snapshot())?,
            vec![100, 100, 1, 101, 101, 101, 100, 100, 1, 101, 101, 101]
        );
    }
    Ok(())
}
