use super::Work;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::Access;
use std::rc::Rc;
pub struct Selectors {
    work: Rc<Work>,
}
impl Selectors {
    pub fn new(work: Rc<Work>) -> Self {
        Self { work }
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            owner: self,
            access,
        }
    }
}
pub struct View<'a, A: Access> {
    owner: &'a Selectors,
    access: &'a A,
}
impl<A: Access> View<'_, A> {
    pub fn counts(&self) -> Result<crate::wire::Counts> {
        #[cfg(not(feature = "nested-owners"))]
        let counts = self.owner.work.view(self.access).state.read()?.counts;
        #[cfg(feature = "nested-owners")]
        let counts = self.owner.work.summaries.counts(self.access)?;
        let [open, reserve, deliver, close, audit] = counts;
        Ok(crate::wire::Counts {
            open: open.into(),
            reserve: reserve.into(),
            deliver: deliver.into(),
            close: close.into(),
            audit: audit.into(),
        })
    }
    pub fn total(&self) -> Result<cdk_rsx::wire::Nat> {
        Ok(self.total_value()?.into())
    }
    pub(crate) fn total_value(&self) -> Result<u64> {
        #[cfg(not(feature = "nested-owners"))]
        let total = self.owner.work.view(self.access).state.read()?.total;
        #[cfg(feature = "nested-owners")]
        let total = self.owner.work.summaries.total(self.access)?;
        Ok(total)
    }
    pub fn last_caller(&self) -> Result<Option<cdk_rsx::Principal>> {
        let data = self.owner.work.view(self.access).state.read()?;
        Ok(data.has_last_caller.then_some(data.last_caller))
    }
    pub fn owner(&self) -> Result<cdk_rsx::Principal> {
        Ok(self.owner.work.view(self.access).state.read()?.owner)
    }
}
