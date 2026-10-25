//! Compile the exact frozen source/target owning graphs before saved access.
use std::cell::Cell;
const V1: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<crate::root::memory::v1::Memory>();
const V2: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<crate::root::memory::v2::Memory>();
pub fn v1() -> [u8; 32] { V1.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY]) }
pub fn v2() -> [u8; 32] { V2.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY]) }
fn target() -> [u8; 32] {
    if cfg!(feature = "revision-two") {
        v2()
    } else {
        v1()
    }
}
thread_local! {static ADMITTED:Cell<bool>=const{Cell::new(false)};}
/// Called by the canonical transformer after fresh statics and before any Rust
/// lifecycle/allocator invocation. Its metadata and SHA computations allocate nothing.
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(is_upgrade: i32) -> i32 {
    let accepted = if is_upgrade == 0 {
        true
    } else {
        let saved = unsafe { cdk_rsx_memory_abi::read_saved_digest() };
        saved == target() || (cfg!(feature = "revision-two") && saved == v1())
    };
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub fn publish_target() {
    assert!(
        ADMITTED.get(),
        "typed-root catalog was not admitted before opening"
    );
    unsafe { cdk_rsx_memory_abi::write_saved_digest(target()) };
}
