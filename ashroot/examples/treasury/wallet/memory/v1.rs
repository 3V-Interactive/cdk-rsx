//! The wallet owns its managed tables and its independent raw counters.
use ashroot::{Foreign, I0, I1, Ordered, Restrict, backend::Hylix};
use cdk_rsx_engine_nyxus::NyxusData;

pub(super) const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();

#[derive(NyxusData)]
pub struct Data {
    pub(in crate::wallet) next_payment: u64,
    pub(in crate::wallet) transferred: u64,
}

ashroot::record! { pub struct Account { pub balance: u64 } }
ashroot::record! { pub struct Payment { pub from: u64, pub to: u64, pub amount: u64 } }
ashroot::projection! { pub Balance for Accounts[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.balance)),
} }
ashroot::projection! { pub Sender for Payments[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.from)),
} }
ashroot::projection! { pub Receiver for Payments[I1] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.to)),
} }
// SAFETY: portable immutable records and pure projections; the complete version
// file captures the persisted meaning and selected relationships.
ashroot::table! { unsafe pub Accounts {
    key: u64, row: Account, backend: Hylix, position: I0,
    indexes: ashroot::list![Ordered<Balance>], policy: POLICY,
} }
ashroot::table! { unsafe pub Payments {
    key: u64, row: Payment, backend: Hylix, position: I1,
    indexes: ashroot::list![Foreign<Sender, Accounts, Restrict>, Foreign<Receiver, Accounts, Restrict>],
    policy: POLICY,
} }
ashroot::database! { pub Tables { key: u64, tables: [Accounts, Payments], policy: POLICY } }

cdk_rsx_store::module_memory! {
    owner = crate::wallet, data = Data, dependencies = [POLICY];
    pub struct Memory;
    pub struct Children { pub(in crate::wallet) tables: ashroot::Memory<Tables> }
}
