pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
    arena: &mut dyn cdk_rsx_engine_minima::Storage,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    let slots = super::checked(cdk_rsx_collections_minima::SlotArena::new(arena))?;
    // A nonowning address is valid to construct before allocation; the flags
    // in Data prevent accessing either placeholder before it is published.
    let placeholder = super::checked(cdk_rsx_collections_minima::SlotId::new(
        slots.identity(),
        0,
        1,
    ))?;
    scope.create(
        &current::KEY,
        current::Data {
            arena: arena.root(),
            values: super::checked(cdk_rsx_collections_minima::FixedVec::new(arena))?,
            slots,
            current: placeholder,
            previous: placeholder,
            initialized: false,
            has_previous: false,
            revision: 0,
            #[cfg(feature = "v2")]
            migration: 2,
        },
    )
}
