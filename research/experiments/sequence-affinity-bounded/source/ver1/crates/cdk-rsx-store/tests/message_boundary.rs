mod support;
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::{
    Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

#[test]
fn a_trap_restores_earlier_successful_scopes_and_both_backings() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let owner = OwnerId(3);
    let (hot, cold) = store.write(owner, |write| {
        Ok((
            Cell::new(write, 10u64)?,
            write.with_storage(Storage::Stable, |write| Cell::new(write, 20u64))?,
        ))
    })?;
    let retained = store.memory().retained().as_bytes().to_vec();
    let stable = store.memory().stable().as_bytes().to_vec();
    for mode in 0..3 {
        let mut reached_after_failure = false;
        let result = support::call(&mut store, |store| {
            store.write(owner, |write| hot.set(write, 100))?;
            store.write(owner, |write| cold.set(write, 200))?;
            let _ignored: Result<()> = store.write(owner, |write| {
                hot.set(write, 300)?;
                cold.set(write, 400)?;
                if mode == 2 {
                    return Err(Error::InvalidInput("scope failure"));
                }
                let resource = if mode == 0 {
                    hot.resource()
                } else {
                    cold.resource()
                };
                let block = write.meta(resource)?.root.unwrap();
                let end = write.block_len(resource, block)?;
                let _ignored = write.write_block(resource, block, end, &[1]);
                Ok(())
            });
            reached_after_failure = true;
            Ok(())
        });
        assert_eq!(
            result,
            Err(if mode == 2 {
                Error::InvalidInput("scope failure")
            } else {
                Error::Bounds
            })
        );
        assert!(!reached_after_failure);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
    }
    store.write(owner, |write| hot.set(write, 11))?;
    assert_eq!(store.read(owner, |read| hot.get(read))?, 11);
    Ok(())
}

#[test]
fn an_ordinary_error_reply_does_not_trigger_host_rollback() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let owner = OwnerId(4);
    let cell = store.write(owner, |write| Cell::new(write, 10u64))?;
    let result: Result<()> = support::call(&mut store, |store| {
        store.write(owner, |write| cell.set(write, 99))?;
        Err(Error::InvalidInput("application reply, not a trap"))
    });
    assert!(result.is_err());
    assert_eq!(store.read(owner, |read| cell.get(read))?, 99);
    Ok(())
}
