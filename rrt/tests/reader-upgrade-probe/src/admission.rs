//! Both images use the exact same declared module and representation contracts.
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<crate::root::memory::v1::Memory>();
fn target() -> [u8; 32] { CATALOG.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY]) }
thread_local! { static ADMITTED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)}; }
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(upgrade: i32) -> i32 {
    let accepted = upgrade == 0 || unsafe { cdk_rsx_memory_abi::read_saved_digest() } == target();
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub fn publish() {
    assert!(ADMITTED.get());
    unsafe { cdk_rsx_memory_abi::write_saved_digest(target()) };
}
