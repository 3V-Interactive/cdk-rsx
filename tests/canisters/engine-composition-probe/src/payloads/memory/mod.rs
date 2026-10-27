pub mod v1;
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
    arena: &mut dyn cdk_rsx_engine_minima::Storage,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            arena: arena.root(),
            values: super::checked(cdk_rsx_collections_minima::FixedVec::new(arena))?,
            slots: super::checked(cdk_rsx_collections_minima::SlotArena::new(arena))?,
            current: None,
            previous: None,
            revision: 0,
        },
    )
}
