//! Complete catalog of the frozen owning module graph.
const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<super::memory::v1::Memory>();
const GRAPH: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "chat/send/definition",
    &[include_str!("../workflows/send/send.takt.json")],
);
fn catalog() -> [u8; 32] {
    CATALOG.digest(&[cdk_rsx::transient::__ROOT_POLICY, GRAPH])
}
thread_local! {static ADMITTED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
pub extern "C" fn admit(upgrade: i32) -> i32 {
    let accepted = upgrade == 0 || unsafe { cdk_rsx_memory_abi::read_saved_digest() } == catalog();
    ADMITTED.set(accepted);
    i32::from(accepted)
}
pub fn publish() {
    assert!(ADMITTED.get());
    unsafe { cdk_rsx_memory_abi::write_saved_digest(catalog()) }
}
