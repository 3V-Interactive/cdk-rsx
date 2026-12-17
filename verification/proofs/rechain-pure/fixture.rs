//! Independent writable bindings with ordinary Rust runtime borrow checking.
//! Store scope accounting, persistent data and Rechain history are outside this fixture.
extern crate self as cdk_rsx_reactor;
extern crate self as cdk_rsx_store;

use std::cell::{Ref, RefCell, RefMut};
use std::marker::PhantomData;

pub mod reducer;
mod history;
use history::{CommitToken, recorded};
use reducer::{Commit, Prepare, dispatch, pure};

#[derive(Debug)]
pub enum Error {
    Corrupt(&'static str),
    Borrowed,
}

pub type Result<T> = core::result::Result<T, Error>;
fn fatal(_: Error) -> ! {
    panic!("unexpected local commit failure")
}
pub trait Chain {
    const ID: u8;
    type Action;
}
pub trait Access {}
pub struct Scope<'s>(PhantomData<&'s ()>);
impl Access for Scope<'_> {}
pub trait ModuleMemory {
    type Data;
}
pub type Data<'a, T> = Ref<'a, T>;

pub mod binding {
    use super::*;
    pub mod transition;

    pub struct MemoryView<'a, A: Access, M: ModuleMemory>(
        pub &'a RefCell<M::Data>,
        pub PhantomData<A>,
    );
    impl<A: Access, M: ModuleMemory> Copy for MemoryView<'_, A, M> {}
    impl<A: Access, M: ModuleMemory> Clone for MemoryView<'_, A, M> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'a, A: Access, M: ModuleMemory> MemoryView<'a, A, M> {
        pub fn read(&self) -> Result<Data<'a, M::Data>> {
            self.0.try_borrow().map_err(|_| Error::Borrowed)
        }
    }
    impl<'a, M: ModuleMemory> MemoryView<'a, Scope<'_>, M> {
        pub fn write(&self) -> Result<RefMut<'a, M::Data>> {
            self.0.try_borrow_mut().map_err(|_| Error::Borrowed)
        }
    }
}

type Row = (u8, u8, u8);
struct Table;
impl ModuleMemory for Table {
    type Data = Row;
}
fn view<'a>(row: &'a RefCell<Row>) -> binding::MemoryView<'a, Scope<'a>, Table> {
    binding::MemoryView(row, PhantomData)
}

struct Tx {
    authorized: bool,
    amount: u8,
}

struct Transfers;
impl Chain for Transfers {
    type Action = Tx;
    const ID: u8 = 7;
}

// An owned, deliberately non-Copy plan carries only the affected fields.
struct Transfer {
    debit: u8,
    credit: u8,
}

fn decide(row: &Row, tx: &Tx) -> core::result::Result<Transfer, u8> {
    if !tx.authorized {
        return Err(1);
    }
    if tx.amount == 0 {
        return Err(2);
    }
    Ok(Transfer {
        debit: row.0.checked_sub(tx.amount).ok_or(3)?,
        credit: row.2.checked_add(tx.amount).ok_or(4)?,
    })
}

fn apply(row: &mut Row, plan: Transfer) {
    row.0 = plan.debit;
    row.2 = plan.credit;
}

// Receiving a plan must not let a wrapper substitute its own write function.
fn wrong_apply(row: &mut Row, _: Transfer) {
    row.1 ^= 1;
}

// Both entry points use the same parent and two child reducers.
fn tree<'a>(
    parent: &'a RefCell<Row>,
    first: &'a RefCell<Row>,
    last: &'a RefCell<Row>,
) -> impl Commit<Tx, Error = u8> + 'a {
    (
        pure(view(parent), decide, apply),
        (pure(view(first), decide, apply), pure(view(last), decide, apply)),
    )
}
