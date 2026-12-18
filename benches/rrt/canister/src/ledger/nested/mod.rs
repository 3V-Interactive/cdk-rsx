//! One recorded action touches the caller, total and per-kind counts. Each
//! child prepares against its own Nyxus memory, with no sibling access.
mod counts;
pub mod memory;
mod totals;

use super::Envelope;
use crate::wire::BusinessError;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, ModuleRef, Scope, reducer::Commit};

pub(super) struct Summaries {
    totals: totals::Totals,
    counts: counts::Counts,
}

impl Summaries {
    pub(super) fn bind(reference: ModuleRef<memory::Memory>, access: &impl Access) -> Result<Self> {
        let children = reference.children(access, &memory::v1::KEY)?;
        Ok(Self {
            totals: totals::Totals::bind(
                children.totals.reference(access)?.ok_or(Error::NotFound)?,
            ),
            counts: counts::Counts::bind(
                children.counts.reference(access)?.ok_or(Error::NotFound)?,
            ),
        })
    }

    pub(super) fn changes<'a, 'view, 'scope>(
        &'view self,
        access: &'view Scope<'scope>,
    ) -> impl Commit<Envelope<'a>, Error = BusinessError> {
        (
            self.totals.view(access).change(),
            self.counts.view(access).change(),
        )
    }

    pub(super) fn total(&self, access: &impl Access) -> Result<u64> {
        Ok(self.totals.view(access).value()?)
    }

    pub(super) fn counts(&self, access: &impl Access) -> Result<[u64; 5]> {
        Ok(self.counts.view(access).value()?)
    }
}
