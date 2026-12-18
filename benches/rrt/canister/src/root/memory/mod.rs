pub mod v1;
pub use v1::Memory;

#[cfg(test)]
#[test]
fn complete_library_and_seven_workflow_catalog_is_compiled() {
    const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<v1::Memory>();
    #[cfg(feature = "nested-owners")]
    assert_eq!(CATALOG.module_count(), 19);
    #[cfg(not(feature = "nested-owners"))]
    assert_eq!(CATALOG.module_count(), 17);
    assert_ne!(CATALOG.digest(&[]), [0; 32]);
}
