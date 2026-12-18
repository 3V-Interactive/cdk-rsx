//! One immutable order per pair. Nothing here depends on a caller API or on Takt's scheduler.
pub mod memory;

use crate::workflows::payout::memory::current::Payment;
use cdk_rsx::Principal;
use cdk_rsx_store::{Access, Detached, Result, Scope};
use memory::current as Mem;

const FUNDS: u64 = 100;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Book;

pub(crate) fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, Mem::Data::empty())
}

impl Mem::Data {
    fn empty() -> Self {
        Self {
            configured: false,
            is_vault: false,
            withhold_ack: false,
            peer: Principal::anonymous(),
            execution: 0,
            order: 0,
            available: 0,
            held: 0,
            settled: 0,
            credited: 0,
        }
    }

    fn configure(&mut self, peer: Principal, is_vault: bool, withhold_ack: bool) -> bool {
        if self.configured || peer == Principal::anonymous() || (withhold_ack && !is_vault) {
            return false;
        }
        self.configured = true;
        self.peer = peer;
        self.is_vault = is_vault;
        self.withhold_ack = withhold_ack;
        self.available = if is_vault { 0 } else { FUNDS };
        true
    }

    fn payment(&self, order: u64, amount: u64) -> Option<Payment> {
        (self.configured
            && !self.is_vault
            && self.order == 0
            && order > 0
            && (1..=self.available).contains(&amount))
        .then_some(Payment {
            vault: self.peer,
            order,
            amount,
        })
    }

    fn reserve(&mut self, payment: Payment, execution: u64) {
        assert!(self.payment(payment.order, payment.amount) == Some(payment));
        self.execution = execution;
        self.order = payment.order;
        self.available -= payment.amount;
        self.held = payment.amount;
    }

    fn settle(&mut self, payment: &Payment) {
        assert!(
            self.held > 0
                && self.held == payment.amount
                && self.order == payment.order
                && self.peer == payment.vault
        );
        self.settled = self.held;
        self.held = 0;
    }

    fn credit(&mut self, caller: Principal, order: u64, amount: u64) -> (u64, u64) {
        if !self.is_vault || caller != self.peer || order == 0 || !(1..=FUNDS).contains(&amount) {
            return (0, 0);
        }
        if self.order == 0 {
            self.order = order;
            self.credited = amount;
            // Deliberately simulate a committed payment with an unusable reply.
            if self.withhold_ack {
                return (0, 0);
            }
        }
        if (self.order, self.credited) == (order, amount) {
            (order, amount)
        } else {
            (0, 0)
        }
    }
}

impl<A: Access> View<'_, A> {
    pub(crate) fn balances(&self) -> Result<(u64, u64, u64, u64, u64)> {
        let d = self.memory.read()?;
        Ok((d.order, d.available, d.held, d.settled, d.credited))
    }

    pub(crate) fn execution(&self) -> Result<Option<u64>> {
        let d = self.memory.read()?;
        Ok((d.order != 0 && !d.is_vault).then_some(d.execution))
    }

    pub(crate) fn receipt(&self, caller: Principal) -> Result<(u64, u64)> {
        let d = self.memory.read()?;
        Ok(if d.is_vault && caller == d.peer {
            (d.order, d.credited)
        } else {
            (0, 0)
        })
    }

    pub(crate) fn payment(&self, order: u64, amount: u64) -> Result<Option<Payment>> {
        Ok(self.memory.read()?.payment(order, amount))
    }
}

impl View<'_, Scope<'_>> {
    pub(crate) fn configure(
        &self,
        peer: Principal,
        is_vault: bool,
        withhold_ack: bool,
    ) -> Result<bool> {
        Ok(self.memory.write()?.configure(peer, is_vault, withhold_ack))
    }

    pub(crate) fn reserve(&self, payment: Payment, execution: u64) -> Result<()> {
        self.memory.write()?.reserve(payment, execution);
        Ok(())
    }

    pub(crate) fn settle(&self, payment: &Payment) -> Result<()> {
        self.memory.write()?.settle(payment);
        Ok(())
    }

    pub(crate) fn credit(&self, caller: Principal, order: u64, amount: u64) -> Result<(u64, u64)> {
        Ok(self.memory.write()?.credit(caller, order, amount))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_order_once_for_every_valid_amount() {
        let desk = Principal::from_slice(&[1]);
        let vault = Principal::from_slice(&[2]);
        for amount in 1..=FUNDS {
            let mut payer = Mem::Data::empty();
            let mut receiver = Mem::Data::empty();
            assert!(payer.configure(vault, false, false));
            assert!(receiver.configure(desk, true, true));
            let payment = payer.payment(7, amount).unwrap();
            payer.reserve(payment, 1);
            assert!(payer.payment(7, amount).is_none());
            assert_eq!(receiver.credit(vault, 7, amount), (0, 0));
            assert_eq!(receiver.credited, 0);
            assert_eq!(receiver.credit(desk, 7, amount), (0, 0));
            assert_eq!(receiver.credited, amount);
            assert_eq!(payer.available + payer.held, FUNDS);
            assert_eq!(receiver.credit(desk, 7, amount), (7, amount));
            assert_eq!(receiver.credit(desk, 7, amount + 1), (0, 0));
            assert_eq!(receiver.credit(desk, 8, amount), (0, 0));
            assert_eq!(receiver.credited, amount);
            payer.settle(&payment);
            assert_eq!((payer.held, payer.settled), (0, receiver.credited));
            assert_eq!(payer.available + payer.settled, FUNDS);
            assert!(payer.payment(8, 1).is_none());
        }
    }
}
