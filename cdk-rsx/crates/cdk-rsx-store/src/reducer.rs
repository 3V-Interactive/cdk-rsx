//! Synchronous composition of private owners. A tuple is one ordered reducer.
//! Keep the tree inside its owning service when its writes require history.
use crate::binding::transition::{self, Owner, Prepared, Writable};
use core::result::Result as Outcome;

/// The dispatcher chooses the commit authority and its infrastructure error.
/// Reducers report business refusals separately, during preparation.
pub trait Authority {
    type Failure;
}

/// Store supplies this only while committing an admitted local tree.
/// A caller cannot turn a partial commit failure into a normal return.
/// ```compile_fail,E0603
/// let local = cdk_rsx_store::reducer::Local(());
/// ```
pub struct Local(());
impl Authority for Local {
    type Failure = crate::Error;
}

/// Compute a plan from private state and the action, without writing.
/// A refusal drops every earlier plan. Dropping a plan must have no business
/// effects. Do not retain a plan beyond this synchronous actor frame.
pub trait Prepare<Action, D: Authority = Local> {
    type Error;
    type Plan;
    fn prepare(&self, action: &Action) -> Outcome<Outcome<Self::Plan, Self::Error>, D::Failure>;
}

/// Install a prepared change through its original binding. Only implement this
/// for writable views. Callers must trap on commit failure after admission.
pub trait Commit<Action, D: Authority = Local>: Prepare<Action, D> {
    fn commit(&self, plan: Self::Plan, authority: &D) -> Outcome<(), D::Failure>;
}

/// Run an unlogged action against one owner or a nested tuple. All owners
/// prepare before the first write. Each owner must occur only once.
/// Unexpected commit failures trap the turn, including partial tuple writes.
/// Discard the entire test instance after a native panic.
#[inline(always)]
pub fn dispatch<A, R: Commit<A> + ?Sized>(
    action: &A,
    reducers: &R,
) -> crate::Result<Outcome<(), R::Error>> {
    let plan = match reducers.prepare(action)? {
        Ok(plan) => plan,
        Err(reason) => return Ok(Err(reason)),
    };
    commit(reducers, plan);
    Ok(Ok(()))
}

/// Finish a previously prepared Store tree after external admission.
/// Coordinators such as Rechain call this once with the complete original
/// tree and plan. Application services normally use [dispatch].
#[inline(always)]
pub fn commit<A, R: Commit<A> + ?Sized>(reducers: &R, plan: R::Plan) {
    if let Err(error) = reducers.commit(plan, &Local(())) {
        crate::fatal(error)
    }
}

/// Bind a decision and its write to one private memory view. Use native
/// collections directly. Both functions and the plan must be independent of
/// globals, mutable aliases and other services.
///
/// A decision cannot capture an enclosing service or memory view.
/// ```compile_fail,E0308
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView, reducer::pure};
/// fn capture<M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, Scope<'_>, M>) {
///     let _ = pure(memory, |total, _: &()| {
///         *memory.write().unwrap() = 0;
///         Ok::<_, ()>(*total)
///     }, |total, next| *total = next);
/// }
/// ```
#[inline(always)]
pub fn pure<B: Owner, A, P, E>(
    owner: B,
    decide: fn(&B::Data, &A) -> Outcome<P, E>,
    apply: fn(&mut B::Data, P),
) -> Pure<B, A, P, E> {
    Pure {
        owner,
        decide,
        apply,
    }
}

/// A read scope can prepare a decision but cannot dispatch it.
/// ```compile_fail,E0277
/// use cdk_rsx_store::{ModuleMemory, ReadScope, binding::MemoryView, reducer::{pure, dispatch}};
/// fn query<M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, ReadScope<'_>, M>) {
///     let reducer = pure(memory, |n, _: &()| Ok::<_, ()>(*n), |n, next| *n = next);
///     let _ = dispatch(&(), &reducer);
/// }
/// ```
pub struct Pure<B: Owner, A, P, E> {
    owner: B,
    decide: fn(&B::Data, &A) -> Outcome<P, E>,
    apply: fn(&mut B::Data, P),
}

impl<B: Owner, A, P, E> Prepare<A> for Pure<B, A, P, E> {
    type Error = E;
    type Plan = Prepared<B, P>;

    #[inline(always)]
    fn prepare(&self, action: &A) -> crate::Result<Outcome<Self::Plan, E>> {
        transition::prepare(self.owner, action, self.decide, self.apply)
    }
}

impl<B: Writable, A, P, E> Commit<A> for Pure<B, A, P, E> {
    #[inline(always)]
    fn commit(&self, plan: Self::Plan, _: &Local) -> crate::Result<()> {
        plan.commit()
    }
}

impl<A, D: Authority> Prepare<A, D> for () {
    type Error = core::convert::Infallible;
    type Plan = ();
    fn prepare(&self, _: &A) -> Outcome<Outcome<(), Self::Error>, D::Failure> {
        Ok(Ok(()))
    }
}
impl<A, D: Authority> Commit<A, D> for () {
    fn commit(&self, _: (), _: &D) -> Outcome<(), D::Failure> {
        Ok(())
    }
}

macro_rules! reducers {
    ($($name:ident:$index:tt),+) => {
        impl<Action, D: Authority, E, $($name),+> Prepare<Action, D> for ($($name,)+)
        where $($name: Prepare<Action, D, Error = E>,)+ {
            type Error = E;
            type Plan = ($($name::Plan,)+);
            #[inline]
            fn prepare(&self, action: &Action) -> Outcome<Outcome<Self::Plan, E>, D::Failure> {
                $(let $name = match self.$index.prepare(action)? {
                    Ok(plan) => plan,
                    Err(error) => return Ok(Err(error)),
                };)+
                Ok(Ok(($($name,)+)))
            }
        }
        impl<Action, D: Authority, E, $($name),+> Commit<Action, D> for ($($name,)+)
        where $($name: Commit<Action, D, Error = E>,)+ {
            #[inline]
            fn commit(&self, plan: Self::Plan, authority: &D) -> Outcome<(), D::Failure> {
                $(self.$index.commit(plan.$index, authority)?;)+
                Ok(())
            }
        }
    };
}

#[allow(non_snake_case)]
mod tuples {
    use super::*;
    reducers!(A:0);
    reducers!(A:0,B:1);
    reducers!(A:0,B:1,C:2);
    reducers!(A:0,B:1,C:2,F:3);
    reducers!(A:0,B:1,C:2,F:3,G:4);
    reducers!(A:0,B:1,C:2,F:3,G:4,H:5);
}

impl<A, D: Authority, R: Prepare<A, D> + ?Sized> Prepare<A, D> for &R {
    type Error = R::Error;
    type Plan = R::Plan;
    #[inline]
    fn prepare(&self, action: &A) -> Outcome<Outcome<Self::Plan, Self::Error>, D::Failure> {
        (**self).prepare(action)
    }
}
impl<A, D: Authority, R: Commit<A, D> + ?Sized> Commit<A, D> for &R {
    #[inline]
    fn commit(&self, plan: Self::Plan, authority: &D) -> Outcome<(), D::Failure> {
        (**self).commit(plan, authority)
    }
}
