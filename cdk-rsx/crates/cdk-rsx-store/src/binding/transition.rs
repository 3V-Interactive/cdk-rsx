//! One synchronous decision and write bound to the same private memory.
//! A prepared change can wait for sibling decisions or history admission
//! within this actor frame. It must never cross an await.
use crate::{self as store, Access, Result, Scope, hylix};
use core::{ops::Deref, result::Result as Decision};

mod sealed {
    pub trait Binding {}
}

/// A Nyxus or Hylix memory view. Only Store supplies these bindings.
pub trait Owner: sealed::Binding + Copy {
    type Data;
    type Lease: Deref<Target = Self::Data>;
    #[doc(hidden)]
    fn lease(self) -> Result<Self::Lease>;
}

/// The write capability is present only inside a write scope.
pub trait Writable: Owner {
    #[doc(hidden)]
    fn install<P>(self, change: P, apply: fn(&mut Self::Data, P)) -> Result<()>;
}

/// A single-use change. Dropping it releases the read loan without a write.
/// The plan and the function that consumes it belong to the original owner.
/// A leaf extracted from a tuple cannot be applied through a fallible call.
/// ```compile_fail,E0624
/// use cdk_rsx_store::binding::transition::{Prepared, Writable};
/// fn bypass<B: Writable, P>(leaf: Prepared<B, P>) -> cdk_rsx_store::Result<()> {
///     leaf.commit()
/// }
/// ```
#[must_use = "commit the change after all decisions succeed, or drop it to abandon the change"]
pub struct Prepared<B: Owner, P> {
    owner: B,
    lease: B::Lease,
    change: P,
    apply: fn(&mut B::Data, P),
}

/// Decide from this owner's current data and the action. Expected business
/// refusals go in the inner result. Keep the decision, plan (including Drop)
/// and write free of other services, globals and shared mutable aliases.
/// The read loan prevents writes through this binding until commit or drop.
/// It does not freeze parent routing or the contents of interior-mutable fields.
///
/// For multiple owners, prepare all of them before committing any. Route
/// each owner once. A storage error after the first write must trap the turn.
/// A returned error by itself does not roll back Store writes.
#[inline(always)]
pub(crate) fn prepare<B: Owner, A, P, E>(
    owner: B,
    action: &A,
    decide: fn(&B::Data, &A) -> Decision<P, E>,
    apply: fn(&mut B::Data, P),
) -> Result<Decision<Prepared<B, P>, E>> {
    let lease = owner.lease()?;
    Ok(decide(&lease, action).map(|change| Prepared {
        owner,
        lease,
        change,
        apply,
    }))
}

impl<B: Writable, P> Prepared<B, P> {
    /// Acquire the write loan immediately after releasing the read loan.
    /// The owner's apply function handles retirement of displaced Hylix values.
    #[inline(always)]
    pub(crate) fn commit(self) -> Result<()> {
        drop(self.lease);
        self.owner.install(self.change, self.apply)
    }
}

macro_rules! owners {
    ($engine:ident, $data:ident, $lease:ident) => {
        impl<A: Access, M: $engine::ModuleMemory> sealed::Binding
            for $engine::binding::MemoryView<'_, A, M>
        {
        }
        impl<'a, A: Access, M: $engine::ModuleMemory> Owner
            for $engine::binding::MemoryView<'a, A, M>
        {
            type Data = M::$data;
            type Lease = $engine::$lease<'a, Self::Data>;
            #[inline(always)]
            fn lease(self) -> Result<Self::Lease> {
                self.read()
            }
        }
        impl<M: $engine::ModuleMemory> Writable for $engine::binding::MemoryView<'_, Scope<'_>, M> {
            #[inline(always)]
            fn install<P>(self, change: P, apply: fn(&mut Self::Data, P)) -> Result<()> {
                let mut data = self.write()?;
                apply(&mut *data, change);
                Ok(())
            }
        }
        impl<M: $engine::ModuleMemory> $engine::binding::MemoryView<'_, Scope<'_>, M> {
            /// Decide and immediately apply an unlogged change to this owner.
            /// Use [crate::reducer::dispatch] for coordinated changes. Keep history-bound
            /// operations behind their chain's dispatch authority.
            #[inline(always)]
            pub fn transition<A, P, E>(
                &self,
                action: &A,
                decide: fn(&M::$data, &A) -> Decision<P, E>,
                apply: fn(&mut M::$data, P),
            ) -> Result<Decision<(), E>> {
                match prepare(*self, action, decide, apply)? {
                    Ok(plan) => plan.commit().map(Ok),
                    Err(reason) => Ok(Err(reason)),
                }
            }
        }
    };
}

owners!(store, Data, Data);
owners!(hylix, HylixData, Read);
