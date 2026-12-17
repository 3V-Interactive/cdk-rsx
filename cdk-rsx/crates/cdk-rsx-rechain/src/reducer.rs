//! Authorize an ordinary Store reducer tree after Rechain admission.
use crate::Chain;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::reducer::{Authority, commit};
pub use cdk_rsx_store::reducer::{Commit, Prepare};
use core::{marker::PhantomData, result::Result as Decision};

#[cfg(test)]
mod tests;

/// Only Rechain dispatch can construct this authority. The block number is
/// the admitted sequence number, including on chains with recording disabled.
///
/// ```compile_fail,E0451
/// let token = cdk_rsx_rechain::CommitToken { chain: 0, block: 1 };
/// ```
pub struct CommitToken {
    pub(crate) chain: u8,
    pub(crate) block: u64,
}
impl CommitToken {
    pub fn chain(&self) -> u8 {
        self.chain
    }
    pub fn block(&self) -> u64 {
        self.block
    }
}
impl Authority for CommitToken {
    type Failure = Error;
}

/// Bind the entire Store tree to a chain once, inside the owner. Expose only
/// the recorded wrapper or the method that dispatches it. Giving callers
/// the raw tree would also let them use Store's local dispatch.
///
/// A recorded tree cannot be passed to unlogged dispatch.
/// ```compile_fail,E0277
/// use cdk_rsx_rechain::{Chain, reducer::recorded};
/// use cdk_rsx_store::reducer::{Commit, dispatch};
/// fn bypass<C: Chain>(tree: impl Commit<C::Action>, action: &C::Action) {
///     let _ = dispatch(action, &recorded::<C, _>(tree));
/// }
/// ```
#[inline(always)]
pub fn recorded<C: Chain, R: Prepare<C::Action>>(tree: R) -> Recorded<C, R> {
    Recorded {
        tree,
        chain: PhantomData,
    }
}

pub struct Recorded<C, R> {
    tree: R,
    chain: PhantomData<C>,
}

/// Keep the unlogged plan private through history admission.
/// ```compile_fail,E0616
/// use cdk_rsx_rechain::{Chain, Prepare, reducer::recorded};
/// use cdk_rsx_store::reducer::{Commit, commit};
/// fn bypass<C: Chain>(tree: impl Commit<C::Action>, action: &C::Action) {
///     let recorded = recorded::<C, _>(&tree);
///     if let Ok(Ok(plan)) = recorded.prepare(action) {
///         commit(&tree, plan.prepared);
///     }
/// }
/// ```
pub struct Plan<C: Chain, R: Prepare<C::Action>> {
    prepared: R::Plan,
    chain: PhantomData<C>,
}

impl<C: Chain, R: Prepare<C::Action>> Prepare<C::Action, CommitToken> for Recorded<C, R> {
    type Error = R::Error;
    type Plan = Plan<C, R>;

    #[inline(always)]
    fn prepare(&self, action: &C::Action) -> Result<Decision<Self::Plan, Self::Error>> {
        Ok(self.tree.prepare(action)?.map(|prepared| Plan {
            prepared,
            chain: PhantomData,
        }))
    }
}

impl<C: Chain, R: Commit<C::Action>> Commit<C::Action, CommitToken> for Recorded<C, R> {
    #[inline(always)]
    fn commit(&self, plan: Self::Plan, authority: &CommitToken) -> Result<()> {
        if authority.chain() != C::ID {
            return Err(Error::Corrupt("wrong chain for Rechain transition"));
        }
        commit(&self.tree, plan.prepared);
        Ok(())
    }
}
