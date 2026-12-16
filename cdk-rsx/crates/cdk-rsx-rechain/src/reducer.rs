//! Pure preparation followed by dispatch-authorized mutation.
use cdk_rsx_reactor::Result;

mod replacement;
pub use replacement::{HylixPlain, Keys, Projection, Pure, Skip, Value, pure};

/// Only Rechain dispatch can construct this authority. Reducer implementations
/// require it for their commit method; application code exposes selectors and
/// dispatch, never its concrete reducers or prepared plans.
///
/// ```compile_fail
/// let token = cdk_rsx_rechain::CommitToken { chain: 0 };
/// ```
pub struct CommitToken {
    pub(crate) chain: u8,
}
impl CommitToken {
    pub fn chain(&self) -> u8 {
        self.chain
    }
}

/// Implement on a service view with `A: Access`, so preparation has no write
/// capability. Read only its own memory and the action. Bind trusted external facts in the thunk.
pub trait Prepare<Action> {
    type Error;
    type Plan;
    fn prepare(&self, action: &Action) -> Result<core::result::Result<Self::Plan, Self::Error>>;
}
/// Implement separately for the writable `Scope`. Expected rejections belong to
/// `prepare`; a storage/invariant failure here must abort the IC execution.
pub trait Commit<Action>: Prepare<Action> {
    fn commit(&self, plan: Self::Plan, block: u64, authority: &CommitToken) -> Result<()>;
}
impl<T> Prepare<T> for () {
    type Error = core::convert::Infallible;
    type Plan = ();
    fn prepare(&self, _: &T) -> Result<core::result::Result<(), Self::Error>> {
        Ok(Ok(()))
    }
}
impl<T> Commit<T> for () {
    fn commit(&self, _: (), _: u64, _: &CommitToken) -> Result<()> {
        Ok(())
    }
}
macro_rules! reducers {
    ($($name:ident:$index:tt),+) => {
        impl<Action,E,$($name),+> Prepare<Action> for ($($name,)+)
        where $($name: Prepare<Action,Error=E>,)+ {
            type Error=E; type Plan=($($name::Plan,)+);
            fn prepare(&self,action:&Action)->Result<core::result::Result<Self::Plan,E>> {
                $(let $name=match self.$index.prepare(action)? {Ok(plan)=>plan,Err(error)=>return Ok(Err(error))};)+
                Ok(Ok(($($name,)+)))
            }
        }
        impl<Action,E,$($name),+> Commit<Action> for ($($name,)+)
        where $($name: Commit<Action,Error=E>,)+ {
            fn commit(&self,plan:Self::Plan,block:u64,authority:&CommitToken)->Result<()> {
                $(self.$index.commit(plan.$index,block,authority)?;)+ Ok(())
            }
        }
    };
}
#[allow(non_snake_case)]
mod tuples {
    use super::*;
    reducers!(A:0,B:1);
    reducers!(A:0,B:1,C:2);
    reducers!(A:0,B:1,C:2,D:3);
    reducers!(A:0,B:1,C:2,D:3,Ee:4);
    reducers!(A:0,B:1,C:2,D:3,Ee:4,F:5);
}

impl<Action, R: Prepare<Action> + ?Sized> Prepare<Action> for &R {
    type Error = R::Error;
    type Plan = R::Plan;
    fn prepare(&self, a: &Action) -> Result<core::result::Result<Self::Plan, Self::Error>> {
        (**self).prepare(a)
    }
}
impl<Action, R: Commit<Action> + ?Sized> Commit<Action> for &R {
    fn commit(&self, p: Self::Plan, b: u64, t: &CommitToken) -> Result<()> {
        (**self).commit(p, b, t)
    }
}
