use cdk_rsx_store::{Error, MemoryContract, Persistent, Result, Store, VecMemory, module::Module};
use tracing_arena_experiment::durable::{
    ArenaHandle, CAPACITY, Frame, Handle, Links, LocalId, Node, Snapshot,
};

#[derive(Persistent)]
struct State {
    arena: ArenaHandle,
    other: Option<ArenaHandle>,
}
impl MemoryContract for State {
    const VERSION: u32 = 1;
}
fn fresh() -> Result<(Store<VecMemory>, Module<State>)> {
    let mut store = Store::format(VecMemory::new())?;
    let root = Module::create(&mut store, |w| {
        Ok(State {
            arena: ArenaHandle::new(w)?,
            other: None,
        })
    })?;
    Ok((store, root))
}
fn command<R>(
    store: &mut Store<VecMemory>,
    root: Module<State>,
    run: impl for<'a> FnOnce(&mut Frame<'a>) -> Result<R>,
) -> Result<R> {
    root.update(store, |w, r| r.arena.command(w, run))
}
fn start(store: &mut Store<VecMemory>, root: Module<State>) -> Result<()> {
    root.update(store, |w, r| r.arena.start_cycle(w))
}
fn step(store: &mut Store<VecMemory>, root: Module<State>, budget: usize) -> Result<usize> {
    root.update(store, |w, r| r.arena.collect(w, budget))
}
fn snapshot(store: &Store<VecMemory>, root: Module<State>) -> Result<Snapshot> {
    root.read(store, |r, s| s.arena.read(r, |a| Ok(a.snapshot())))
}
fn drain(store: &mut Store<VecMemory>, root: Module<State>, reopen_every_step: bool) -> Result<()> {
    if snapshot(store, root)?.idle() {
        start(store, root)?;
    }
    let mut steps = 0;
    while !snapshot(store, root)?.idle() {
        assert!(step(store, root, 1)? <= 1);
        if reopen_every_step {
            // Move the backing out, ending the old Store's exclusive authority.
            // No Rc-backed alias to it is used for the new Store.
            let replacement = Store::format(VecMemory::new())?;
            let old = core::mem::replace(store, replacement);
            *store = Store::open(old.into_memory())?;
        }
        steps += 1;
        assert!(steps < 20_000);
    }
    Ok(())
}
// SAFETY: only checked same-arena links are passed by these trusted tests.
fn node(f: &mut Frame<'_>, value: u64, left: LocalId, right: LocalId) -> Result<Handle<Node>> {
    unsafe { f.allocate(Node { value, left, right }) }
}

#[test]
fn saved_alias_cycle_and_generation_survive_reopen_then_fully_drain() -> Result<()> {
    let (mut store, root) = fresh()?;
    let (saved, a, b, shared) = command(&mut store, root, |f| {
        let shared = f.allocate_word(41)?;
        let shared_id = f.link(shared)?;
        let a = node(f, 1, LocalId::NULL, shared_id)?;
        let b = node(f, 2, f.link(a)?, shared_id)?;
        let bid = f.link(b)?;
        unsafe { f.edit(a, |n| n.left = bid) }?;
        Ok((f.add_root(a)?, a, b, shared))
    })?;
    drain(&mut store, root, true)?;
    assert_eq!(snapshot(&store, root)?.live, 3);
    root.read(&store, |r, s| {
        s.arena.read(r, |a| {
            assert_eq!(a.with(shared, |v| v.0)?, 41);
            Ok(())
        })
    })?;
    command(&mut store, root, |f| f.set_root(saved, None))?;
    drain(&mut store, root, true)?;
    let after = snapshot(&store, root)?;
    assert_eq!(after.live, 0);
    assert_eq!(after.allocations, after.freed);
    let replacement = command(&mut store, root, |f| f.allocate_word(99))?;
    root.read(&store, |r, s| {
        s.arena.read(r, |read| {
            assert_eq!(read.with(a, |_| ()), Err(Error::StaleHandle));
            assert_eq!(read.with(b, |_| ()), Err(Error::StaleHandle));
            assert_eq!(read.with(shared, |_| ()), Err(Error::StaleHandle));
            assert_eq!(read.with(replacement, |v| v.0)?, 99);
            Ok(())
        })
    })?;
    Ok(())
}

#[test]
fn saved_grey_prefix_dirty_bit_and_cursor_resume_without_root_restart() -> Result<()> {
    let (mut store, root) = fresh()?;
    let (head, target, target_id) = command(&mut store, root, |f| {
        let head = node(f, 1, LocalId::NULL, LocalId::NULL)?;
        let target = f.allocate_word(77)?;
        f.add_root(head)?;
        Ok((head, target, f.link(target)?))
    })?;
    start(&mut store, root)?;
    while snapshot(&store, root)?.references == 0 {
        step(&mut store, root, 1)?;
    }
    let before = snapshot(&store, root)?;
    assert!(before.active);
    assert_eq!(before.active_cursor, 1);
    command(&mut store, root, |f| unsafe {
        f.edit(head, |n| n.left = target_id)
    })?;
    let before_reopen = snapshot(&store, root)?;
    store = Store::open(store.into_memory())?;
    assert_eq!(snapshot(&store, root)?, before_reopen);
    drain(&mut store, root, true)?;
    assert!(snapshot(&store, root)?.rescans > 0);
    root.read(&store, |r, s| {
        s.arena.read(r, |a| {
            assert_eq!(a.with(target, |w| w.0)?, 77);
            Ok(())
        })
    })
}

#[test]
fn saved_nonzero_sweep_cursor_returns_to_mark_on_new_edge() -> Result<()> {
    let (mut store, root) = fresh()?;
    let (head, dead, target, id) = command(&mut store, root, |f| {
        let head = node(f, 0, LocalId::NULL, LocalId::NULL)?;
        let dead = f.allocate_word(1)?;
        let target = f.allocate_word(2)?;
        f.add_root(head)?;
        Ok((head, dead, target, f.link(target)?))
    })?;
    start(&mut store, root)?;
    while snapshot(&store, root)?.sweep_cursor < 1 {
        step(&mut store, root, 1)?;
    }
    let paused = snapshot(&store, root)?;
    assert_eq!(paused.phase, 3);
    store = Store::open(store.into_memory())?;
    assert_eq!(snapshot(&store, root)?, paused);
    command(&mut store, root, |f| unsafe {
        f.edit(head, |n| n.left = id)
    })?;
    step(&mut store, root, 1)?;
    assert_eq!(snapshot(&store, root)?.phase, 2);
    assert_eq!(snapshot(&store, root)?.sweep_cursor, paused.sweep_cursor);
    drain(&mut store, root, true)?;
    root.read(&store, |r, s| {
        s.arena.read(r, |a| {
            assert_eq!(a.with(target, |w| w.0)?, 2);
            assert_eq!(a.with(dead, |_| ()), Err(Error::StaleHandle));
            Ok(())
        })
    })
}

#[test]
fn both_persistent_rings_hold_every_birth_without_dropping_work() -> Result<()> {
    let (mut store, root) = fresh()?;
    start(&mut store, root)?;
    let saved = command(&mut store, root, |f| {
        let first = f.allocate_word(0)?;
        let saved = f.add_root(first)?;
        for n in 1..CAPACITY {
            f.allocate_word(n as u64)?;
        }
        assert_eq!(f.snapshot().dirty, CAPACITY as u64);
        Ok(saved)
    })?;
    for _ in 0..CAPACITY {
        step(&mut store, root, 1)?;
    }
    let at_capacity = snapshot(&store, root)?;
    assert_eq!(at_capacity.dirty, 0);
    assert_eq!(at_capacity.grey, CAPACITY as u64);
    store = Store::open(store.into_memory())?;
    assert_eq!(snapshot(&store, root)?, at_capacity);
    drain(&mut store, root, false)?;
    assert_eq!(
        snapshot(&store, root)?.live,
        CAPACITY as u64,
        "all active-cycle births float once"
    );
    drain(&mut store, root, false)?;
    assert_eq!(snapshot(&store, root)?.live, 1);
    command(&mut store, root, |f| f.set_root(saved, None))?;
    drain(&mut store, root, false)?;
    assert_eq!(snapshot(&store, root)?.live, 0);
    Ok(())
}

#[test]
fn readonly_queries_leave_full_image_unchanged_and_foreign_handles_fail() -> Result<()> {
    let (mut store, root) = fresh()?;
    let first = command(&mut store, root, |f| f.allocate_word(11))?;
    let foreign = root.update(&mut store, |w, r| {
        let other = ArenaHandle::new(w)?;
        let foreign = other.command(w, |f| f.allocate_word(22))?;
        r.other = Some(other);
        Ok(foreign)
    })?;
    // Equal private words are possible in distinct arenas; only the qualified
    // boundary handle admits namespace. Raw local resolve is explicitly unsafe.
    let digest = |store: &Store<VecMemory>| {
        root.read(store, |r, s| s.arena.read(r, |a| Ok(a.audit_digest())))
    };
    let before = digest(&store)?;
    for _ in 0..3 {
        root.read(&store, |r, s| {
            s.arena.read(r, |a| {
                assert_eq!(a.with(first, |w| w.0)?, 11);
                assert_eq!(a.with(foreign, |_| ()), Err(Error::WrongOwner));
                Ok(())
            })
        })?;
    }
    assert_eq!(digest(&store)?, before);
    Ok(())
}

#[test]
fn actual_link_array_and_leaf_blob_have_distinct_trace_costs() -> Result<()> {
    let (mut store, root) = fresh()?;
    let (array_root, blob_root) = command(&mut store, root, |f| {
        let child = f.allocate_word(91)?;
        let id = f.link(child)?;
        let links = unsafe { f.allocate(Links([id; 64])) }?;
        let blob = f.allocate_blob(&[0xa5; 512])?;
        Ok((f.add_root(links)?, f.add_root(blob)?))
    })?;
    drain(&mut store, root, true)?;
    assert_eq!(snapshot(&store, root)?.references, 64);
    assert_eq!(snapshot(&store, root)?.live, 3);
    command(&mut store, root, |f| {
        f.set_root(array_root, None)?;
        f.set_root(blob_root, None)
    })?;
    drain(&mut store, root, true)?;
    assert_eq!(snapshot(&store, root)?.live, 0);
    Ok(())
}
