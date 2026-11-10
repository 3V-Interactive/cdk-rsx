//! A consumed conversion traps with its original cause and remains quarantined.
use cdk_rsx_store::{Actor, ChildSlot, Error, MemoryKey, ModuleMemory, Store};
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Before;
struct After;
struct Leaf;
const BEFORE: MemoryKey<Before> = unsafe { MemoryKey::new() };
const AFTER: MemoryKey<After> = unsafe { MemoryKey::new() };
cdk_rsx_store::module_children! { struct Children { required: ChildSlot<Leaf> } }

// These native fixtures isolate callback errors with symbolic contracts. They
// make no physical ABI or cross-version IC admission claim.
unsafe impl ModuleMemory for Before {
    type Data = u64;
    type Children = Children;
    const CONTRACT: [u8; 32] = [1; 32];
    fn physical_contract() -> [u8; 32] {
        [11; 32]
    }
}
unsafe impl ModuleMemory for After {
    type Data = u64;
    type Children = ();
    const CONTRACT: [u8; 32] = [2; 32];
    fn physical_contract() -> [u8; 32] {
        [12; 32]
    }
}
unsafe impl ModuleMemory for Leaf {
    type Data = u64;
    type Children = ();
    const CONTRACT: [u8; 32] = [3; 32];
    fn physical_contract() -> [u8; 32] {
        [13; 32]
    }
}

fn install() -> (Store, Actor<Before>) {
    let store = Store::default();
    let actor = store
        .install(&BEFORE, |scope| scope.create(&BEFORE, 7))
        .unwrap();
    (store, actor)
}
fn message(error: Box<dyn std::any::Any + Send>) -> String {
    if let Some(value) = error.downcast_ref::<String>() {
        value.clone()
    } else if let Some(value) = error.downcast_ref::<&str>() {
        (*value).to_owned()
    } else {
        panic!("unexpected panic payload")
    }
}

#[test]
fn data_callback_retains_specific_rejection_and_does_not_run_children() {
    let (store, actor) = install();
    let failure = catch_unwind(AssertUnwindSafe(|| {
        actor.upgrade(
            &BEFORE,
            &AFTER,
            |_, value| {
                if value != 8 {
                    return Err(Error::WrongContract);
                }
                Ok(value)
            },
            |_, _, _| panic!("children must not run after data rejection"),
        )
    }));
    assert_eq!(
        message(failure.err().expect("conversion must trap")),
        "Store invariant: WrongContract"
    );
    assert!(matches!(store.open(&BEFORE), Err(Error::Poisoned)));
    // Discard the complete failed Store; catching a panic is not rollback.
}

#[test]
fn child_callback_retains_missing_attachment_cause_after_data_conversion() {
    let (store, actor) = install();
    let failure = catch_unwind(AssertUnwindSafe(|| {
        actor.upgrade(
            &BEFORE,
            &AFTER,
            |_, value| Ok(value + 1),
            |upgrade, old, _| {
                let _required = old
                    .required
                    .take(upgrade.scope())?
                    .ok_or(Error::NotInstalled)?;
                Ok(())
            },
        )
    }));
    assert_eq!(
        message(failure.err().expect("conversion must trap")),
        "Store invariant: NotInstalled"
    );
    assert!(matches!(store.open(&AFTER), Err(Error::Poisoned)));
    // This test likewise discards its complete failed Store/provider image.
}
