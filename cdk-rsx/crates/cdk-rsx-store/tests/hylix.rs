//! Hylix records share the ordinary opaque module tree and scope authority.
use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage, with_storage};
use cdk_rsx_store::{hylix, *};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Default)]
struct Counts {
    allocated: Cell<usize>,
    freed: Cell<usize>,
    reads: Cell<usize>,
    writes: Cell<usize>,
    read_bytes: Cell<usize>,
    write_bytes: Cell<usize>,
    blocks: RefCell<Vec<(Block, u64)>>,
    released: RefCell<Vec<Block>>,
}
struct Metered {
    arena: Arena<cdk_rsx_platform::memory::VecMemory>,
    counts: Rc<Counts>,
}
impl Storage for Metered {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.frame_discard();
    }

    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let block = self.arena.allocate(len)?;
        self.counts.allocated.set(self.counts.allocated.get() + 1);
        self.counts.blocks.borrow_mut().push((block, len));
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(block)?;
        self.counts.released.borrow_mut().push(block);
        self.counts.freed.set(self.counts.freed.get() + 1);
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        self.arena.resize(block, len)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.counts.reads.set(self.counts.reads.get() + 1);
        self.counts
            .read_bytes
            .set(self.counts.read_bytes.get() + out.len());
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.counts.writes.set(self.counts.writes.get() + 1);
        self.counts
            .write_bytes
            .set(self.counts.write_bytes.get() + bytes.len());
        self.arena.write(block, at, bytes)
    }
}
fn store() -> (Store, Rc<Counts>) {
    let counts = Rc::new(Counts::default());
    let arena = Arena::format(cdk_rsx_platform::memory::VecMemory::new(), [21; 32]).unwrap();
    let store = Store::default()
        .with_hylix(Metered {
            arena,
            counts: counts.clone(),
        })
        .unwrap();
    (store, counts)
}

/// A small independent Hylix carrier proves recursive owner retirement without
/// giving Store any knowledge of concrete Collections types.
struct Bytes(Block);
impl Bytes {
    fn new(bytes: &[u8]) -> Result<Self> {
        with_storage(|storage| {
            let block = storage.allocate(bytes.len() as u64)?;
            storage.write(block, 0, bytes)?;
            Ok(Self(block))
        })
        .map_err(|_| Error::Hylix)
    }
    fn value(&self) -> Result<Vec<u8>> {
        cdk_rsx_engine_hylix::with_storage_read(|storage| {
            let mut value = vec![0; storage.len(self.0)? as usize];
            storage.read(self.0, 0, &mut value)?;
            Ok(value)
        })
        .map_err(|_| Error::Hylix)
    }
}
impl Codec for Bytes {
    const __CODEC_POLICY: [u8; 32] = [0; 32];
    const SIZE: usize = Block::SIZE;
    fn encode(&self, bytes: &mut [u8]) {
        self.0.encode(bytes);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Block::decode(bytes).map(Self)
    }
}
// SAFETY: the carrier owns exactly one byte allocation; decoding/Drop are inert.
unsafe impl HylixValue for Bytes {
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        storage.deallocate(self.0)
    }
}
struct Root1;
struct Root2;
struct Leaf1;
struct Leaf2;
const ROOT1: MemoryKey<Root1> = unsafe { MemoryKey::new() };
const ROOT2: MemoryKey<Root2> = unsafe { MemoryKey::new() };
const LEAF1: MemoryKey<Leaf1> = unsafe { MemoryKey::new() };
const LEAF2: MemoryKey<Leaf2> = unsafe { MemoryKey::new() };
module_children! { struct Kids1 { leaf: ChildSlot<Leaf1> } }
module_children! { struct Kids2 { leaf: ChildSlot<Leaf2> } }
macro_rules! memory {
    ($marker:ty, $data:ty, $children:ty, $tag:expr) => {
        unsafe impl ModuleMemory for $marker {
            type Data = $data;
            type Children = $children;
            const CONTRACT: [u8; 32] = [$tag; 32];
            fn physical_contract() -> [u8; 32] {
                [$tag + 32; 32]
            }
        }
    };
}
memory!(Root1, (), Kids1, 1);
memory!(Root2, (), Kids2, 2);
memory!(Leaf1, hylix::Record<(u64, Bytes)>, (), 3);
memory!(Leaf2, hylix::Record<(u64, u64, Bytes)>, (), 4);
unsafe impl hylix::ModuleMemory for Leaf1 {
    type HylixData = (u64, Bytes);
}
unsafe impl hylix::ModuleMemory for Leaf2 {
    type HylixData = (u64, u64, Bytes);
}

#[test]
fn adoption_conversion_and_omission_preserve_only_the_intended_owners() -> Result<()> {
    struct Branch;
    struct Before;
    struct After;
    const BRANCH: MemoryKey<Branch> = unsafe { MemoryKey::new() };
    const BEFORE: MemoryKey<Before> = unsafe { MemoryKey::new() };
    const AFTER: MemoryKey<After> = unsafe { MemoryKey::new() };
    module_children! { struct Source {
        kept: ChildMap<u64, Leaf1>, changed: ChildSlot<Leaf1>, omitted: ChildSlot<Branch>
    } }
    module_children! { struct Target {
        kept: ChildMap<u64, Leaf1>, changed: ChildSlot<Leaf2>, replacement: ChildSlot<Branch>
    } }
    memory!(Before, (), Source, 71);
    memory!(After, (), Target, 72);
    memory!(Branch, hylix::Record<(u64, Bytes)>, Kids1, 73);
    unsafe impl hylix::ModuleMemory for Branch {
        type HylixData = (u64, Bytes);
    }

    fn branch<'s>(cx: &Scope<'s>, id: u8) -> Result<Detached<'s, Branch>> {
        let parent = hylix::create(cx, &BRANCH, (id.into(), Bytes::new(&[id; 4096])?))?;
        let child = hylix::create(cx, &LEAF1, (id as u64 + 1, Bytes::new(&[id + 1; 4096])?))?;
        parent
            .reference()
            .children(cx, &BRANCH)?
            .leaf
            .attach(cx, child)?;
        Ok(parent)
    }
    let (store, counts) = store();
    let actor = store.install(&BEFORE, |cx| {
        let root = cx.create(&BEFORE, ())?;
        let kids = root.reference().children(cx, &BEFORE)?;
        kids.kept.attach(
            cx,
            7,
            hylix::create(cx, &LEAF1, (10, Bytes::new(&[10; 4096])?))?,
        )?;
        kids.changed.attach(
            cx,
            hylix::create(cx, &LEAF1, (20, Bytes::new(&[20; 4096])?))?,
        )?;
        kids.omitted.attach(cx, branch(cx, 30)?)?;
        Ok(root)
    })?;
    let old = actor.root();
    let (kept, changed, omitted, grandchild) = actor.read(|cx, root| {
        let kids = root.children(cx, &BEFORE)?;
        let parent = kids.omitted.reference(cx)?.unwrap();
        Ok((
            kids.kept.reference(cx, &7)?.unwrap(),
            kids.changed.reference(cx)?.unwrap(),
            parent,
            parent.children(cx, &BRANCH)?.leaf.reference(cx)?.unwrap(),
        ))
    })?;
    // Each owner allocated one byte payload followed by its descriptor record.
    let blocks: Vec<_> = counts.blocks.borrow().iter().map(|b| b.0).collect();
    assert_eq!(blocks.len(), 8);
    let result: Result<()> = actor.with(|cx, _| {
        hylix::write(kept, cx, &LEAF1)?.0 += 1;
        hylix::write(changed, cx, &LEAF1)?.0 += 2;
        hylix::write(grandchild, cx, &LEAF1)?.0 += 3;
        Err(Error::WrongOwner)
    });
    assert_eq!(result, Err(Error::WrongOwner));
    actor.read(|cx, _| {
        assert_eq!(hylix::read(kept, cx, &LEAF1)?.0, 11);
        assert_eq!(hylix::read(changed, cx, &LEAF1)?.0, 22);
        assert_eq!(hylix::read(grandchild, cx, &LEAF1)?.0, 34);
        Ok(())
    })?;
    let actor = actor.upgrade(
        &BEFORE,
        &AFTER,
        |_, ()| Ok(()),
        |up, source, target| {
            let cx = up.scope();
            target.kept.adopt_from(cx, &source.kept)?;
            let child = source.changed.take(cx)?.unwrap();
            let converted = up.convert(
                child,
                &LEAF1,
                &LEAF2,
                |_, record| {
                    let (n, payload) = record.into_value()?;
                    hylix::Record::new((n, 2 * n, payload))
                },
                |_, (), ()| Ok(()),
            )?;
            // Leaving source.omitted in place queues the branch and then its child.
            assert!(target.changed.attach(cx, converted)?.is_none());
            Ok(())
        },
    )?;
    // Only the old changed descriptor and the four omitted blocks may retire.
    assert_eq!(counts.released.borrow().len(), 5);
    for block in &blocks[3..] {
        assert!(counts.released.borrow().contains(block));
    }
    actor.with(|cx, root| {
        assert!(matches!(omitted.read(cx, &BRANCH), Err(Error::Stale)));
        assert!(matches!(grandchild.read(cx, &LEAF1), Err(Error::Stale)));
        assert!(
            root.children(cx, &AFTER)?
                .replacement
                .attach(cx, branch(cx, 40)?)?
                .is_none()
        );
        Ok(())
    })?;
    drop(actor);
    let reopened = store.open(&AFTER)?;
    reopened.read(|cx, root| {
        let kids = root.children(cx, &AFTER)?;
        let current = kids.changed.reference(cx)?.unwrap();
        assert_eq!(root.identity(), old.identity());
        assert_eq!(current.identity(), changed.identity());
        assert_eq!(
            kids.kept.reference(cx, &7)?.unwrap().identity(),
            kept.identity()
        );
        assert!(matches!(old.read(cx, &BEFORE), Err(Error::Stale)));
        assert!(matches!(changed.read(cx, &LEAF1), Err(Error::Stale)));
        assert!(matches!(omitted.read(cx, &BRANCH), Err(Error::Stale)));
        assert!(matches!(grandchild.read(cx, &LEAF1), Err(Error::Stale)));
        let a = hylix::read(kept, cx, &LEAF1)?;
        let b = hylix::read(current, cx, &LEAF2)?;
        assert_eq!((a.0, a.1.0, a.1.value()?), (11, blocks[0], vec![10; 4096]));
        assert_eq!(
            (b.0, b.1, b.2.0, b.2.value()?),
            (22, 44, blocks[2], vec![20; 4096])
        );
        let parent = kids.replacement.reference(cx)?.unwrap();
        let child = parent.children(cx, &BRANCH)?.leaf.reference(cx)?.unwrap();
        let p = hylix::read(parent, cx, &BRANCH)?;
        let q = hylix::read(child, cx, &LEAF1)?;
        assert_eq!((p.0, p.1.value()?), (40, vec![40; 4096]));
        assert_eq!((q.0, q.1.value()?), (41, vec![41; 4096]));
        // Reacquire the two freed payload offsets with fresh generations.
        for stale in [blocks[4], blocks[6]] {
            let reused = [p.1.0, q.1.0]
                .into_iter()
                .find(|b| b.offset() == stale.offset())
                .unwrap();
            assert_ne!(reused.generation(), stale.generation());
            assert_eq!(
                cdk_rsx_engine_hylix::with_storage_read(|s| s.len(stale)),
                Err(cdk_rsx_engine_hylix::Error::Corrupt("stale Hylix block"))
            );
            assert_eq!(
                cdk_rsx_engine_hylix::with_storage_read(|s| s.len(reused)),
                Ok(4096)
            );
        }
        Ok(())
    })?;
    drop(reopened);
    drop(store);
    let released = counts.released.borrow();
    assert_eq!(released.len(), counts.blocks.borrow().len());
    for (block, _) in counts.blocks.borrow().iter() {
        assert_eq!(released.iter().filter(|b| *b == block).count(), 1);
    }
    Ok(())
}

#[test]
fn late_provider_attachment_reaches_existing_aliases_and_lives_through_native_retirement() {
    let store = Store::default();
    let alias = store.clone();
    let actor = store
        .install(&ROOT1, |scope| scope.create(&ROOT1, ()))
        .unwrap();
    let counts = Rc::new(Counts::default());
    let arena = Arena::format(cdk_rsx_platform::memory::VecMemory::new(), [21; 32]).unwrap();
    let attached = alias
        .with_hylix(Metered {
            arena,
            counts: counts.clone(),
        })
        .unwrap();
    actor
        .with(|scope, root| {
            let leaf = hylix::create(scope, &LEAF1, (17, Bytes::new(b"shared attachment")?))?;
            root.children(scope, &ROOT1)?.leaf.attach(scope, leaf)?;
            Ok(())
        })
        .unwrap();
    assert_eq!(counts.allocated.get(), 2);

    let duplicate = Arena::format(cdk_rsx_platform::memory::VecMemory::new(), [22; 32]).unwrap();
    assert!(matches!(
        store.clone().with_hylix(duplicate),
        Err(Error::AlreadyInstalled)
    ));
    store
        .read(|scope| {
            let leaf = actor
                .root()
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            let record = hylix::read(leaf, scope, &LEAF1)?;
            assert_eq!(record.0, 17);
            assert_eq!(record.1.value()?, b"shared attachment");
            Ok(())
        })
        .unwrap();

    drop(attached);
    drop(store);
    assert_eq!(
        counts.freed.get(),
        0,
        "the earlier Actor still owns the shared Core"
    );
    actor
        .read(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            assert_eq!(hylix::read(leaf, scope, &LEAF1)?.0, 17);
            Ok(())
        })
        .unwrap();
    drop(actor);
    assert_eq!(
        counts.freed.get(),
        2,
        "final Core destruction retains the provider through retirement"
    );
}

#[test]
fn attached_provider_rejects_conflicting_nested_frames_before_their_callbacks() {
    let (store, _) = store();
    let alias = store.clone();
    let entered = Cell::new(false);
    store
        .read(|_| {
            assert_eq!(
                alias.with(|_| {
                    entered.set(true);
                    Ok(())
                }),
                Err(Error::Borrowed)
            );
            Ok(())
        })
        .unwrap();
    store
        .with(|_| {
            assert_eq!(
                alias.read(|_| {
                    entered.set(true);
                    Ok(())
                }),
                Err(Error::Borrowed)
            );
            assert_eq!(
                alias.with(|_| {
                    entered.set(true);
                    Ok(())
                }),
                Err(Error::Borrowed)
            );
            Ok(())
        })
        .unwrap();
    assert!(!entered.get());
    store.with(|_| Ok(())).unwrap();
    store.read(|_| Ok(())).unwrap();
}

struct EmptyRoot;
struct Empty;
const EMPTY_ROOT: MemoryKey<EmptyRoot> = unsafe { MemoryKey::new() };
const EMPTY: MemoryKey<Empty> = unsafe { MemoryKey::new() };
module_children! { struct EmptyKids {
    first: ChildSlot<Empty>,
    second: ChildSlot<Empty>,
} }
memory!(EmptyRoot, (), EmptyKids, 6);
memory!(Empty, hylix::Record<()>, (), 7);
unsafe impl hylix::ModuleMemory for Empty {
    type HylixData = ();
}
fn install_empty(store: &Store) -> Actor<EmptyRoot> {
    store
        .install(&EMPTY_ROOT, |scope| {
            let root = scope.create(&EMPTY_ROOT, ())?;
            let kids = root.reference().children(scope, &EMPTY_ROOT)?;
            kids.first
                .attach(scope, hylix::create(scope, &EMPTY, ())?)?;
            kids.second
                .attach(scope, hylix::create(scope, &EMPTY, ())?)?;
            drop(kids);
            Ok(root)
        })
        .unwrap()
}

#[test]
fn empty_records_borrow_independently_and_keep_module_exclusion() {
    let (store, _) = store();
    let actor = install_empty(&store);
    for _ in 0..2 {
        actor
            .with(|scope, root| {
                let kids = root.children(scope, &EMPTY_ROOT)?;
                let first = kids.first.reference(scope)?.unwrap();
                let second = kids.second.reference(scope)?.unwrap();
                {
                    let first_read = hylix::read(first, scope, &EMPTY)?;
                    let second_edit = hylix::write(second, scope, &EMPTY)?;
                    assert_eq!((*first_read, *second_edit), ((), ()));
                    assert!(matches!(
                        hylix::write(first, scope, &EMPTY),
                        Err(Error::Borrowed)
                    ));
                    assert!(matches!(
                        hylix::read(second, scope, &EMPTY),
                        Err(Error::Borrowed)
                    ));
                }
                let first_edit = hylix::write(first, scope, &EMPTY)?;
                let second_edit = hylix::write(second, scope, &EMPTY)?;
                assert_eq!((*first_edit, *second_edit), ((), ()));
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn empty_record_retirement_and_value_conversion_do_not_borrow_other_modules() {
    for convert in [false, true] {
        let (store, counts) = store();
        let actor = install_empty(&store);
        let initial = counts.blocks.borrow().clone();
        assert_eq!(initial.len(), 2);
        assert!(
            initial
                .iter()
                .all(|(block, len)| !block.is_null() && *len == 1)
        );
        assert_ne!(initial[0].0, initial[1].0);
        actor
            .with(|scope, root| {
                let kids = root.children(scope, &EMPTY_ROOT)?;
                let first = kids.first.reference(scope)?.unwrap();
                let second = kids.second.reference(scope)?.unwrap();
                drop(hylix::read(first, scope, &EMPTY)?);
                let second_read = hylix::read(second, scope, &EMPTY)?;
                // This unused byte must be initialized again when the allocation
                // is reused, rather than exposing the previous owner's padding.
                with_storage(|storage| storage.write(initial[0].0, 0, &[0xa5])).unwrap();
                let replacement = hylix::Record::new(())?;
                let old = core::mem::replace(&mut *first.write(scope, &EMPTY)?, replacement);
                if convert {
                    assert_eq!(old.into_value()?, ());
                } else {
                    drop(old);
                }
                assert_eq!(*second_read, ());
                with_storage(|storage| {
                    assert!(storage.read(initial[0].0, 0, &mut []).is_err());
                    Ok(())
                })
                .unwrap();
                let reused = hylix::Record::new(())?;
                let (block, len) = *counts.blocks.borrow().last().unwrap();
                assert_eq!(len, 1);
                assert_eq!(block.offset(), initial[0].0.offset());
                assert_ne!(block.generation(), initial[0].0.generation());
                with_storage(|storage| {
                    let mut byte = [0xff];
                    storage.read(block, 0, &mut byte)?;
                    assert_eq!(byte, [0]);
                    Ok(())
                })
                .unwrap();
                drop(reused);
                let first_edit = hylix::write(first, scope, &EMPTY)?;
                assert_eq!((*first_edit, *second_read), ((), ()));
                Ok(())
            })
            .unwrap();
        drop(actor);
        let reopened = store.open(&EMPTY_ROOT).unwrap();
        reopened
            .read(|scope, root| {
                let kids = root.children(scope, &EMPTY_ROOT)?;
                let first = hylix::read(kids.first.reference(scope)?.unwrap(), scope, &EMPTY)?;
                let second = hylix::read(kids.second.reference(scope)?.unwrap(), scope, &EMPTY)?;
                assert_eq!((*first, *second), ((), ()));
                Ok(())
            })
            .unwrap();
        drop(reopened);
        drop(store);
        assert_eq!(counts.allocated.get(), 4);
        assert_eq!(counts.freed.get(), 4);
    }
}

struct EmptyTargetRoot;
struct EmptyTarget;
const EMPTY_TARGET_ROOT: MemoryKey<EmptyTargetRoot> = unsafe { MemoryKey::new() };
const EMPTY_TARGET: MemoryKey<EmptyTarget> = unsafe { MemoryKey::new() };
module_children! { struct EmptyTargetKids {
    first: ChildSlot<EmptyTarget>,
    second: ChildSlot<Empty>,
} }
memory!(EmptyTargetRoot, (), EmptyTargetKids, 8);
memory!(EmptyTarget, hylix::Record<()>, (), 9);
unsafe impl hylix::ModuleMemory for EmptyTarget {
    type HylixData = ();
}

#[test]
fn empty_module_conversion_preserves_the_other_owner_and_allocation_generation() {
    let (store, counts) = store();
    let actor = install_empty(&store);
    let initial = counts.blocks.borrow().clone();
    let old = actor
        .read(|scope, root| {
            Ok(root
                .children(scope, &EMPTY_ROOT)?
                .first
                .reference(scope)?
                .unwrap())
        })
        .unwrap();
    let actor = actor
        .upgrade(
            &EMPTY_ROOT,
            &EMPTY_TARGET_ROOT,
            |_, ()| Ok(()),
            |up, old, new| {
                let first = old.first.take(up.scope())?.unwrap();
                drop(hylix::write(first.reference(), up.scope(), &EMPTY)?);
                let second = old.second.take(up.scope())?.unwrap();
                drop(hylix::read(second.reference(), up.scope(), &EMPTY)?);
                let target = up.convert(
                    first,
                    &EMPTY,
                    &EMPTY_TARGET,
                    |_, record| hylix::Record::new(record.into_value()?),
                    |_, (), ()| Ok(()),
                )?;
                new.first.attach(up.scope(), target)?;
                new.second.attach(up.scope(), second)?;
                Ok(())
            },
        )
        .unwrap();
    let (converted, len) = *counts.blocks.borrow().last().unwrap();
    assert_eq!(len, 1);
    assert_eq!(converted.offset(), initial[0].0.offset());
    assert_ne!(converted.generation(), initial[0].0.generation());
    assert_ne!(converted, initial[1].0);
    actor
        .with(|scope, root| {
            assert!(matches!(hylix::read(old, scope, &EMPTY), Err(Error::Stale)));
            let kids = root.children(scope, &EMPTY_TARGET_ROOT)?;
            let first = hylix::write(kids.first.reference(scope)?.unwrap(), scope, &EMPTY_TARGET)?;
            let second = hylix::write(kids.second.reference(scope)?.unwrap(), scope, &EMPTY)?;
            assert_eq!((*first, *second), ((), ()));
            Ok(())
        })
        .unwrap();
    drop(actor);
    drop(store);
    assert_eq!(counts.allocated.get(), 3);
    assert_eq!(counts.freed.get(), 3);
}

fn install(store: &Store) -> Actor<Root1> {
    store
        .install(&ROOT1, |scope| {
            let root = scope.create(&ROOT1, ())?;
            let leaf = hylix::create(scope, &LEAF1, (11, Bytes::new(b"owned")?))?;
            root.reference()
                .children(scope, &ROOT1)?
                .leaf
                .attach(scope, leaf)?;
            Ok(root)
        })
        .unwrap()
}

#[test]
fn snapshots_do_not_free_persisted_children_and_edits_publish_on_guard_end() {
    let (store, counts) = store();
    let actor = install(&store);
    let leaf = actor
        .read(|scope, root| {
            Ok(root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap())
        })
        .unwrap();
    let binding = hylix::binding::Memory::bind(leaf, &LEAF1);
    for _ in 0..16 {
        actor
            .read(|scope, _| {
                let value = binding.view(scope).read()?;
                assert_eq!(value.0, 11);
                assert_eq!(value.1.value()?, b"owned");
                assert!(with_storage(|_| Ok(())).is_err());
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(counts.allocated.get(), 2);
    assert_eq!(counts.freed.get(), 0);
    actor
        .with(|scope, _| {
            let view = binding.view(scope);
            let mut edit = view.write()?;
            edit.0 = 42;
            assert!(matches!(view.read(), Err(Error::Borrowed)));
            drop(edit);
            assert_eq!(view.read()?.0, 42);
            Ok(())
        })
        .unwrap();
    assert_eq!(counts.freed.get(), 0);
    drop(actor);
    drop(store);
    assert_eq!(counts.freed.get(), 2);
}

#[test]
fn detached_hylix_module_moves_then_retires_nested_allocations_once() {
    let (store, counts) = store();
    let actor = install(&store);
    actor
        .with(|scope, root| {
            let children = root.children(scope, &ROOT1)?;
            let moved = children.leaf.take(scope)?.unwrap();
            assert_eq!(hylix::read(moved.reference(), scope, &LEAF1)?.0, 11);
            children.leaf.attach(scope, moved)?;
            Ok(())
        })
        .unwrap();
    assert_eq!(counts.freed.get(), 0);
    let stale = actor
        .with(|scope, root| {
            let children = root.children(scope, &ROOT1)?;
            let leaf = children.leaf.reference(scope)?.unwrap();
            children.leaf.clear(scope)?;
            Ok(leaf)
        })
        .unwrap();
    assert_eq!(counts.freed.get(), 2);
    actor
        .read(|scope, _| {
            assert!(matches!(
                hylix::read(stale, scope, &LEAF1),
                Err(Error::Stale)
            ));
            Ok(())
        })
        .unwrap();
}

#[test]
fn owner_local_conversion_moves_nested_handle_without_rebuilding_it() {
    let (store, counts) = store();
    let actor = install(&store);
    let old = actor
        .read(|scope, root| {
            Ok(root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap())
        })
        .unwrap();
    let actor = actor
        .upgrade(
            &ROOT1,
            &ROOT2,
            |_, ()| Ok(()),
            |upgrade, old, new| {
                let source = old.leaf.take(upgrade.scope())?.unwrap();
                // Conversion must consume the current buffered value, rather than the
                // old stable bytes, without first publishing an obsolete source record.
                hylix::write(source.reference(), upgrade.scope(), &LEAF1)?.0 = 73;
                let target = upgrade.convert(
                    source,
                    &LEAF1,
                    &LEAF2,
                    |_, record| {
                        let (value, bytes) = record.into_value()?;
                        hylix::Record::new((value, value + 1, bytes))
                    },
                    |_, (), ()| Ok(()),
                )?;
                new.leaf.attach(upgrade.scope(), target)?;
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(counts.allocated.get(), 3);
    assert_eq!(counts.freed.get(), 1);
    assert_eq!(
        counts.writes.get(),
        3,
        "conversion consumes buffered source without publishing it first"
    );
    actor
        .read(|scope, root| {
            assert!(matches!(hylix::read(old, scope, &LEAF1), Err(Error::Stale)));
            let leaf = root
                .children(scope, &ROOT2)?
                .leaf
                .reference(scope)?
                .unwrap();
            let value = hylix::read(leaf, scope, &LEAF2)?;
            assert_eq!((value.0, value.1), (73, 74));
            assert_eq!(value.2.value()?, b"owned");
            Ok(())
        })
        .unwrap();
    drop(actor);
    drop(store);
    assert_eq!(counts.freed.get(), 3);
}

thread_local! {
    static UNRELATED_DECODES: Cell<usize> = const { Cell::new(0) };
    static UNRELATED_ENCODES: Cell<usize> = const { Cell::new(0) };
}
struct Unrelated(u64);
impl Codec for Unrelated {
    const __CODEC_POLICY: [u8; 32] = [0; 32];
    const SIZE: usize = u64::SIZE;
    fn encode(&self, bytes: &mut [u8]) {
        UNRELATED_ENCODES.set(UNRELATED_ENCODES.get() + 1);
        self.0.encode(bytes);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        UNRELATED_DECODES.set(UNRELATED_DECODES.get() + 1);
        u64::decode(bytes).map(Self)
    }
}
// SAFETY: this scalar only observes codec operations and owns no resources.
unsafe impl HylixValue for Unrelated {
    fn retire(self, _: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}
#[derive(Codec, HylixValue)]
struct Metrics {
    entered: u64,
    completed: u64,
}
#[derive(Codec, HylixValue)]
struct Projected {
    prefix: u8,
    metrics: Metrics,
    bytes: Bytes,
    unrelated: Unrelated,
}
struct ProjectedMemory;
const PROJECTED: MemoryKey<ProjectedMemory> = unsafe { MemoryKey::new() };
memory!(ProjectedMemory, hylix::Record<Projected>, (), 5);
unsafe impl hylix::ModuleMemory for ProjectedMemory {
    type HylixData = Projected;
}

#[test]
fn field_guards_reuse_the_current_frame_record_with_the_whole_module_borrow() {
    let (store, counts) = store();
    let actor = store
        .install(&PROJECTED, |scope| {
            hylix::create(
                scope,
                &PROJECTED,
                Projected {
                    prefix: 5,
                    metrics: Metrics {
                        entered: 3,
                        completed: 2,
                    },
                    bytes: Bytes::new(b"original")?,
                    unrelated: Unrelated(71),
                },
            )
        })
        .unwrap();
    let reference = actor.read(|_, reference| Ok(reference)).unwrap();
    let binding = hylix::binding::Memory::bind(reference, &PROJECTED);
    UNRELATED_DECODES.set(0);
    UNRELATED_ENCODES.set(0);
    let before = (
        counts.reads.get(),
        counts.read_bytes.get(),
        counts.writes.get(),
        counts.write_bytes.get(),
    );
    actor
        .with(|scope, _| {
            let view = binding.view(scope);
            for i in 0..1_000 {
                let mut completed = view
                    .field(Projected::FIELDS.metrics)
                    .field(Metrics::FIELDS.completed)
                    .write()?;
                assert_eq!(*completed, 2 + i);
                *completed += 1;
                assert!(matches!(view.read(), Err(Error::Borrowed)));
                assert!(matches!(
                    view.field(Projected::FIELDS.prefix).read(),
                    Err(Error::Borrowed)
                ));
                assert!(matches!(
                    view.field(Projected::FIELDS.prefix).write(),
                    Err(Error::Borrowed)
                ));
                drop(completed);
                assert_eq!(view.read()?.metrics.completed, 3 + i);
            }
            let metrics = view.field(Projected::FIELDS.metrics).read()?;
            assert_eq!((metrics.entered, metrics.completed), (3, 1_002));
            assert_eq!(
                counts.writes.get(),
                before.2,
                "publication waits until frame end"
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(UNRELATED_DECODES.get(), 1);
    assert_eq!(UNRELATED_ENCODES.get(), 1);
    assert_eq!(counts.reads.get() - before.0, 1);
    assert_eq!(counts.read_bytes.get() - before.1, Projected::SIZE);
    assert_eq!(counts.writes.get() - before.2, 1);
    assert_eq!(counts.write_bytes.get() - before.3, Projected::SIZE);
    actor
        .read(|scope, _| {
            let value = binding.view(scope).read()?;
            assert_eq!(value.prefix, 5);
            assert_eq!((value.metrics.entered, value.metrics.completed), (3, 1_002));
            assert_eq!(value.bytes.value()?, b"original");
            assert_eq!(value.unrelated.0, 71);
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            let mut bytes = binding.view(scope).field(Projected::FIELDS.bytes).write()?;
            let displaced = core::mem::replace(&mut *bytes, Bytes::new(b"new")?);
            with_storage(|storage| displaced.retire(storage)).map_err(|_| Error::Hylix)?;
            Ok(())
        })
        .unwrap();
    assert_eq!(counts.allocated.get(), 3);
    assert_eq!(counts.freed.get(), 1);
    actor
        .read(|scope, _| {
            assert_eq!(
                binding
                    .view(scope)
                    .field(Projected::FIELDS.bytes)
                    .read()?
                    .value()?,
                b"new"
            );
            Ok(())
        })
        .unwrap();
    drop(actor);
    drop(store);
    assert_eq!(counts.freed.get(), 3);
}

#[test]
fn read_only_frames_reuse_one_decode_and_never_publish() {
    let (store, counts) = store();
    let actor = install(&store);
    let leaf = actor
        .read(|scope, root| {
            Ok(root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap())
        })
        .unwrap();
    let before = (counts.reads.get(), counts.writes.get());
    for _ in 0..2 {
        actor
            .read(|scope, _| {
                for _ in 0..1_000 {
                    assert_eq!(hylix::read(leaf, scope, &LEAF1)?.0, 11);
                }
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(
        counts.reads.get() - before.0,
        2,
        "each new frame decodes once"
    );
    assert_eq!(counts.writes.get(), before.1);
}

#[test]
fn returned_errors_keep_existing_write_scope_finalization_and_orphan_retirement() {
    let (store, counts) = store();
    let actor = install(&store);
    let before = (counts.allocated.get(), counts.freed.get());
    let result: Result<()> = actor.with(|scope, root| {
        let leaf = root
            .children(scope, &ROOT1)?
            .leaf
            .reference(scope)?
            .unwrap();
        hylix::write(leaf, scope, &LEAF1)?.0 = 43;
        let temporary = hylix::create(scope, &LEAF1, (7, Bytes::new(b"orphan")?))?;
        hylix::write(temporary.reference(), scope, &LEAF1)?.0 = 99;
        Err(Error::WrongOwner)
    });
    assert!(matches!(result, Err(Error::WrongOwner)));
    assert_eq!(counts.allocated.get() - before.0, 2);
    assert_eq!(counts.freed.get() - before.1, 2);
    actor
        .read(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            assert_eq!(hylix::read(leaf, scope, &LEAF1)?.0, 43);
            Ok(())
        })
        .unwrap();
}

#[test]
fn cached_guard_pointees_survive_table_growth_and_dirty_orphans_retire_current_owners() {
    let (store, counts) = store();
    let actor = install(&store);
    let before = (counts.allocated.get(), counts.freed.get());
    actor
        .with(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            let held = hylix::read(leaf, scope, &LEAF1)?;
            for id in 0..64 {
                let temporary = hylix::create(scope, &LEAF1, (id, Bytes::new(b"orphan")?))?;
                let mut edit = hylix::write(temporary.reference(), scope, &LEAF1)?;
                let displaced = core::mem::replace(&mut edit.1, Bytes::new(b"replacement")?);
                with_storage(|storage| displaced.retire(storage)).map_err(|_| Error::Hylix)?;
                edit.0 = id + 100;
                drop(edit);
                assert_eq!(
                    hylix::read(temporary.reference(), scope, &LEAF1)?.0,
                    id + 100
                );
            }
            assert_eq!(held.0, 11);
            assert_eq!(held.1.value()?, b"owned");
            Ok(())
        })
        .unwrap();
    assert_eq!(counts.allocated.get() - before.0, 64 * 3);
    assert_eq!(
        counts.freed.get() - before.1,
        64 * 3,
        "current replacement owners retire exactly once"
    );
    actor
        .read(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            assert_eq!(hylix::read(leaf, scope, &LEAF1)?.0, 11);
            Ok(())
        })
        .unwrap();
}

#[test]
fn forgotten_module_guard_rejects_before_buffered_publication() {
    let (store, counts) = store();
    let actor = install(&store);
    let before = counts.writes.get();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        actor
            .with(|scope, root| {
                let leaf = root
                    .children(scope, &ROOT1)?
                    .leaf
                    .reference(scope)?
                    .unwrap();
                let mut edit = hylix::write(leaf, scope, &LEAF1)?;
                edit.0 = 999;
                core::mem::forget(edit);
                Ok(())
            })
            .unwrap();
    }));
    assert!(failure.is_err());
    assert_eq!(counts.writes.get(), before);
}

/// A test-host-owned complete stable image. The native directory is unchanged
/// in this fixture's failed frames; only buffered scalars and Hylix children
/// change, so restoring this provider restores their complete persistent image.
struct CheckpointStorage {
    arena: Rc<RefCell<Option<Arena<cdk_rsx_platform::memory::VecMemory>>>>,
    writes: Rc<Cell<usize>>,
}
impl Storage for CheckpointStorage {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.borrow().as_ref().unwrap().frame_begin(writable)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.borrow_mut().as_mut().unwrap().frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.borrow().as_ref().unwrap().frame_discard();
    }

    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        self.arena.borrow_mut().as_mut().unwrap().allocate(len)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.borrow_mut().as_mut().unwrap().deallocate(block)
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        self.arena.borrow_mut().as_mut().unwrap().resize(block, len)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.arena.borrow().as_ref().unwrap().len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.borrow().as_ref().unwrap().read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.writes.set(self.writes.get() + 1);
        self.arena
            .borrow_mut()
            .as_mut()
            .unwrap()
            .write(block, at, bytes)
    }
}

#[test]
fn forgotten_nested_guard_blocks_publication_and_late_trap_restores_current_owner_image() {
    const CONTRACT: [u8; 32] = [21; 32];
    let arena = Rc::new(RefCell::new(Some(
        Arena::format(cdk_rsx_platform::memory::VecMemory::new(), CONTRACT).unwrap(),
    )));
    let writes = Rc::new(Cell::new(0));
    let store = Store::default()
        .with_hylix(CheckpointStorage {
            arena: arena.clone(),
            writes: writes.clone(),
        })
        .unwrap();
    let actor = install(&store);
    for late_trap in [false, true] {
        let memory = arena.borrow_mut().take().unwrap().into_memory();
        let snapshot = memory.clone();
        *arena.borrow_mut() = Some(Arena::open(memory, CONTRACT).unwrap());
        let before = writes.get();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor
                .with(|scope, root| {
                    let leaf = root
                        .children(scope, &ROOT1)?
                        .leaf
                        .reference(scope)?
                        .unwrap();
                    let mut edit = hylix::write(leaf, scope, &LEAF1)?;
                    edit.0 = 999;
                    if late_trap {
                        let displaced =
                            core::mem::replace(&mut edit.1, Bytes::new(b"new temporary owner")?);
                        with_storage(|storage| displaced.retire(storage))
                            .map_err(|_| Error::Hylix)?;
                        panic!("late application failure after owner replacement");
                    }
                    drop(edit);
                    core::mem::forget(cdk_rsx_engine_hylix::ContextLoan::new().unwrap());
                    Ok(())
                })
                .unwrap();
        }));
        assert!(failure.is_err());
        if !late_trap {
            assert_eq!(
                writes.get(),
                before,
                "live nested guards reject before cache publication"
            );
            assert!(
                actor.read(|_, _| Ok(())).is_err(),
                "the provider remains quarantined until host rollback"
            );
        }
        *arena.borrow_mut() = Some(Arena::open(snapshot, CONTRACT).unwrap());
        // SAFETY: the complete stable image is restored, the native module
        // directory/anchors were unchanged and every module guard has ended.
        unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback() }.unwrap();
        actor
            .read(|scope, root| {
                let leaf = root
                    .children(scope, &ROOT1)?
                    .leaf
                    .reference(scope)?
                    .unwrap();
                let record = hylix::read(leaf, scope, &LEAF1)?;
                assert_eq!(record.0, 11);
                assert_eq!(record.1.value()?, b"owned");
                Ok(())
            })
            .unwrap();
    }
    actor
        .with(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            hylix::write(leaf, scope, &LEAF1)?.0 = 42;
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, root| {
            let leaf = root
                .children(scope, &ROOT1)?
                .leaf
                .reference(scope)?
                .unwrap();
            assert_eq!(hylix::read(leaf, scope, &LEAF1)?.0, 42);
            Ok(())
        })
        .unwrap();
}
