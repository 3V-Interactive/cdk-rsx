//! Complete catalogs derived from each selected root's declared children.
const V1: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<super::memory::v1::Memory>();
const V2: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<super::memory::v2::Memory>();
fn catalog_v1() -> [u8; 32] {
    V1.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY])
}
fn catalog_v2() -> [u8; 32] {
    V2.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY])
}
fn catalog() -> [u8; 32] {
    if cfg!(feature = "v2") {
        catalog_v2()
    } else {
        catalog_v1()
    }
}
#[cfg(target_family = "wasm")]
thread_local! { static ADMITTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
#[cfg(target_family = "wasm")]
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(is_upgrade: i32) -> i32 {
    let accepted = match is_upgrade {
        0 => true,
        1 => {
            let saved = unsafe { cdk_rsx_memory_abi::read_saved_digest() };
            saved == catalog() || (cfg!(feature = "v2") && saved == catalog_v1())
        }
        _ => false,
    };
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub(super) fn require() {
    #[cfg(target_family = "wasm")]
    assert!(ADMITTED.get(), "root catalog not admitted");
}
pub(super) fn publish() {
    require();
    #[cfg(target_family = "wasm")]
    unsafe {
        cdk_rsx_memory_abi::write_saved_digest(catalog())
    };
}
