use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory};
use hash_bulk_ic_probe::root;

#[test]
fn typed_service_covers_every_hash_profile_batch_and_mutation() -> Result<()> {
    for stable in [false, true] {
        for kind in 0..6 {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let actor = root::create(&mut store, (stable, kind))?;
            let mut next = 0;
            for count in [1, 4, 16, 32, 64] {
                assert_eq!(
                    actor.update(&mut store, |app| app.seed(next, count))?,
                    u64::from(count)
                );
                next += u64::from(count);
            }
            assert_eq!(actor.read(&store, |app| app.verify(0, next))?, next);
            assert_eq!(actor.update(&mut store, |app| app.seed(0, 64))?, 0);
            assert_eq!(actor.read(&store, |app| app.info())?.len, next);
            assert_eq!(actor.read(&store, |app| app.scan(next as usize))?[0], next);
            actor.update(&mut store, |app| app.write(false, 1, 513))?;
            assert_eq!(actor.read(&store, |app| app.info())?.len, next + 1);
            actor.update(&mut store, |app| app.write(true, 1, 0))?;
            assert_eq!(actor.read(&store, |app| app.info())?.len, next);
            actor.update(&mut store, |app| app.write(true, 0, 0))?;
            assert_eq!(actor.read(&store, |app| app.info())?.len, next - 1);
        }
    }
    Ok(())
}
