//! Closed actual-target catalog derived from the frozen owning module graph.
include!(concat!(env!("OUT_DIR"), "/source_policy.rs"));
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<super::memory::v1::Memory>();
pub fn catalog() -> [u8; 32] {
    CATALOG.digest(&[cdk_rsx_collections::COLLECTIONS_POLICY, GRAPH_POLICY])
}
thread_local! {static ADMITTED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(is_upgrade: i32) -> i32 {
    let target = catalog();
    let accepted = is_upgrade == 0 || unsafe { cdk_rsx_memory_abi::read_saved_digest() } == target;
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub fn publish() {
    assert!(ADMITTED.get(), "compiled root catalog was not admitted");
    unsafe { cdk_rsx_memory_abi::write_saved_digest(catalog()) };
}
