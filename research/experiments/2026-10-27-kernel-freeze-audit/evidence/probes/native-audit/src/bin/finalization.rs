//! Read-only campaign probe for cdk-rsx 931f8c8.
//!
//! Run this file as a campaign binary with cdk-rsx-store,
//! cdk-rsx-engine-hylix and cdk-rsx-platform dependencies. The reviewer did not
//! build or run it; the campaign's sole build owner performs validation.
//!
//! A Storage wrapper reports one ordinary frame_finish error before delegating
//! to Arena. Default Arena's own physical flush failures already trap. This
//! probe tests Store's safe public provider boundary, not a default-Arena fault.
//! The engine README's normative "Mutation failures abort through the provider"
//! rule is the relevant contract nuance: this wrapper follows Storage's Result
//! signature but does not itself impose that stronger abort policy.

use cdk_rsx_engine_hylix::{Arena, Block, Storage};
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::{Actor, Detached, Error, Result, Scope, Store, hylix};
use std::{cell::Cell, rc::Rc};

struct FailFinishOnce {
    arena: Arena<VecMemory>,
    fail_next_finish: Rc<Cell<bool>>,
    discards: Rc<Cell<usize>>,
}

impl Storage for FailFinishOnce {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_begin(writable)
    }

    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        if self.fail_next_finish.replace(false) {
            return Err(cdk_rsx_engine_hylix::Error::InvalidInput(
                "injected finalization failure",
            ));
        }
        self.arena.frame_finish()
    }

    fn frame_discard(&self) {
        self.discards.set(self.discards.get() + 1);
        self.arena.frame_discard();
    }

    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        self.arena.allocate(len)
    }

    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(block)
    }

    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        self.arena.resize(block, len)
    }

    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.arena.len(block)
    }

    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.read(block, at, out)
    }

    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.write(block, at, bytes)
    }
}

mod leaf {
    use super::*;

    #[cdk_rsx_store::memory(owner = crate::leaf, data = u64, hylix)]
    pub struct Memory;

    pub fn create<'s>(scope: &Scope<'s>, value: u64) -> Result<Detached<'s, Memory>> {
        hylix::create(scope, &KEY, value)
    }

    pub fn value(reference: cdk_rsx_store::ModuleRef<Memory>, access: &impl cdk_rsx_store::Access) -> Result<u64> {
        Ok(*hylix::read(reference, access, &KEY)?)
    }
}

mod root {
    use super::*;

    cdk_rsx_store::module_children! {
        pub struct Children {
            child: cdk_rsx_store::ChildSlot<leaf::Memory>,
        }
    }

    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
    pub struct Memory;

    pub fn install(store: &Store) -> Result<Actor<Memory>> {
        store.install(&KEY, |scope| scope.create(&KEY, ()))
    }

    pub fn attach_new(actor: &Actor<Memory>) -> Result<()> {
        actor.with(|scope, root| {
            let child = leaf::create(scope, 42)?;
            root.children(scope, &KEY)?.child.attach(scope, child)?;
            Ok(())
        })
    }

    pub fn child_exists(actor: &Actor<Memory>) -> Result<bool> {
        actor.read(|scope, root| {
            Ok(root.children(scope, &KEY)?.child.reference(scope)?.is_some())
        })
    }

    pub fn child_value(actor: &Actor<Memory>) -> Result<Option<u64>> {
        actor.read(|scope, root| {
            root.children(scope, &KEY)?
                .child
                .reference(scope)?
                .map(|reference| leaf::value(reference, scope))
                .transpose()
        })
    }
}

fn main() {
    let fail_next_finish = Rc::new(Cell::new(false));
    let discards = Rc::new(Cell::new(0));
    let store = Store::default()
        .with_hylix(FailFinishOnce {
            arena: Arena::format(VecMemory::new(), [31; 32]).unwrap(),
            fail_next_finish: Rc::clone(&fail_next_finish),
            discards: Rc::clone(&discards),
        })
        .unwrap();
    let actor = root::install(&store).unwrap();
    let existed_before = root::child_exists(&actor).unwrap();
    let discards_before = discards.get();

    fail_next_finish.set(true);
    let returned = root::attach_new(&actor);
    let discarded_on_failure = discards.get() - discards_before;
    let attachment_after = root::child_exists(&actor);
    let stable_value_after = root::child_value(&actor);

    // Native Rust has no IC rollback. The retained child points at a discarded
    // stable allocation, so ordinary Store destruction would try to retire that
    // invalid record. Leak only this probe's store instead of obscuring its
    // primary observation with an expected destructor panic.
    std::mem::forget(actor);
    std::mem::forget(store);

    println!("existed_before={existed_before}");
    println!("returned={returned:?}");
    println!("discarded_on_failure={discarded_on_failure}");
    println!("attachment_after={attachment_after:?}");
    println!("stable_value_after={stable_value_after:?}");
    assert!(!existed_before);
    assert_eq!(returned, Err(Error::Hylix));
    assert_eq!(discarded_on_failure, 1);
    assert_eq!(attachment_after, Ok(true));
    assert_eq!(stable_value_after, Err(Error::Hylix));
}
