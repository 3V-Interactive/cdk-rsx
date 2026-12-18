use super::memory::current::{Error, Payment};
use cdk_rsx_takt::{
    Endpoint, Evidence, MethodKind, ParticipantContract, RemotePlan, Reply, Safety,
};

#[allow(non_upper_case_globals)]
pub const contract: ParticipantContract = ParticipantContract {
    id: "escrow.credit.v1",
    safety: Safety::Reconcile,
    evidence: Evidence::Reconcile,
};

pub type CreditArgs = (u64, u64);
pub type CreditReply = ((u64, u64),);
pub struct Vault;
impl Vault {
    #[allow(non_upper_case_globals)]
    pub const credit: Endpoint<CreditArgs, CreditReply> =
        Endpoint::new("credit", MethodKind::Update);
}

pub fn request(payment: &Payment) -> RemotePlan<CreditArgs, Payment, Error> {
    RemotePlan::Call {
        canister: payment.vault,
        args: (payment.order, payment.amount),
    }
}

pub fn accept(payment: &Payment, (receipt,): CreditReply) -> Reply<Payment, Error> {
    if receipt == (payment.order, payment.amount) {
        Reply::Ok(*payment)
    } else {
        Reply::Unknown
    }
}
