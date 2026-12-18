//! One live hold per desk. No caller API or Takt scheduler inside these decisions.
pub mod memory;

use crate::workflows::payout::{memory::current::Payment, rules::Receipt};
use cdk_rsx::Principal;
use cdk_rsx_store::{Access, Detached, Result, Scope};
use memory::current as Mem;

const FUNDS: u64 = 100;
const MAX_TTL_NS: u64 = 3_600_000_000_000;
const MISSING: Receipt = (0, 0, 0);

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
            spender: Principal::anonymous(),
            execution: 0,
            order: 0,
            amount: 0,
            expires: 0,
            available: 0,
            held: 0,
            settled: 0,
            credited: 0,
            withdrawn: 0,
        }
    }

    fn configure(
        &mut self,
        peer: Principal,
        is_vault: bool,
        withhold_ack: bool,
        spender: Principal,
    ) -> bool {
        if self.configured
            || peer == Principal::anonymous()
            || (withhold_ack && !is_vault)
            || spender == Principal::anonymous()
            || peer == spender
        {
            return false;
        }
        self.configured = true;
        self.peer = peer;
        self.spender = spender;
        self.is_vault = is_vault;
        self.withhold_ack = withhold_ack;
        self.available = if is_vault { 0 } else { FUNDS };
        true
    }

    fn payment(&self, order: u64, amount: u64, expires: u64, now: u64) -> Option<Payment> {
        (self.configured
            && !self.is_vault
            && self.held == 0
            && order > self.order
            && (1..=self.available).contains(&amount)
            && now < expires
            && expires - now <= MAX_TTL_NS)
            .then_some(Payment {
                vault: self.peer,
                order,
                amount,
                expires,
            })
    }

    fn reserve(&mut self, payment: Payment, execution: u64, now: u64) {
        assert!(self.payment(payment.order, payment.amount, payment.expires, now) == Some(payment));
        self.execution = execution;
        self.order = payment.order;
        self.amount = payment.amount;
        self.expires = payment.expires;
        self.available -= payment.amount;
        self.held = payment.amount;
    }

    // One authorized withdrawal competes with orders for the available balance.
    fn withdraw(&mut self, caller: Principal, amount: u64) -> bool {
        if !self.configured
            || self.is_vault
            || caller != self.spender
            || self.withdrawn != 0
            || !(1..=self.available).contains(&amount)
        {
            return false;
        }
        self.available -= amount;
        self.withdrawn = amount;
        true
    }

    fn settle(&mut self, payment: &Payment) {
        assert!(
            self.held > 0
                && self.held == payment.amount
                && self.order == payment.order
                && self.expires == payment.expires
                && self.peer == payment.vault
        );
        self.settled += self.held;
        self.held = 0;
    }

    fn receipt(&self, caller: Principal) -> Receipt {
        if self.is_vault && caller == self.peer {
            (self.order, self.amount, self.expires)
        } else {
            MISSING
        }
    }

    fn credit(&mut self, caller: Principal, input: Receipt, now: u64) -> Receipt {
        let (order, amount, expires) = input;
        if !self.is_vault || caller != self.peer {
            return MISSING;
        }
        // An exact replay only reads. Expiry prevents a new effect but must
        // never hide evidence of a credit that committed before the deadline.
        if self.receipt(caller) == input {
            return input;
        }
        if order <= self.order
            || !(1..=FUNDS - self.credited).contains(&amount)
            || now >= expires
            || expires - now > MAX_TTL_NS
        {
            return MISSING;
        }
        self.order = order;
        self.amount = amount;
        self.expires = expires;
        self.credited += amount;
        if self.withhold_ack { MISSING } else { input }
    }
}

impl<A: Access> View<'_, A> {
    pub(crate) fn account(&self) -> Result<crate::Account> {
        let d = self.memory.read()?;
        Ok(crate::Account {
            execution: self.execution()?,
            order: d.order,
            amount: d.amount,
            expires: d.expires,
            available: d.available,
            held: d.held,
            settled: d.settled,
            credited: d.credited,
            withdrawn: d.withdrawn,
            blocked: false,
            attempts: 0,
            succeeded: false,
        })
    }

    pub(crate) fn execution(&self) -> Result<Option<u64>> {
        let d = self.memory.read()?;
        Ok((d.order != 0 && !d.is_vault).then_some(d.execution))
    }

    pub(crate) fn receipt(&self, caller: Principal) -> Result<Receipt> {
        Ok(self.memory.read()?.receipt(caller))
    }

    pub(crate) fn payment(
        &self,
        order: u64,
        amount: u64,
        expires: u64,
        now: u64,
    ) -> Result<Option<Payment>> {
        Ok(self.memory.read()?.payment(order, amount, expires, now))
    }
}

impl View<'_, Scope<'_>> {
    pub(crate) fn configure(
        &self,
        peer: Principal,
        is_vault: bool,
        withhold_ack: bool,
        spender: Principal,
    ) -> Result<bool> {
        Ok(self
            .memory
            .write()?
            .configure(peer, is_vault, withhold_ack, spender))
    }

    pub(crate) fn reserve(&self, payment: Payment, execution: u64, now: u64) -> Result<()> {
        self.memory.write()?.reserve(payment, execution, now);
        Ok(())
    }

    pub(crate) fn withdraw(&self, caller: Principal, amount: u64) -> Result<bool> {
        Ok(self.memory.write()?.withdraw(caller, amount))
    }

    pub(crate) fn settle(&self, payment: &Payment) -> Result<()> {
        self.memory.write()?.settle(payment);
        Ok(())
    }

    pub(crate) fn credit(&self, caller: Principal, input: Receipt, now: u64) -> Result<Receipt> {
        Ok(self.memory.write()?.credit(caller, input, now))
    }
}

#[cfg(all(test, settlement_graph))]
mod comparison {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/proof/book.rs"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflows::payout::rules;
    use cdk_rsx_takt::Reply;

    #[test]
    fn expired_first_delivery_leaves_a_hold_without_evidence() {
        let desk = Principal::from_slice(&[1]);
        let vault = Principal::from_slice(&[2]);
        let spender = Principal::from_slice(&[3]);
        let mut payer = Mem::Data::empty();
        let mut receiver = Mem::Data::empty();
        assert!(payer.configure(vault, false, false, spender));
        assert!(receiver.configure(desk, true, false, spender));
        let payment = payer.payment(7, 37, 10, 9).unwrap();
        payer.reserve(payment, 1, 9);
        let reply = receiver.credit(desk, (7, 37, 10), 10);
        assert!(matches!(rules::accept(&payment, (reply,)), Reply::Unknown));
        assert!(matches!(
            rules::accept(&payment, (receiver.receipt(desk),)),
            Reply::Unknown
        ));
        assert_eq!(receiver.credited, 0);
        assert!(payer.payment(8, 1, 20, 11).is_none());
        assert!(payer.withdraw(spender, 63));
        assert_eq!((payer.available, payer.held, payer.settled), (0, 37, 0));
    }

    #[test]
    fn exact_order_once_for_every_valid_amount() {
        let desk = Principal::from_slice(&[1]);
        let vault = Principal::from_slice(&[2]);
        let spender = Principal::from_slice(&[3]);
        for amount in 1..=FUNDS {
            let mut payer = Mem::Data::empty();
            let mut receiver = Mem::Data::empty();
            assert!(payer.configure(vault, false, false, spender));
            assert!(receiver.configure(desk, true, true, spender));
            let expires = 10;
            assert!(payer.payment(7, amount, expires, expires).is_none());
            assert!(payer.payment(7, amount, MAX_TTL_NS + 1, 0).is_none());
            let payment = payer.payment(7, amount, expires, 9).unwrap();
            payer.reserve(payment, 1, 9);
            assert!(payer.payment(8, 1, expires, 9).is_none());
            let exact = (7, amount, expires);
            assert_eq!(receiver.credit(vault, exact, 9), MISSING);
            assert_eq!(receiver.credit(desk, exact, expires), MISSING);
            assert_eq!(receiver.credited, 0);
            assert_eq!(receiver.credit(desk, exact, 9), MISSING);
            assert_eq!(receiver.credited, amount);
            assert!(!payer.withdraw(spender, FUNDS - amount + 1));
            assert!(!payer.withdraw(desk, 1));
            assert_eq!(payer.withdraw(spender, FUNDS - amount), amount < FUNDS);
            assert_eq!(payer.available + payer.held + payer.withdrawn, FUNDS);
            assert_eq!(receiver.credit(desk, exact, expires), exact);
            for wrong in [
                (7, amount + 1, expires),
                (7, amount, expires + 1),
                (6, amount, expires),
            ] {
                assert_eq!(receiver.credit(desk, wrong, 9), MISSING);
                assert!(matches!(rules::accept(&payment, (wrong,)), Reply::Unknown));
            }
            assert_eq!(receiver.credited, amount);
            payer.settle(&payment);
            assert_eq!((payer.held, payer.settled), (0, receiver.credited));
            assert_eq!(payer.withdrawn + payer.settled, FUNDS);
            assert!(payer.payment(8, 1, expires, 9).is_none());
        }
    }
}
