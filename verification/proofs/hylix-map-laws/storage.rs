// Supplied successful frame. The construction of live blocks, stable storage
// implementation and actual loan accounting are separate obligations.
use core::{
    cell::RefCell,
    cmp::Ordering,
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

#[derive(Debug)]
pub enum Error {
    Bounds,
    Corrupt(&'static str),
}
type Result<T> = core::result::Result<T, Error>;
pub trait Codec: Sized {
    const __CODEC_POLICY: [u8; 32];
    const SIZE: usize;
    fn encode(&self, out: &mut [u8]);
    fn decode(bytes: &[u8]) -> Result<Self>;
}
const CODEC_POLICY: [u8; 32] = [0; 32];
pub unsafe trait HylixValue: Codec {
    fn retire(self, storage: &mut dyn Storage) -> Result<()>;
}

struct ContextLoan;
impl ContextLoan {
    fn new() -> Result<Self> {
        Ok(Self)
    }
    fn check(&self) -> Result<()> {
        Ok(())
    }
}
mod shared {
    pub enum CellLoan {}
    impl CellLoan {
        pub fn check(&self) -> super::Result<()> {
            match *self {}
        }
    }
}

pub trait Storage {
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visitor: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()>;
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()>;
}

const ROOT: Block = Block {
    offset: 1024,
    generation: 1,
};
const LEFT: Block = Block {
    offset: 3072,
    generation: 2,
};
const RIGHT: Block = Block {
    offset: 5120,
    generation: 3,
};
const SPACE: usize = 1016;

fn with_storage_read<R>(run: impl FnOnce(&dyn Storage) -> Result<R>) -> Result<R> {
    IMAGE.with_borrow(|image| run(image))
}
fn with_storage<R>(run: impl FnOnce(&mut dyn Storage) -> Result<R>) -> Result<R> {
    IMAGE.with_borrow_mut(|image| run(image))
}

type Book = Map<u64, u64>;

fn edit(map: &mut Book, key: u64, value: u64) -> Option<u64> {
    map.get_mut(&key).map(|mut slot| {
        let old = *slot;
        *slot = value;
        old
    })
}
