use super::Work;
use hrrt_common::Result;
use std::rc::Rc;
pub struct Selectors {
    work: Rc<Work>,
}
impl Selectors {
    pub fn new(work: Rc<Work>) -> Self {
        Self { work }
    }
    pub fn counts(&self) -> Result<crate::wire::Counts> {
        let [open, reserve, deliver, close, audit] = self.work.state.borrow().counts;
        Ok(crate::wire::Counts {
            open: open.into(),
            reserve: reserve.into(),
            deliver: deliver.into(),
            close: close.into(),
            audit: audit.into(),
        })
    }
    pub fn total(&self) -> Result<cdk_rsx::wire::Nat> {
        Ok(self.work.state.borrow().total.into())
    }
    pub fn last_caller(&self) -> Result<Option<cdk_rsx::Principal>> {
        Ok(self.work.state.borrow().last_caller)
    }
    pub fn owner(&self) -> Result<cdk_rsx::Principal> {
        Ok(self.work.state.borrow().owner)
    }
}
