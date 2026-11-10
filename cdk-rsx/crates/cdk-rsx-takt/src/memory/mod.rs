//! Complete Takt-owned persisted contracts and their private interior-cell recipe.
//!
//! Public workflow/transport DTOs remain in `types`; saved versions never import
//! those live declarations. There is one workflow-state module per typed engine,
//! not one module per execution, node, request or payload.
pub(crate) mod cell;
mod node_table;
pub mod v1;
pub use v1 as current;
pub use v1::PayloadContract;

/// Read-only whole-batch preview. Rejection leaves every source owner, request,
/// key and deadline intact. Construct the target binding only after conversion.
pub fn check_migration<F, T>(
    access: &impl cdk_rsx_store::Access,
    reference: cdk_rsx_store::ModuleRef<current::Workflow<F::Data, F::Error>>,
    plan: &crate::migration::Planner<F, T>,
) -> Result<crate::migration::Report, crate::migration::Issue>
where
    F: crate::Definition,
    T: crate::Definition<Error = F::Error>,
{
    let binding = current::Workflow::bind(reference);
    let view = binding.view(access);
    let source = view.read()?;
    plan.prepare(access, &source).map(|(_, report)| report)
}

/// Convert only this workflow owner's state through the SDK's typed upgrade.
/// The parent delegates its Detached child and reattaches the returned child;
/// it never reads workflow memory or calls engine handlers during conversion.
///
/// Run `check_migration` before teardown for a typed refusal. Conversion repeats
/// validation synchronously on the exact source being consumed; failure traps
/// through the SDK and relies on IC upgrade rollback. This API does not admit a
/// predecessor catalog, suspend drivers or relax the application's KEEP gate.
pub fn evolve<'s, F, T>(
    upgrade: &cdk_rsx_store::Upgrade<'s>,
    source: cdk_rsx_store::Detached<'s, current::Workflow<F::Data, F::Error>>,
    plan: &crate::migration::Planner<F, T>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Workflow<T::Data, F::Error>>>
where
    F: crate::Definition,
    T: crate::Definition<Error = F::Error>,
{
    upgrade.convert(
        source,
        &current::Workflow::<F::Data, F::Error>::KEY,
        &current::Workflow::<T::Data, F::Error>::KEY,
        |upgrade, source| {
            plan.prepare(upgrade.scope(), &source)
                .map(|(target, _)| target)
                .map_err(|_| cdk_rsx_store::Error::Conversion)
        },
        |_, _, _| Ok(()),
    )
}

#[cfg(test)]
mod state_contract;
