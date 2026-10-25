//! Owner-private Hylix cell access requires the current actor capability.
//! Guards retain the Store loan token and cannot escape or cross an await.
pub(crate) use super::current::Cell;
use cdk_rsx_common::hylix::HylixValue;
use cdk_rsx_store::{Access, Loan, Scope};
use std::ops::{Deref,DerefMut};

impl<T: HylixValue> Cell<T> {
    pub(crate) fn new(value:T)->Self { Self { value:cdk_rsx_collections::hylix::SharedCell::new(value) } }
    pub(crate) fn share(&self)->Self { Self { value:self.value.share() } }
    /// # Safety
    /// This alias remains transient or receives the original owning edge.
    pub(crate) unsafe fn snapshot_handle(&self)->Self {
        Self { value:unsafe { self.value.snapshot_handle() } }
    }
    pub(crate) fn identity(&self)->cdk_rsx_collections::hylix::SharedCellIdentity { self.value.identity() }
    #[cfg(test)]
    pub(crate) fn ptr_eq(left:&Self,right:&Self)->bool { cdk_rsx_collections::hylix::SharedCell::ptr_eq(&left.value,&right.value) }
    pub(crate) fn read<'a>(&'a self, access:&'a impl Access)->cdk_rsx_store::Result<Read<'a,T>> {
        Ok(Read { value:self.value.try_read().map_err(cell_error)?, _loan:cdk_rsx_store::loan(access) })
    }
    pub(crate) fn write<'a>(&'a self, scope:&'a Scope<'_>)->cdk_rsx_store::Result<Write<'a,T>> {
        Ok(Write { value:self.value.try_edit().map_err(cell_error)?, _loan:cdk_rsx_store::loan(scope) })
    }
}
fn cell_error(error:cdk_rsx_engine_hylix::Error)->cdk_rsx_store::Error {
    match error {
        cdk_rsx_engine_hylix::Error::InvalidInput("stable cell already borrowed")=>cdk_rsx_store::Error::Borrowed,
        _=>cdk_rsx_store::Error::Hylix,
    }
}
pub(crate) struct Read<'a,T:HylixValue> { value:cdk_rsx_collections::hylix::Read<'a,T>, _loan:Loan<'a> }
impl<T:HylixValue> Deref for Read<'_,T> { type Target=T; fn deref(&self)->&T { &self.value } }
pub(crate) struct Write<'a,T:HylixValue> { value:cdk_rsx_collections::hylix::Edit<'a,T>, _loan:Loan<'a> }
impl<T:HylixValue> Deref for Write<'_,T> { type Target=T; fn deref(&self)->&T { &self.value } }
impl<T:HylixValue> DerefMut for Write<'_,T> { fn deref_mut(&mut self)->&mut T { &mut self.value } }

#[cfg(test)]
#[path="cell_tests.rs"]
mod tests;
