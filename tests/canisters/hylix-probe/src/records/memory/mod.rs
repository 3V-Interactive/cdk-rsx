pub mod v1;
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    let data = current::Data {
        entries: cdk_rsx_collections::hylix::Map::new(),
        pending: cdk_rsx_collections::hylix::Queue::new(),
        edits: 0,
        watch: cdk_rsx_collections::hylix::Shared::new(cdk_rsx_collections::hylix::Cell::new(0)),
        #[cfg(feature = "v2")]
        version: 2,
    };
    cdk_rsx_store::hylix::create(scope, &current::KEY, data)
}
