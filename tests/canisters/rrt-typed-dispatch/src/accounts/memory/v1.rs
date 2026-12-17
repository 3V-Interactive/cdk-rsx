// The proof's fixed leaf tag alone cannot identify the account definition.
// Include the shared declaration in this installed owner's source policy.
#[cdk_rsx_store::memory(
    owner = crate::accounts,
    data = crate::accounts::Account,
    sources = [include_str!("../../../../../../verification/proofs/typed-dispatch/accounts.rs")]
)]
pub struct Memory;
