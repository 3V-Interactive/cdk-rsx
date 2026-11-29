use cdk_rsx_takt::{Delay, Evidence, ParticipantContract, Safety};

pub const ECHO: ParticipantContract = ParticipantContract {
    id: "probe.pending-local.echo",
    safety: Safety::Reconcile,
    evidence: Evidence::Reconcile,
};

pub fn native(value: &u64) -> Option<u64> {
    (*value == u64::MAX).then_some(*value)
}

pub fn local(value: &u64) -> Option<u64> {
    (*value != u64::MAX).then_some(*value)
}

pub fn delay(value: &u64) -> Delay {
    Delay::Until(*value)
}

pub fn result(value: &u64) -> u64 {
    if cfg!(feature = "bad-definition") {
        value.wrapping_add(1)
    } else {
        *value
    }
}
