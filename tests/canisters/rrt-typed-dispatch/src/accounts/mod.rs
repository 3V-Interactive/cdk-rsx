pub mod memory;
use crate::Reply;
use cdk_rsx_store::{Access, Detached, NyxusData, Result, Scope, binding, reducer};
use memory::current as Mem;

// Compile the same data, decision, application and tuple dispatch as Kani.
type M = Mem::Memory;
include!("../../../../../verification/proofs/typed-dispatch/accounts.rs");

pub fn create<'s>(scope: &Scope<'s>, balance: u64, tag: u64) -> Result<Detached<'s, M>> {
    scope.create(&Mem::KEY, Account { balance, tag })
}

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Owner;

impl<A: Access> View<'_, A> {
    pub fn snapshot(&self) -> Result<(u64, u64)> {
        let row = self.memory.read()?;
        Ok((row.balance, row.tag))
    }
}

impl View<'_, Scope<'_>> {
    pub fn send(self, destination: Self, amount: u64) -> Result<Reply> {
        Ok(match transfer(self.memory, destination.memory, amount)? {
            Ok(()) => Reply::Success,
            Err(Refusal::Zero) => Reply::Zero,
            Err(Refusal::Insufficient) => Reply::Insufficient,
            Err(Refusal::Overflow) => Reply::Overflow,
        })
    }
}
