//! Actual engine fixtures shared by the Ashroot targets; no mock backend.
use cdk_rsx_ashroot::{Error, PutOutcome, Result};
use cdk_rsx_engine_hylix::{Arena, Block, Storage};
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::Store;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

pub const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "native-ashroot-fuzz-v1",
    &[
        include_str!("ashroot_support.rs"),
        include_str!("ashroot_mutations.rs"),
        include_str!("ashroot_relations.rs"),
        include_str!("ashroot_migration.rs"),
    ],
);
pub type Ledger = Rc<RefCell<HashMap<Block, u64>>>;
struct Counted {
    arena: Arena<VecMemory>,
    live: Ledger,
}
impl Storage for Counted {
    fn frame_begin(&self, write: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_begin(write)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.frame_discard()
    }
    fn allocate(&mut self, n: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let b = self.arena.allocate(n)?;
        assert!(self.live.borrow_mut().insert(b, n).is_none());
        Ok(b)
    }
    fn deallocate(&mut self, b: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(b)?;
        assert!(self.live.borrow_mut().remove(&b).is_some());
        Ok(())
    }
    fn resize(&mut self, b: Block, n: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let next = self.arena.resize(b, n)?;
        assert!(self.live.borrow_mut().remove(&b).is_some());
        assert!(self.live.borrow_mut().insert(next, n).is_none());
        Ok(next)
    }
    fn len(&self, b: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.arena.len(b)
    }
    fn read(&self, b: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.read(b, at, out)
    }
    fn write(&mut self, b: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.write(b, at, bytes)
    }
}
pub fn stable_store() -> (Store, Ledger) {
    let live = Rc::new(RefCell::new(HashMap::new()));
    let store = Store::default()
        .with_hylix(Counted {
            arena: Arena::format(VecMemory::new(), POLICY).unwrap(),
            live: live.clone(),
        })
        .unwrap();
    (store, live)
}
pub fn mixed_store() -> (
    Store,
    cdk_rsx_ashroot::backend::Resources,
    Ledger,
    cdk_rsx_engine_minima::Root,
) {
    let (store, live) = stable_store();
    let arena = Rc::new(RefCell::new(
        cdk_rsx_engine_minima::Arena::format(VecMemory::new()).unwrap(),
    ));
    let root = arena.borrow().root();
    let resources = cdk_rsx_ashroot::backend::Resources::minima(root.clone(), arena).unwrap();
    (store, resources, live, root)
}
pub fn key(byte: u8) -> u64 {
    if byte == 255 {
        u64::MAX
    } else {
        u64::from(byte % 16)
    }
}
/// Simulate the complete proposal on a disposable copy. The live model is
/// audited immediately afterwards, including when a later row was refused.
pub fn assert_insert_check<R: Copy>(
    rows: &BTreeMap<u64, R>,
    proposed: &[(u64, R)],
    max: usize,
    put: fn(&mut BTreeMap<u64, R>, u8, u64, R) -> Result<PutOutcome>,
    actual: Result<()>,
) {
    if proposed.len() > max {
        assert_eq!(actual, Err(Error::Limit));
        return;
    }
    let mut next = rows.clone();
    let expected = proposed
        .iter()
        .try_for_each(|&(id, row)| put(&mut next, 0, id, row).map(|_| ()));
    // Conflicting new unique keys can be found after a later row's failure.
    // Check admission without requiring a global error priority.
    assert_eq!(
        actual.is_ok(),
        expected.is_ok(),
        "preflight {actual:?}, sequential inserts {expected:?}"
    );
    if let Err(error) = actual {
        assert!(matches!(
            error,
            Error::DuplicatePrimary
                | Error::InvalidKey
                | Error::MissingParent { .. }
                | Error::Unique { .. }
        ));
    }
}
pub fn limits(reject: bool) -> cdk_rsx_ashroot::Limits {
    if reject {
        cdk_rsx_ashroot::Limits {
            rows: 0,
            edges: 0,
            bytes: 0,
        }
    } else {
        cdk_rsx_ashroot::Limits::default()
    }
}
