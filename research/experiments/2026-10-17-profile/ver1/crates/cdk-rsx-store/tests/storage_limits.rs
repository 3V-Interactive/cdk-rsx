mod support;
use cdk_rsx_store::{Error, OwnerId, Store, StoreRead, StoreWrite, VecMemory};

#[test]
fn rollback_after_first_descriptor_page_does_not_leave_derived_directory_authority() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner = OwnerId(8);
    let mut escaped = None;
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, owner, |tx| {
        escaped = Some(tx.create(9, 1)?);
        Err(Error::InvalidInput("rollback new directory"))
    });
    assert!(result.is_err());
    assert_eq!(store.stats().unwrap().descriptor_pages, 0);
    assert!(
        store
            .read(owner, |read| read.meta(escaped.unwrap()))
            .is_err()
    );
    let mut store = Store::open(store.into_memory()).unwrap();
    let replacement = store.write(owner, |tx| tx.create(9, 1)).unwrap();
    assert_eq!(replacement, escaped.unwrap()); // Uncommitted identities roll back too.
    assert_eq!(store.stats().unwrap().descriptor_pages, 1);
}
