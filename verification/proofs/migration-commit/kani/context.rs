// Controlled callees: admitted target, callback result/app installation and
// catalog-write leaf. This verifies the actual emitted sequencing, not leaves.
use std::cell::Cell;
#[derive(Debug, PartialEq)] struct Error;
thread_local! {
    static APP: Cell<bool> = const { Cell::new(false) };
    static CALLBACK_FAIL: Cell<bool> = const { Cell::new(false) };
    static INSTALL_APP: Cell<bool> = const { Cell::new(true) };
    static TRACE: Cell<u64> = const { Cell::new(0) };
    static PUBLISHED: Cell<bool> = const { Cell::new(false) };
}
fn event(value:u64) { TRACE.set(TRACE.get()*10+value); }
fn __cdk_rsx_require_admission() { event(1); }
fn __cdk_rsx_catalog_digest()->[u8;32] { [0x21;32] }
extern crate self as cdk_rsx;
extern crate self as cdk_rsx_store;
pub mod transient {
    pub struct RootKey;
    impl RootKey { pub fn is_empty(app:&'static std::thread::LocalKey<std::cell::Cell<bool>>)->bool { !app.get() } }
}
pub mod __private {
    pub unsafe fn write_saved_digest(value:[u8;32]) {
        assert_eq!(value,[0x21;32]); crate::event(4); crate::PUBLISHED.set(true);
    }
}
fn reopen()->Result<(),Error> {
    event(2);
    if INSTALL_APP.get() { APP.set(true); }
    if CALLBACK_FAIL.get() { return Err(Error); }
    Ok(())
}
fn install(():())->Result<(),Error> { reopen() }
fn reset(fail:bool,install:bool) {
    APP.set(false); CALLBACK_FAIL.set(fail); INSTALL_APP.set(install);
    TRACE.set(0); PUBLISHED.set(false);
}
