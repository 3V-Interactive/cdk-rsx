pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    cdk_rsx_store::hylix::create(
        scope,
        &current::KEY,
        current::Data {
            entries: cdk_rsx_collections::hylix::Map::new(),
            blob: cdk_rsx_collections::hylix::Blob::new(),
            revision: 0,
            #[cfg(feature = "v2")]
            migration: 2,
            #[cfg(feature = "v2")]
            obsolete_generations: cdk_rsx_collections::hylix::Vec::new(),
        },
    )
}
