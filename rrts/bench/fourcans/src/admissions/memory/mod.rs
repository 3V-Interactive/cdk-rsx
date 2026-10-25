pub mod v1;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;
pub fn new<'s>(scope: &Scope<'s>, owner: cdk_rsx::Principal) -> Result<Detached<'s, Memory>> {
    Ok(cdk_rsx_store::hylix::create(scope,
        &KEY,
        v1::Data {
            owner,
            entries: cdk_rsx_common::hylix::Vec::new(),
            next_to_start: 0,
        },
    )?)
}
pub(super) fn bind(reference: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(reference, &KEY)
}
impl From<crate::flows::Workflow> for v1::Workflow {
    fn from(v: crate::flows::Workflow) -> Self {
        match v {
            crate::flows::Workflow::Local => Self::Local,
            crate::flows::Workflow::Parallel => Self::Parallel,
            crate::flows::Workflow::Sequence => Self::Sequence,
            crate::flows::Workflow::Scheduled => Self::Scheduled,
            crate::flows::Workflow::Child => Self::Child,
            crate::flows::Workflow::Fanout => Self::Fanout,
            crate::flows::Workflow::Relay => Self::Relay,
        }
    }
}
impl From<v1::Workflow> for crate::flows::Workflow {
    fn from(v: v1::Workflow) -> Self {
        match v {
            v1::Workflow::Local => Self::Local,
            v1::Workflow::Parallel => Self::Parallel,
            v1::Workflow::Sequence => Self::Sequence,
            v1::Workflow::Scheduled => Self::Scheduled,
            v1::Workflow::Child => Self::Child,
            v1::Workflow::Fanout => Self::Fanout,
            v1::Workflow::Relay => Self::Relay,
        }
    }
}
impl From<cdk_rsx_takt::Problem> for v1::Problem {
    fn from(v: cdk_rsx_takt::Problem) -> Self {
        match v {
            cdk_rsx_takt::Problem::Busy => Self::Busy,
            cdk_rsx_takt::Problem::PayloadTooLarge => Self::PayloadTooLarge,
            cdk_rsx_takt::Problem::Missing => Self::Missing,
            cdk_rsx_takt::Problem::Pending => Self::Pending,
            cdk_rsx_takt::Problem::StaleKey => Self::StaleKey,
            cdk_rsx_takt::Problem::NotBlocked => Self::NotBlocked,
            cdk_rsx_takt::Problem::UnsafeRetry => Self::UnsafeRetry,
            cdk_rsx_takt::Problem::InvalidEvent => Self::InvalidEvent,
            cdk_rsx_takt::Problem::DefinitionChanged => Self::DefinitionChanged,
            cdk_rsx_takt::Problem::PendingCalls => Self::PendingCalls,
            cdk_rsx_takt::Problem::PendingAddress => Self::PendingAddress,
        }
    }
}
impl From<v1::Problem> for cdk_rsx_takt::Problem {
    fn from(v: v1::Problem) -> Self {
        match v {
            v1::Problem::Busy => Self::Busy,
            v1::Problem::PayloadTooLarge => Self::PayloadTooLarge,
            v1::Problem::Missing => Self::Missing,
            v1::Problem::Pending => Self::Pending,
            v1::Problem::StaleKey => Self::StaleKey,
            v1::Problem::NotBlocked => Self::NotBlocked,
            v1::Problem::UnsafeRetry => Self::UnsafeRetry,
            v1::Problem::InvalidEvent => Self::InvalidEvent,
            v1::Problem::DefinitionChanged => Self::DefinitionChanged,
            v1::Problem::PendingCalls => Self::PendingCalls,
            v1::Problem::PendingAddress => Self::PendingAddress,
        }
    }
}
