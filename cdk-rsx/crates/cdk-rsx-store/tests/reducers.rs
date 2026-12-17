//! A single unlogged action spanning private Nyxus and Hylix records.
use cdk_rsx_engine_hylix::Arena;
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::{
    Access, Actor, Error, Result, Store,
    binding::Memory,
    hylix,
    reducer::{Commit, Local, Prepare, dispatch, pure},
};
use std::cell::RefCell;

#[cdk_rsx_store::memory(owner = crate, data = u64, key = FIRST)]
struct First;
#[cdk_rsx_store::memory(owner = crate, data = u64, hylix, key = LAST)]
struct Last;
cdk_rsx_store::module_memory! {
    owner = crate, data = u64, dependencies = [];
    struct Root;
    struct Children { first: First, last: Last }
}

struct Owners {
    actor: Actor<Root>,
    parent: Memory<Root>,
    first: Memory<First>,
    last: hylix::binding::Memory<Last>,
}

impl Owners {
    fn new() -> Result<Self> {
        let arena = Arena::format(VecMemory::new(), [17; 32]).unwrap();
        let actor = Store::default().with_hylix(arena)?.install(&KEY, |s| {
            let root = s.create(&KEY, 9)?;
            let kids = root.reference().children(s, &KEY)?;
            kids.first.attach(s, s.create(&FIRST, 6)?)?;
            kids.last.attach(s, hylix::create(s, &LAST, 3)?)?;
            Ok(root)
        })?;
        let (first, last) = actor.read(|s, root| {
            let kids = root.children(s, &KEY)?;
            Ok((
                kids.first.reference(s)?.unwrap(),
                kids.last.reference(s)?.unwrap(),
            ))
        })?;
        Ok(Self {
            parent: Memory::bind(actor.root(), &KEY),
            first: Memory::bind(first, &FIRST),
            last: hylix::binding::Memory::bind(last, &LAST),
            actor,
        })
    }

    fn values(&self, s: &impl Access) -> Result<[u64; 3]> {
        Ok([
            *self.parent.view(s).read()?,
            *self.first.view(s).read()?,
            *self.last.view(s).read()?,
        ])
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Insufficient(u64);

fn decide(value: &u64, amount: &u64) -> std::result::Result<u64, Insufficient> {
    value.checked_sub(*amount).ok_or(Insufficient(*value))
}

fn apply(value: &mut u64, next: u64) {
    *value = next;
}

#[test]
fn read_scope_can_prepare_a_nested_tree_and_drop_it() -> Result<()> {
    let owners = Owners::new()?;
    owners.actor.read(|s, _| {
        let children = (
            pure(owners.first.view(s), decide, apply),
            pure(owners.last.view(s), decide, apply),
        );
        let tree = (pure(owners.parent.view(s), decide, apply), &children);
        assert!(matches!(tree.prepare(&4)?, Err(Insufficient(3))));
        let plan = tree.prepare(&2)?.unwrap();
        assert_eq!(owners.values(s)?, [9, 6, 3]);
        drop(plan);
        Ok(())
    })?;
    owners.actor.read(|s, _| {
        assert_eq!(owners.values(s)?, [9, 6, 3]);
        Ok(())
    })
}

#[test]
fn refusal_precedes_later_borrow_error_and_both_release_earlier_loans() -> Result<()> {
    let owners = Owners::new()?;
    owners.actor.with(|s, _| {
        let parent = owners.parent.view(s);
        let first = owners.first.view(s);
        let last = owners.last.view(s);
        let children = (pure(first, decide, apply), pure(last, decide, apply));
        let tree = (pure(parent, decide, apply), &children);
        let writer = last.write()?;
        assert_eq!(dispatch(&10, &tree)?, Err(Insufficient(9)));
        assert_eq!(dispatch(&7, &tree)?, Err(Insufficient(6)));
        assert_eq!(dispatch(&2, &tree), Err(Error::Borrowed));
        drop(writer);
        assert_eq!(owners.values(s)?, [9, 6, 3]);
        assert!(parent.write().is_ok() && first.write().is_ok());
        assert_eq!(dispatch(&4, &tree)?, Err(Insufficient(3)));
        assert_eq!(owners.values(s)?, [9, 6, 3]);
        dispatch(&2, &tree)?.unwrap();
        Ok(())
    })?;
    owners.actor.read(|s, _| {
        assert_eq!(owners.values(s)?, [7, 4, 1]);
        Ok(())
    })
}

// Instrument the calls around real leaf reducers. Neither domain function
// has access to the trace or the other owners.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Preparing(u8),
    Applied(u8),
}
struct Trace<'a, R>(u8, &'a RefCell<Vec<Step>>, R);

impl<R: Prepare<u64>> Prepare<u64> for Trace<'_, R> {
    type Error = R::Error;
    type Plan = R::Plan;
    fn prepare(&self, amount: &u64) -> Result<std::result::Result<Self::Plan, Self::Error>> {
        self.1.borrow_mut().push(Step::Preparing(self.0));
        self.2.prepare(amount)
    }
}
impl<R: Commit<u64>> Commit<u64> for Trace<'_, R> {
    fn commit(&self, plan: Self::Plan, authority: &Local) -> Result<()> {
        self.2.commit(plan, authority)?;
        self.1.borrow_mut().push(Step::Applied(self.0));
        Ok(())
    }
}

#[test]
fn late_write_failure_traps_after_ordered_application() {
    use Step::*;
    let events = RefCell::new(Vec::new());
    // Discard the failed native instance. Only the external call trace
    // survives the panic. Actual rollback is an IC execution property.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let owners = Owners::new()?;
        owners.actor.with(|s, _| {
            let last = owners.last.view(s);
            let _reader = last.read()?;
            let tree = (
                Trace(0, &events, pure(owners.parent.view(s), decide, apply)),
                (
                    Trace(1, &events, pure(owners.first.view(s), decide, apply)),
                    Trace(2, &events, pure(last, decide, apply)),
                ),
            );
            assert_eq!(dispatch(&10, &tree)?, Err(Insufficient(9)));
            assert_eq!(events.take(), [Preparing(0)]);
            assert_eq!(dispatch(&7, &tree)?, Err(Insufficient(6)));
            assert_eq!(events.take(), [Preparing(0), Preparing(1)]);
            dispatch(&1, &tree)
        })
    }));
    let panic = result.expect_err("an ordinary error would leave partial writes");
    assert_eq!(
        panic.downcast_ref::<String>().unwrap(),
        "Store invariant: Borrowed"
    );
    assert_eq!(
        events.into_inner(),
        [
            Preparing(0),
            Preparing(1),
            Preparing(2),
            Applied(0),
            Applied(1)
        ]
    );
}
