use cdk_rsx_takt::{Delay, Evidence, ParticipantContract, Safety};

pub const ECHO: ParticipantContract = ParticipantContract {
    id: "probe.pending-local.echo",
    safety: Safety::Reconcile,
    evidence: Evidence::Reconcile,
};

pub const RECEIPT: ParticipantContract = ParticipantContract {
    id: "probe.pending-local.receipt",
    ..ECHO
};

pub fn receipt(value: &u64) -> Option<u64> {
    (*value == u64::MAX - 1 || *value == u64::MAX - 2).then_some(*value)
}

pub fn charge(value: &u64) -> Option<u64> {
    (*value == u64::MAX - 3 || *value == u64::MAX - 4).then_some(*value)
}

pub fn valid_until(value: &u64) -> Option<u64> {
    (*value == u64::MAX - 4).then_some(0)
}

pub fn transient(code: &u32) -> bool {
    *code == 7
}

pub fn decode(bytes: &super::memory::v1::Receipt) -> u64 {
    assert_eq!(bytes.as_slice(), &[41]);
    u64::from(bytes[0]) + 1
}

pub fn native(value: &u64) -> Option<u64> {
    (*value == u64::MAX).then_some(*value)
}

pub fn local(value: &u64) -> Option<u64> {
    (*value < u64::MAX - 4).then_some(*value)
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
