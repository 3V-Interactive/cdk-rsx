//! Application preflight followed by indexed and raw writes in one IC execution.
pub mod memory;
use cdk_rsx_ashroot::{Database, Result, backend::Resources};
use cdk_rsx_collections::hylix::ownership;
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope};
use memory::current::{self as Mem, Account, Accounts, Payment, Payments};

pub struct Wallet {
    raw: ModuleRef<Mem::Memory>,
    db: Database<Mem::Tables>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Rejection {
    InvalidTransfer,
    MissingAccount,
    InsufficientFunds,
    Overflow,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Transfer {
    Applied(u64),
    Rejected(Rejection),
}

pub fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Mem::Memory>> {
    let wallet = scope.create(
        &Mem::KEY,
        Mem::Data {
            next_payment: 1,
            transferred: 0,
        },
    )?;
    wallet
        .reference()
        .children(scope, &Mem::KEY)?
        .tables
        .attach(
            scope,
            Database::<Mem::Tables>::create(scope, &Resources::default())?,
        )?;
    Ok(wallet)
}
impl Wallet {
    pub fn bind(access: &impl Access, raw: ModuleRef<Mem::Memory>) -> Result<Self> {
        let tables = raw
            .children(access, &Mem::KEY)?
            .tables
            .reference(access)?
            .ok_or(cdk_rsx_ashroot::Error::Corrupt)?;
        Ok(Self {
            raw,
            db: Database::bind(access, tables, Resources::default())?,
        })
    }
    pub fn add_account(&self, scope: &Scope<'_>, id: u64, balance: u64) -> Result<()> {
        ownership::scope(|owners| {
            self.db
                .insert::<Accounts>(scope, id, Account { balance }.into_stable(owners))
        })
    }
    pub fn balance(&self, access: &impl Access, id: u64) -> Result<Option<u64>> {
        self.db
            .with_row::<Accounts, _>(access, id, |row| row.map(|r| r.balance))
    }
    pub fn summary(&self, access: &impl Access) -> Result<(u64, u64, usize)> {
        let raw = self.raw.read(access, &Mem::KEY)?;
        let payments = self
            .db
            .read::<Payments, _>(access, |table| Ok(table.len()))?;
        Ok((raw.next_payment, raw.transferred, payments))
    }
    pub fn transfer(&self, scope: &Scope<'_>, from: u64, to: u64, amount: u64) -> Result<Transfer> {
        use Rejection::*;
        let reject = |reason| Ok(Transfer::Rejected(reason));
        // Expected business refusals happen before any writes.
        if from == to || amount == 0 {
            return reject(InvalidTransfer);
        }
        let Some(sender) = self.balance(scope, from)? else {
            return reject(MissingAccount);
        };
        let Some(receiver) = self.balance(scope, to)? else {
            return reject(MissingAccount);
        };
        let Some(sender) = sender.checked_sub(amount) else {
            return reject(InsufficientFunds);
        };
        let Some(receiver) = receiver.checked_add(amount) else {
            return reject(Overflow);
        };
        let (id, next, total) = {
            let raw = self.raw.read(scope, &Mem::KEY)?;
            let Some(next) = raw.next_payment.checked_add(1) else {
                return reject(Overflow);
            };
            let Some(total) = raw.transferred.checked_add(amount) else {
                return reject(Overflow);
            };
            (raw.next_payment, next, total)
        };
        // Direct writes. Any escaped error traps the whole IC execution; no
        // overlay or savepoint exists, and no scope crosses await.
        let id = self.db.atomic(scope, |db, scope| {
            ownership::scope(|owners| {
                db.replace::<Accounts>(
                    scope,
                    from,
                    Account { balance: sender }.into_stable(owners),
                )?;
                db.replace::<Accounts>(
                    scope,
                    to,
                    Account { balance: receiver }.into_stable(owners),
                )?;
                db.insert::<Payments>(scope, id, Payment { from, to, amount }.into_stable(owners))
            })?;
            let mut raw = self.raw.write(scope, &Mem::KEY)?;
            raw.next_payment = next;
            raw.transferred = total;
            Ok(id)
        });
        Ok(Transfer::Applied(id))
    }
}
