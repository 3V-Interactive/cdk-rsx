pub mod v1;
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    cdk_rsx_store::hylix::create(
        scope,
        &current::KEY,
        current::Data {
            map: cdk_rsx_collections::hylix::Map::new(),
            values: cdk_rsx_collections::hylix::Vec::new(),
            set: cdk_rsx_collections::hylix::Set::new(),
        },
    )
}
