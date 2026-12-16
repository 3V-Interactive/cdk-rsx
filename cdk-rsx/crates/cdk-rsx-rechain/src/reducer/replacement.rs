//! A pure decision over one private, possibly sparse projection.
use super::{Commit, CommitToken, Prepare};
use crate::Chain;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{self as store, Access, Scope};
use core::{marker::PhantomData, result::Result as Decision};

mod projection;
use projection::Plain;
pub use projection::{Keys, Plain as HylixPlain, Projection, Skip, Value};

#[cfg(test)]
mod tests;

/// Select an owner's data from the action and compute the next values once.
///
/// `select` returns [`Value`] for a small record, [`Keys`] for selected
/// map rows or set memberships, or a tuple of projections for a tuple
/// record. [`Skip`] omits a field. Implement [`Projection`] for an app-specific
/// layout or access strategy. A selection refusal runs
/// before any read. The decision gets only owned values and the action.
/// Neither function may use globals, other services or aliases to state.
///
/// Inside the owning service, pass the result directly to dispatch:
/// ```rust,ignore
/// let reducer = pure::<Transfers, _, _, _>(self.memory, select, reduce);
/// history.dispatch::<Transfers, _>(tx, &reducer, 0, |_, _| Ok(()))
/// ```
///
/// Neither function can capture the enclosing service.
/// ```compile_fail,E0308
/// use cdk_rsx_rechain::{Chain, reducer::{pure, Value}};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn capture<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, Scope<'_>, M>) {
///     let _ = pure::<C, _, _, ()>(memory, |_| Ok(Value), |total, _| {
///         *memory.write().unwrap() = 0;
///         Ok(total)
///     });
/// }
/// ```
#[inline(always)]
pub fn pure<C: Chain, B: ReadOwner<P>, P, E>(
    owner: B,
    select: fn(&C::Action) -> Decision<P, E>,
    reduce: fn(B::State, &C::Action) -> Decision<B::State, E>,
) -> Pure<C, B, P, E> {
    Pure {
        owner,
        select,
        reduce,
    }
}

/// A private reducer over a Nyxus or Hylix binding. A query cannot commit.
///
/// ```compile_fail,E0277
/// use cdk_rsx_rechain::{Chain, Commit, reducer::{pure, Value}};
/// use cdk_rsx_store::{ModuleMemory, ReadScope, binding::MemoryView};
/// fn writable<A>(_: impl Commit<A>) {}
/// fn query<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, ReadScope, M>) {
///     writable::<C::Action>(pure::<C, _, _, ()>(memory, |_| Ok(Value), |n, _| Ok(n)));
/// }
/// ```
pub struct Pure<C: Chain, B: ReadOwner<P>, P, E> {
    owner: B,
    select: fn(&C::Action) -> Decision<P, E>,
    reduce: fn(B::State, &C::Action) -> Decision<B::State, E>,
}

/// Opaque, single-use plan. The exact binding accompanies the decision so
/// that a wrapper cannot redirect the write to another owner of the same type.
///
/// ```compile_fail,E0616
/// use cdk_rsx_rechain::{Chain, Prepare, reducer::{pure, Value}};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn edit<C: Chain, M: ModuleMemory<Data = u64>>(
///     memory: MemoryView<'_, Scope<'_>, M>, action: &C::Action,
/// ) {
///     let reducer = pure::<C, _, _, ()>(memory, |_| Ok(Value), |n, _| Ok(n));
///     let mut plan = reducer.prepare(action).unwrap().unwrap();
///     plan.after += 1;
/// }
/// ```
pub struct Plan<C, B: ReadOwner<P>, P> {
    owner: B,
    selection: P,
    lease: B::Lease,
    before: B::State,
    after: B::State,
    chain: PhantomData<C>,
}

impl<C: Chain, B: ReadOwner<P>, P, E> Prepare<C::Action> for Pure<C, B, P, E> {
    type Error = E;
    type Plan = Plan<C, B, P>;

    #[inline(always)]
    fn prepare(&self, action: &C::Action) -> Result<Decision<Self::Plan, E>> {
        let selection = match (self.select)(action) {
            Ok(selection) => selection,
            Err(error) => return Ok(Err(error)),
        };
        let (before, lease) = self.owner.snapshot(&selection)?;
        Ok((self.reduce)(before, action).map(|after| Plan {
            owner: self.owner,
            selection,
            lease,
            before,
            after,
            chain: PhantomData,
        }))
    }
}

impl<C: Chain, B: WriteOwner<P>, P, E> Commit<C::Action> for Pure<C, B, P, E> {
    #[inline(always)]
    fn commit(&self, plan: Self::Plan, _: u64, authority: &CommitToken) -> Result<()> {
        if authority.chain() != C::ID {
            return Err(Error::Corrupt("wrong chain for Rechain replacement"));
        }
        // The read loan prevents intervening writes through admission.
        // Acquire the same owner's write loan without calling app code in between.
        drop(plan.lease);
        plan.owner.install(&plan.selection, plan.before, plan.after)
    }
}

// These traits are private to the adapter. Only the original SDK binding
// can lend the private record to a projection during commit.
pub trait ReadOwner<P>: Copy {
    type State: Copy + Eq;
    type Lease;
    fn snapshot(&self, selection: &P) -> Result<(Self::State, Self::Lease)>;
}
trait WriteOwner<P>: ReadOwner<P> {
    fn install(&self, selection: &P, before: Self::State, after: Self::State) -> Result<()>;
}

macro_rules! owners {
    ($engine:ident, $data:ident, $lease:ident $(, $bound:ident)?) => {
        impl<'a, A: Access, M: $engine::ModuleMemory, P: Projection<M::$data>> ReadOwner<P>
            for $engine::binding::MemoryView<'a, A, M>
        where P::State: Copy $(+ $bound)?
        {
            type State = P::State;
            type Lease = $engine::$lease<'a, M::$data>;
            #[inline(always)]
            fn snapshot(&self, selection: &P) -> Result<(Self::State, Self::Lease)> {
                let lease = self.read()?;
                Ok((selection.snapshot(&*lease), lease))
            }
        }
        impl<M: $engine::ModuleMemory, P: Projection<M::$data>> WriteOwner<P>
            for $engine::binding::MemoryView<'_, Scope<'_>, M>
        where P::State: Copy $(+ $bound)?
        {
            #[inline(always)]
            fn install(&self, selection: &P, before: Self::State, after: Self::State) -> Result<()> {
                let mut data = self.write()?;
                selection.apply(&mut *data, before, after);
                Ok(())
            }
        }
    };
}

use store::hylix;
owners!(store, Data, Data);
owners!(hylix, HylixData, Read, Plain);
