//! Complete actual SDK, actual format/open, actual physical VecMemory ownership.
use cdk_rsx_engine_minima::Arena;
use cdk_rsx_platform::memory::{Memory, MemoryError};
use std::rc::Rc;
mod domain;
use domain::{Domain, Observer};

fn lease_drop_reacquire_and_provider_return() {
    let observer = Rc::new(Observer::default());
    let arena = Arena::format(Domain::new(observer.clone())).unwrap();
    let root = arena.root();
    let mut first = arena.hylix_memory();
    first.grow_to(65_536).unwrap();
    first.write(37, &[0x5a, 0xc3, 0x17]).unwrap();
    assert_eq!(observer.drops.get(), 0);
    drop(first);
    let second = arena.hylix_memory();
    let mut read = [0; 3];
    second.read(37, &mut read).unwrap();
    assert_eq!(read, [0x5a, 0xc3, 0x17]);
    drop(second);
    let provider = match arena.into_memory() { Ok(provider) => provider, Err(_) => panic!("sole provider return") };
    assert_eq!(observer.drops.get(), 0);
    // Actual open rejects a live provider, so success also witnesses lease release.
    let reopened = Arena::open(provider, root).unwrap();
    let view = reopened.hylix_memory();
    view.read(37, &mut read).unwrap();
    assert_eq!(read, [0x5a, 0xc3, 0x17]);
    drop(view);
    drop(reopened);
    assert_eq!(observer.drops.get(), 1);
}

fn live_view_refuses_return_and_remains_usable() {
    let observer = Rc::new(Observer::default());
    let arena = Arena::format(Domain::new(observer.clone())).unwrap();
    let root = arena.root();
    let mut view = arena.hylix_memory();
    view.grow_to(65_536).unwrap();
    view.write(19, &[0x71]).unwrap();
    assert!(matches!(arena.into_memory(), Err(MemoryError::InvalidInput("live shared stable provider"))));
    assert_eq!(observer.drops.get(), 0);
    let mut read = [0];
    view.read(19, &mut read).unwrap();
    assert_eq!(read, [0x71]);
    // A second candidate is an independent image, not another writer to this one.
    let rejected_observer = Rc::new(Observer::default());
    assert!(matches!(Arena::open(Domain::new(rejected_observer.clone()), root),
        Err(MemoryError::InvalidInput("Minima provider already live"))));
    assert_eq!(rejected_observer.reads.get(), 0);
    assert_eq!(rejected_observer.drops.get(), 1);
    assert_eq!(observer.drops.get(), 0);
    drop(view);
    assert_eq!(observer.drops.get(), 1);
}

fn dropping_arena_keeps_last_view_owner() {
    let observer = Rc::new(Observer::default());
    let arena = Arena::format(Domain::new(observer.clone())).unwrap();
    let mut view = arena.hylix_memory();
    view.grow_to(65_536).unwrap();
    drop(arena);
    view.write(13, &[0xa9]).unwrap();
    let mut read = [0];
    view.read(13, &mut read).unwrap();
    assert_eq!(read, [0xa9]);
    assert_eq!(observer.drops.get(), 0);
    drop(view);
    assert_eq!(observer.drops.get(), 1);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("duplicate-view") {
        let arena = Arena::format(Domain::new(Rc::new(Observer::default()))).unwrap();
        let _first = arena.hylix_memory();
        let _second = arena.hylix_memory();
        unreachable!("duplicate virtual lease must not return");
    }
    lease_drop_reacquire_and_provider_return();
    live_view_refuses_return_and_remains_usable();
    dropping_arena_keeps_last_view_owner();
    println!("STABLE_AUTHORITY_NATIVE_OK");
}
