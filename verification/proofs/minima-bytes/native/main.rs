use cdk_rsx_engine_minima::{Arena, Collection, Storage, BLOCK_BYTES, NODE_BYTES, NODES_PER_BLOCK};
use cdk_rsx_platform::memory::Memory;
use std::rc::Rc;
mod domain;
use domain::{Domain, Observer};
fn cleared(observer: &Observer, before: usize, physical: u64) {
    let writes = observer.writes.borrow();
    assert_eq!(writes.len() - before, NODES_PER_BLOCK as usize);
    for (node, &(at, len)) in writes[before..].iter().enumerate() {
        assert_eq!((at, len), (physical * BLOCK_BYTES + node as u64 * NODE_BYTES as u64, NODE_BYTES));
    }
}
// Test-host quarantine: inspect required old frames after the panic, then discard
// the entire failed execution. This neither restores bytes nor reuses the arena.
fn failed_clear_has_no_mapping_and_preserves_existing_live_frames() {
    let observer = Rc::new(Observer::default());
    let mut arena = Arena::format(Domain::new(observer.clone())).unwrap();
    let mut owner = Collection::new(&mut arena).unwrap();
    let old = arena.allocate(owner.identity()).unwrap();
    let neighbor = arena.allocate(owner.identity()).unwrap();
    arena.write(old.borrow(), 0, &vec![0xa5; BLOCK_BYTES as usize]).unwrap();
    arena.write(neighbor.borrow(), 0, &vec![0x71; BLOCK_BYTES as usize]).unwrap();
    let header = arena.with_memory(|memory| memory.snapshot(0, BLOCK_BYTES as usize));
    let neighbor_before = arena.with_memory(|memory| memory.snapshot(neighbor.offset(), BLOCK_BYTES as usize));
    drop(old);
    let before = observer.writes.borrow().len();
    observer.fail_write.set(Some(before + 7));
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        owner.ensure_nodes(&mut arena, NODES_PER_BLOCK)
    }));
    std::panic::set_hook(hook);
    assert!(matches!(outcome, Err(ref payload) if matches!(payload.downcast_ref::<cdk_rsx_platform::memory::MemoryError>(), Some(cdk_rsx_platform::memory::MemoryError::Capacity))));
    assert_eq!(owner.block_count(), 0);
    assert_eq!(observer.writes.borrow().len(), before + 7);
    assert_eq!(arena.with_memory(|memory| memory.snapshot(0, BLOCK_BYTES as usize)), header);
    assert_eq!(arena.with_memory(|memory| memory.snapshot(neighbor.offset(), BLOCK_BYTES as usize)), neighbor_before);
    drop(neighbor); drop(owner); drop(arena);
    assert_eq!(observer.drops.get(), 1);
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("duplicate-view") {
        let arena = Arena::format(Domain::new(Rc::new(Observer::default()))).unwrap();
        let _first = arena.hylix_memory(); let _second = arena.hylix_memory(); unreachable!();
    }
    let observer = Rc::new(Observer::default());
    let mut arena = Arena::format(Domain::new(observer.clone())).unwrap(); let root = arena.root();
    let mut owner = Collection::new(&mut arena).unwrap();
    let old = arena.allocate(owner.identity()).unwrap(); let physical = old.offset() / BLOCK_BYTES;
    let neighbor = arena.allocate(owner.identity()).unwrap();
    arena.write(old.borrow(), 0, &vec![0xa5; BLOCK_BYTES as usize]).unwrap();
    arena.write(neighbor.borrow(), 0, &vec![0x71; BLOCK_BYTES as usize]).unwrap();
    let header = arena.with_memory(|memory| memory.snapshot(0, BLOCK_BYTES as usize));
    drop(old);
    let before = observer.writes.borrow().len(); let grows = observer.grows.get();
    owner.ensure_nodes(&mut arena, NODES_PER_BLOCK).unwrap();
    cleared(&observer, before, physical); assert_eq!(observer.grows.get(), grows);
    let mut read = vec![0xff; BLOCK_BYTES as usize];
    owner.read_at(&arena, 0, &mut read).unwrap(); assert!(read.iter().all(|&byte| byte == 0));
    arena.read(neighbor.borrow(), 0, &mut read).unwrap(); assert!(read.iter().all(|&byte| byte == 0x71));
    assert_eq!(arena.with_memory(|memory| memory.snapshot(0, BLOCK_BYTES as usize)), header);
    owner.write_at(&mut arena, 0, &vec![0xd7; BLOCK_BYTES as usize]).unwrap();
    owner.truncate_nodes(&mut arena, 0).unwrap();
    let mut linear = arena.hylix_memory();
    let before = observer.writes.borrow().len(); let grows = observer.grows.get();
    linear.grow_to(BLOCK_BYTES).unwrap();
    cleared(&observer, before, physical); assert_eq!(observer.grows.get(), grows);
    linear.read(0, &mut read).unwrap(); assert!(read.iter().all(|&byte| byte == 0));
    arena.read(neighbor.borrow(), 0, &mut read).unwrap(); assert!(read.iter().all(|&byte| byte == 0x71));
    assert_eq!(arena.with_memory(|memory| memory.snapshot(0, BLOCK_BYTES as usize)), header);
    assert_eq!(root.allocated_blocks(), 2);
    drop(linear); drop(neighbor); drop(owner); drop(root); drop(arena);
    assert_eq!(observer.drops.get(), 1);
    failed_clear_has_no_mapping_and_preserves_existing_live_frames();
    println!("STABLE_AUTHORITY_NATIVE_OK");
}
