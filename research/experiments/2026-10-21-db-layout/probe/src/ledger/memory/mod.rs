pub mod v1;
pub use v1 as current;

pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    cdk_rsx_store::stable::create(
        scope,
        &current::KEY,
        current::Data {
            accounts: Default::default(),
            inventory: Default::default(),
            events: Default::default(),
        },
    )
}
