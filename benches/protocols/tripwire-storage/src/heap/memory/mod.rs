pub mod v1;
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            values: cdk_rsx_collections::nyxus::Map::new(),
        },
    )
}
