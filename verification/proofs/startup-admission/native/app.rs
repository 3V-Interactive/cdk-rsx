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
fn expect_panic<T>(expected: &str, operation: impl FnOnce() -> T + std::panic::UnwindSafe) {
    // Silence expected rejections only. A failing witness must still report its assertion.
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result=std::panic::catch_unwind(operation);
    std::panic::set_hook(hook);
    let payload=result.err().expect("expected root operation to panic");
    let message=payload.downcast_ref::<&str>().copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    assert_eq!(message,Some(expected),"unexpected root rejection");
}
pub fn check() {
    // Derive the expected catalogs independently of the emitted policy list.
    let policies=&[cdk_rsx::transient::__ROOT_POLICY];
    let v2=const { cdk_rsx_store::catalog::<memory::v2::Memory>() };
    let v1=const { cdk_rsx_store::catalog::<memory::v1::Memory>() };
    let current=v2.digest(policies);
    let previous=v1.digest(policies);
    assert_eq!(__cdk_rsx_catalog_digest(),current,"target root policy mismatch");
    assert_ne!(current,previous,"fixture catalogs must differ");
    expect_panic("root catalog not admitted",|| __cdk_rsx_initialize_root(()));
    assert_eq!(INIT.get(),0,"rejected init callback was invoked");
    expect_panic("root catalog not admitted",__cdk_rsx_restore_root);
    assert_eq!(RESTORE.get(),0,"rejected restore callback was invoked");
    for (saved,without_policy) in [(current,v2.digest(&[])),(previous,v1.digest(&[]))] {
        assert!(__cdk_rsx_admit_digest(1,saved));
        expect_panic("root callback did not install app",__cdk_rsx_publish_root);
        __cdk_rsx_restore_root().unwrap();
        assert!(!__cdk_rsx_app_clear());
        __cdk_rsx_clear_app();
        let restores=RESTORE.get();
        assert!(!__cdk_rsx_admit_digest(1,without_policy),"admitted a digest missing the root policy");
        expect_panic("root catalog not admitted",__cdk_rsx_restore_root);
        assert_eq!(RESTORE.get(),restores,"missing root policy reached typed restore");
        assert!(__cdk_rsx_app_clear());
    }
    for mode in [0,2,-1,i32::MAX] {
        assert_eq!(__cdk_rsx_admit_digest(mode,[0xff;32]),mode==0);
    }
    assert!(__cdk_rsx_admit_digest(0,[0;32]));
    __cdk_rsx_initialize_root(()).unwrap();
    assert_eq!(INIT.get(),1);__cdk_rsx_clear_app();
    assert!(!__cdk_rsx_admit_digest(1,[0xff;32]));
    expect_panic("root catalog not admitted",__cdk_rsx_restore_root);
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
