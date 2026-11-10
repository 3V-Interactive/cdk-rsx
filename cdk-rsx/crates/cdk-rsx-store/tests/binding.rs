//! Ordinary service projection and ownership through Store's public interface.
use cdk_rsx_store::binding::Memory;
use cdk_rsx_store::*;

struct Root;
struct Counter;
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const COUNTER: MemoryKey<Counter> = unsafe { MemoryKey::new() };
module_children! { struct Kids { counters: ChildMap<u64, Counter> } }
// Symbolic tags isolate view semantics. The actual Wasm fixture owns physical
// ABI certification; these tests make no upgrade-layout claim.
unsafe impl ModuleMemory for Root {
    type Data = u64;
    type Children = Kids;
    const CONTRACT: [u8; 32] = [1; 32];
    fn physical_contract() -> [u8; 32] {
        [11; 32]
    }
}
unsafe impl ModuleMemory for Counter {
    type Data = u64;
    type Children = ();
    const CONTRACT: [u8; 32] = [2; 32];
    fn physical_contract() -> [u8; 32] {
        [12; 32]
    }
}

fn setup() -> (Actor<Root>, Memory<Root>, Memory<Counter>, Memory<Counter>) {
    let actor = Store::default()
        .install(&ROOT, |scope| {
            let root = scope.create(&ROOT, 7)?;
            for (id, value) in [(1, 10), (2, 20)] {
                let child = scope.create(&COUNTER, value)?;
                root.reference()
                    .children(scope, &ROOT)?
                    .counters
                    .attach(scope, id, child)?;
            }
            Ok(root)
        })
        .unwrap();
    let (first, second) = actor
        .read(|scope, root| {
            let kids = root.children(scope, &ROOT)?;
            Ok((
                kids.counters.reference(scope, &1)?.unwrap(),
                kids.counters.reference(scope, &2)?.unwrap(),
            ))
        })
        .unwrap();
    let memory = Memory::bind(actor.root(), &ROOT);
    (
        actor,
        memory,
        Memory::bind(first, &COUNTER),
        Memory::bind(second, &COUNTER),
    )
}

#[test]
fn projected_services_update_two_modules_in_one_existing_frame() {
    let (actor, root, first, second) = setup();
    actor
        .with(|scope, _| {
            let root = root.view(scope);
            let first = root.project(&first);
            let second = first.project(&second);
            let mut a = first.write()?;
            let mut b = second.write()?;
            *a -= 3;
            *b += 3;
            assert_eq!(*root.read()?, 7);
            // No nested Store.with call, and both values can be borrowed together.
            assert_eq!((*a, *b), (7, 23));
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            let root = root.view(scope);
            assert_eq!(*root.project(&first).read()?, 7);
            assert_eq!(*root.project(&second).read()?, 23);
            Ok(())
        })
        .unwrap();
}

#[test]
fn moving_then_retiring_an_owner_does_not_let_service_binding_pin_it() {
    let (actor, root, first, _) = setup();
    actor
        .with(|scope, _| {
            let root = root.view(scope);
            let kids = root.children()?;
            let detached = kids.counters.take(root.scope(), &1)?.unwrap();
            assert_eq!(*root.project(&first).read()?, 10);
            kids.counters.attach(root.scope(), 3, detached)?;
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            let root = root.view(scope);
            let kids = root.children()?;
            assert_eq!(*root.project(&first).read()?, 10);
            let _detached = kids.counters.take(root.scope(), &3)?.unwrap();
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            assert!(matches!(first.view(scope).read(), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
}

#[test]
fn copies_share_the_native_borrow_guard_without_new_storage_bookkeeping() {
    let (actor, _, first, _) = setup();
    actor
        .with(|scope, _| {
            let view = first.view(scope);
            let copy = view;
            let _guard = view.write()?;
            assert!(matches!(copy.read(), Err(Error::Borrowed)));
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            assert_eq!(*first.view(scope).read()?, 10);
            Ok(())
        })
        .unwrap();
}

#[test]
fn projected_read_only_services_share_aliases_and_finish_before_writes() {
    let (actor, root, first, _) = setup();
    actor
        .read(|scope, _| {
            let root = root.view(scope);
            let view = root.project(&first);
            let alias = view;
            let a = view.read()?;
            let b = alias.read()?;
            assert_eq!((*a, *b), (10, 10));
            assert_eq!(actor.with(|_, _| Ok(())), Err(Error::ActiveScope));
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            *first.view(scope).write()? += 1;
            Ok(())
        })
        .unwrap();
}

#[test]
fn child_key_snapshot_is_ordered_owned_and_cannot_pin_attachments() {
    let (actor, root, first, _) = setup();
    let mut keys = actor
        .read(|scope, _| root.view(scope).children()?.counters.keys())
        .unwrap();
    assert_eq!(keys, [1, 2]);
    keys.push(9);
    actor
        .with(|scope, _| {
            let view = root.view(scope);
            let kids = view.children()?;
            assert_eq!(kids.counters.keys()?, [1, 2]);
            let _detached = kids.counters.take(view.scope(), &1)?.unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(keys, [1, 2, 9]);
    actor
        .read(|scope, _| {
            assert_eq!(root.view(scope).children()?.counters.keys()?, [2]);
            assert!(matches!(first.view(scope).read(), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
}
