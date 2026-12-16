//! Two writable bindings with ordinary Rust runtime borrow checking.
//! Store scope accounting, persistent data and dispatch are outside this fixture.
extern crate self as cdk_rsx_reactor;
extern crate self as cdk_rsx_store;

use std::cell::{Ref, RefCell, RefMut};
use std::marker::PhantomData;

mod reducer;
use reducer::{Commit, CommitToken, Prepare, Skip, Value, pure};

#[derive(Debug)]
pub enum Error {
    Corrupt(&'static str),
    Borrowed,
}

pub type Result<T> = core::result::Result<T, Error>;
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
type Balances = (u8, (), u8);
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

fn select(tx: &Tx) -> core::result::Result<(Value, Skip, Value), u8> {
    if tx.authorized {
        Ok((Value, Skip, Value))
    } else {
        Err(1)
    }
}

fn reduce((from, (), to): Balances, tx: &Tx) -> core::result::Result<Balances, u8> {
    if tx.amount == 0 {
        return Err(2);
    }
    Ok((from.checked_sub(tx.amount).ok_or(3)?, (), to.checked_add(tx.amount).ok_or(4)?))
}
