//! Attach Rechain authorization to a private Store transition.
use super::{Commit, CommitToken, Prepare};
use crate::Chain;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::binding::transition::{self, Owner, Prepared, Writable};
use core::{marker::PhantomData, result::Result as Decision};

#[cfg(test)]
mod tests;

/// Decide once from private data and the action. Apply the resulting plan
/// after all participating owners and history have admitted the action.
/// Neither function may use globals, mutable aliases or other services.
/// A plan can be a new scalar, a compact command or a list of changed rows.
///
/// A decision cannot capture another service or the enclosing memory view.
/// ```compile_fail,E0308
/// use cdk_rsx_rechain::{Chain, reducer::pure};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn capture<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, Scope<'_>, M>) {
///     let _ = pure::<C, _, _, ()>(memory, |total, _| {
///         *memory.write().unwrap() = 0;
///         Ok(*total)
///     }, |total, next| *total = next);
/// }
/// ```
#[inline(always)]
pub fn pure<C: Chain, B: Owner, P, E>(
    owner: B,
    decide: fn(&B::Data, &C::Action) -> Decision<P, E>,
    apply: fn(&mut B::Data, P),
) -> Pure<C, B, P, E> {
    Pure {
        owner,
        decide,
        apply,
    }
}

/// A query can prepare a decision but cannot commit it.
///
/// ```compile_fail,E0277
/// use cdk_rsx_rechain::{Chain, Commit, reducer::pure};
/// use cdk_rsx_store::{ModuleMemory, ReadScope, binding::MemoryView};
/// fn writable<A>(_: impl Commit<A>) {}
/// fn query<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, ReadScope, M>) {
///     writable::<C::Action>(pure::<C, _, _, ()>(memory, |n, _| Ok(*n), |n, next| *n = next));
/// }
/// ```
pub struct Pure<C: Chain, B: Owner, P, E> {
    owner: B,
    decide: fn(&B::Data, &C::Action) -> Decision<P, E>,
    apply: fn(&mut B::Data, P),
}

/// Only authorized dispatch may unwrap and commit a recorded change.
///
/// ```compile_fail,E0616
/// use cdk_rsx_rechain::{Chain, Prepare, reducer::pure};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn bypass<C: Chain, M: ModuleMemory<Data = u64>>(
///     memory: MemoryView<'_, Scope<'_>, M>, action: &C::Action,
/// ) {
///     let reducer = pure::<C, _, _, ()>(memory, |n, _| Ok(*n), |n, next| *n = next);
///     let plan = reducer.prepare(action).unwrap().unwrap();
///     plan.prepared.commit().unwrap();
/// }
/// ```
pub struct Plan<C, B: Owner, P> {
    prepared: Prepared<B, P>,
    chain: PhantomData<C>,
}

impl<C: Chain, B: Owner, P, E> Prepare<C::Action> for Pure<C, B, P, E> {
    type Error = E;
    type Plan = Plan<C, B, P>;

    #[inline(always)]
    fn prepare(&self, action: &C::Action) -> Result<Decision<Self::Plan, E>> {
        let decision = transition::prepare(self.owner, action, self.decide, self.apply)?;
        Ok(decision.map(|prepared| Plan {
            prepared,
            chain: PhantomData,
        }))
    }
}

impl<C: Chain, B: Writable, P, E> Commit<C::Action> for Pure<C, B, P, E> {
    #[inline(always)]
    fn commit(&self, plan: Self::Plan, _: u64, authority: &CommitToken) -> Result<()> {
        if authority.chain() != C::ID {
            return Err(Error::Corrupt("wrong chain for Rechain transition"));
        }
        Ok(plan.prepared.commit()?)
    }
}
