use cdk_rsx_store::{Actor, Store};
use std::cell::Cell;
#[derive(Debug, PartialEq)]
pub(crate) enum Error { Memory(cdk_rsx_store::Error), Rejected }
impl From<cdk_rsx_store::Error> for Error {
    fn from(e: cdk_rsx_store::Error) -> Self { Self::Memory(e) }
}
#[cdk_rsx::service(actor = actor, error = Error)]
pub(crate) struct App { actor: Actor<memory::v2::Memory> }
include!(env!("STARTUP_GENERATED_ROOT"));
thread_local! {
    static INIT: Cell<u32> = const { Cell::new(0) };
    static RESTORE: Cell<u32> = const { Cell::new(0) };
    static FAIL: Cell<bool> = const { Cell::new(false) };
}
fn construct() -> Result<App, Error> {
    let store=Store::default();
    let actor=store.install(&memory::v2::KEY, |scope| scope.create(&memory::v2::KEY, 2))?;
    Ok(App::new(actor))
}
fn install((): ()) -> Result<(), Error> {
    INIT.set(INIT.get()+1); save(construct()?); Ok(())
}
fn reopen() -> Result<(), Error> {
    RESTORE.set(RESTORE.get()+1);
    if FAIL.get() { return Err(Error::Rejected) }
    save(construct()?); Ok(())
}
pub fn check() {
    std::panic::set_hook(Box::new(|_| {}));
    let current=__cdk_rsx_catalog_digest();
    let previous=const { cdk_rsx_store::catalog::<memory::v1::Memory>() }.digest(&[]);
    assert_ne!(current,previous,"fixture catalogs must differ");
    assert!(std::panic::catch_unwind(|| __cdk_rsx_initialize_root(())).is_err());
    assert_eq!(INIT.get(),0,"rejected init callback was invoked");
    assert!(std::panic::catch_unwind(__cdk_rsx_restore_root).is_err());
    assert_eq!(RESTORE.get(),0,"rejected restore callback was invoked");
    for saved in [current,previous] {
        assert!(__cdk_rsx_admit_digest(1,saved));
        assert!(std::panic::catch_unwind(__cdk_rsx_publish_root).is_err(),"empty app was published");
        __cdk_rsx_restore_root().unwrap();
        assert!(!__cdk_rsx_app_clear());
        __cdk_rsx_clear_app();
    }
    for mode in [0,2,-1,i32::MAX] {
        assert_eq!(__cdk_rsx_admit_digest(mode,[0xff;32]),mode==0);
    }
    assert!(__cdk_rsx_admit_digest(0,[0;32]));
    __cdk_rsx_initialize_root(()).unwrap();
    assert_eq!(INIT.get(),1);__cdk_rsx_clear_app();
    assert!(!__cdk_rsx_admit_digest(1,[0xff;32]));
    assert!(std::panic::catch_unwind(__cdk_rsx_restore_root).is_err(),"rejected digest bypassed admission");
    assert_eq!(RESTORE.get(),2,"rejected digest invoked typed restore");
    assert!(__cdk_rsx_admit_digest(1,previous));
    FAIL.set(true);
    assert_eq!(__cdk_rsx_restore_root(),Err(Error::Rejected),"failed callback did not return before publication");
    assert!(__cdk_rsx_app_clear(),"failed callback published an app");
    assert_eq!(RESTORE.get(),3);
    FAIL.set(false);__cdk_rsx_restore_root().unwrap();
    assert!(!__cdk_rsx_app_clear());__cdk_rsx_clear_app();
    println!("STARTUP_NATIVE_OK");
}
