//! Retention attachment is proportional to parent ancestry, never child size.
mod support;
use cdk_rsx_store::{
    Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreId, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(718);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

fn create<S: StoreWrite>(tx: &mut S, storage: Storage) -> Result<ResourceId> {
    tx.with_storage(storage, |tx| tx.create(718, 1))
}

fn inbound<M: Memory>(store: &Store<M>, resource: ResourceId) -> u64 {
    store.read(OWNER, |tx| tx.inbound_refs(resource)).unwrap()
}

#[derive(Default)]
struct Reads {
    calls: Cell<usize>,
    bytes: Cell<usize>,
}

struct Counted {
    memory: VecMemory,
    reads: Rc<Reads>,
}

impl Memory for Counted {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.memory.fresh_store_id()
    }
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.reads.calls.set(self.reads.calls.get() + 1);
        self.reads.bytes.set(self.reads.bytes.get() + out.len());
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
}

fn attach_reads(descendants: usize) -> (usize, usize) {
    let reads = Rc::new(Reads::default());
    let memory = || Counted {
        memory: VecMemory::new(),
        reads: reads.clone(),
    };
    let mut store = Store::format(HybridMemory::new(memory(), memory())).unwrap();
    let (parent, child) = store
        .write(OWNER, |tx| {
            let root = create(tx, Storage::Retained)?;
            let parent = create(tx, Storage::Stable)?;
            let child = create(tx, Storage::Retained)?;
            tx.retain(root, parent)?;
            Ok((parent, child))
        })
        .unwrap();
    for index in 0..descendants {
        store
            .write(OWNER, |tx| {
                let leaf = create(
                    tx,
                    if index % 2 == 0 {
                        Storage::Stable
                    } else {
                        Storage::Retained
                    },
                )?;
                tx.retain(child, leaf)
            })
            .unwrap();
    }
    let mut store = Store::open(store.into_memory()).unwrap();
    reads.calls.set(0);
    reads.bytes.set(0);
    store.write(OWNER, |tx| tx.retain(parent, child)).unwrap();
    let result = (reads.calls.get(), reads.bytes.get());
    assert_eq!(inbound(&store, child), 1);
    result
}

#[test]
fn populated_child_attachment_does_not_visit_its_descendants() {
    let small = attach_reads(1);
    let large = attach_reads(8193);
    // Allow allocator bookkeeping to differ, but never a descriptor or edge
    // visit for each descendant. These are byte accesses, not IC page faults.
    assert!(
        large.0 < 1000,
        "attachment read calls: {small:?} -> {large:?}"
    );
    assert!(
        large.0 < small.0 + 200,
        "attachment read calls: {small:?} -> {large:?}"
    );
    assert!(
        large.1 < small.1 + 16 * 1024,
        "attachment read bytes: {small:?} -> {large:?}"
    );
}

#[test]
fn incoming_head_middle_tail_and_multiplicity_survive_reopen() {
    let mut store = store();
    let (parents, child) = store
        .write(OWNER, |tx| {
            let parents = [
                create(tx, Storage::Retained)?,
                create(tx, Storage::Stable)?,
                create(tx, Storage::Retained)?,
            ];
            let child = create(tx, Storage::Stable)?;
            for parent in parents {
                tx.retain(parent, child)?;
            }
            tx.retain(parents[0], child)?;
            Ok((parents, child))
        })
        .unwrap();
    assert_eq!(inbound(&store, child), 4);
    for (parent, remaining) in [
        (parents[1], 3),
        (parents[0], 2),
        (parents[2], 1),
        (parents[0], 0),
    ] {
        store = Store::open(store.into_memory()).unwrap();
        store.write(OWNER, |tx| tx.release(parent, child)).unwrap();
        assert_eq!(inbound(&store, child), remaining);
        if remaining != 0 {
            assert_eq!(
                support::write(&mut store, OWNER, |tx| tx.retire(child)),
                Err(Error::Busy)
            );
        }
    }
    store.write(OWNER, |tx| tx.retire(child)).unwrap();
}

#[test]
fn retired_ancestors_are_traversable_until_their_edges_are_reclaimed() {
    let mut store = store();
    let (root, parent, child) = store
        .write(OWNER, |tx| {
            let root = create(tx, Storage::Stable)?;
            let parent = create(tx, Storage::Retained)?;
            let child = create(tx, Storage::Stable)?;
            let leaf = create(tx, Storage::Retained)?;
            tx.retain(root, parent)?;
            tx.retain(child, leaf)?;
            Ok((root, parent, child))
        })
        .unwrap();
    store.write(OWNER, |tx| tx.retire(root)).unwrap();
    store = Store::open(store.into_memory()).unwrap();
    store.write(OWNER, |tx| tx.retain(parent, child)).unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retain(child, parent)),
        Err(Error::InvalidInput("retention cycle"))
    );
    while store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap() != 0 {
        store = Store::open(store.into_memory()).unwrap();
    }
    assert_eq!(inbound(&store, parent), 0);
    assert_eq!(inbound(&store, child), 1);
    store.write(OWNER, |tx| tx.retire(parent)).unwrap();
    while store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap() != 0 {}
    assert_eq!(inbound(&store, child), 0);
}

#[test]
fn aborted_link_and_unlink_restore_both_directions_in_both_arenas() {
    let mut store = store();
    let (a, b, c) = store
        .write(OWNER, |tx| {
            let a = create(tx, Storage::Retained)?;
            let b = create(tx, Storage::Stable)?;
            let c = create(tx, Storage::Retained)?;
            tx.retain(a, b)?;
            tx.retain(c, b)?;
            Ok((a, b, c))
        })
        .unwrap();
    let failure: Result<()> = support::write(&mut store, OWNER, |tx| {
        tx.release(a, b)?;
        tx.release(c, b)?;
        tx.retain(b, a)?;
        tx.retain(b, c)?;
        Err(Error::InvalidInput("abort graph mutation"))
    });
    assert_eq!(failure, Err(Error::InvalidInput("abort graph mutation")));
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(inbound(&store, a), 0);
    assert_eq!(inbound(&store, b), 2);
    assert_eq!(inbound(&store, c), 0);
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retain(b, a)),
        Err(Error::InvalidInput("retention cycle"))
    );
    store.write(OWNER, |tx| tx.release(a, b)).unwrap();
    store.write(OWNER, |tx| tx.release(c, b)).unwrap();
    store.write(OWNER, |tx| tx.retain(b, a)).unwrap();
    store.write(OWNER, |tx| tx.retain(b, c)).unwrap();
}

#[test]
fn leaf_target_attachment_is_independent_of_parent_ancestor_fan_in() {
    let mut store = store();
    let source = store
        .write(OWNER, |tx| create(tx, Storage::Retained))
        .unwrap();
    for _ in 0..1100 {
        store
            .write(OWNER, |tx| {
                let ancestor = create(tx, Storage::Stable)?;
                tx.retain(ancestor, source)
            })
            .unwrap();
    }
    store
        .write(OWNER, |tx| {
            let leaf = create(tx, Storage::Stable)?;
            tx.retain(source, leaf)
        })
        .unwrap();
}

fn reaches(edges: &[[u8; 12]; 12], start: usize, goal: usize) -> bool {
    let mut queue = vec![start];
    let mut seen = BTreeSet::new();
    while let Some(node) = queue.pop() {
        if node == goal {
            return true;
        }
        if seen.insert(node) {
            queue.extend((0..12).filter(|&next| edges[node][next] != 0));
        }
    }
    false
}

#[test]
fn mixed_arena_graph_matches_independent_counted_reachability_model() {
    let mut store = store();
    let resources = store
        .write(OWNER, |tx| {
            (0..12)
                .map(|index| {
                    create(
                        tx,
                        if index % 2 == 0 {
                            Storage::Retained
                        } else {
                            Storage::Stable
                        },
                    )
                })
                .collect::<Result<Vec<_>>>()
        })
        .unwrap();
    let mut edges = [[0u8; 12]; 12];
    let mut random = 0x8172_b7d1u64;
    for step in 0..1500 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let from = (random as usize) % 12;
        let to = ((random >> 12) as usize) % 12;
        if random & 0x1_0000 != 0 && edges[from][to] != 0 {
            store
                .write(OWNER, |tx| tx.release(resources[from], resources[to]))
                .unwrap();
            edges[from][to] -= 1;
        } else {
            let result = support::write(&mut store, OWNER, |tx| {
                tx.retain(resources[from], resources[to])
            });
            if reaches(&edges, to, from) {
                assert_eq!(result, Err(Error::InvalidInput("retention cycle")));
            } else {
                result.unwrap();
                edges[from][to] += 1;
            }
        }
        if step % 31 == 0 {
            store = Store::open(store.into_memory()).unwrap();
        }
        for (to, resource) in resources.iter().enumerate() {
            assert_eq!(
                inbound(&store, *resource),
                edges.iter().map(|row| u64::from(row[to])).sum::<u64>()
            );
        }
    }
}

#[test]
fn ranked_resources_require_strict_reference_depth_descent() {
    let mut store = store();
    let (source, lower, equal, higher, unknown) = store
        .write(OWNER, |tx| {
            Ok((
                tx.create_ranked(718, 1, 2)?,
                tx.create_ranked(718, 1, 1)?,
                tx.create_ranked(718, 1, 2)?,
                tx.create_ranked(718, 1, 3)?,
                tx.create(718, 1)?,
            ))
        })
        .unwrap();
    for invalid in [equal, higher, unknown] {
        assert_eq!(
            support::write(&mut store, OWNER, |tx| tx.retain(source, invalid)),
            Err(Error::InvalidInput("retention depth"))
        );
        assert_eq!(inbound(&store, invalid), 0);
    }
    store.write(OWNER, |tx| tx.retain(source, lower)).unwrap();
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(OWNER, |tx| tx.reference_depth(source)).unwrap(),
        Some(2)
    );
    assert_eq!(
        store.read(OWNER, |tx| tx.reference_depth(unknown)).unwrap(),
        None
    );
    assert_eq!(inbound(&store, lower), 1);
    // Duplicates continue to count once the same strict relation is checked.
    store.write(OWNER, |tx| tx.retain(source, lower)).unwrap();
    assert_eq!(inbound(&store, lower), 2);
}

#[test]
fn ranked_attachment_never_walks_unrestricted_parent_ancestors() {
    let mut store = store();
    let (source, target) = store
        .write(OWNER, |tx| {
            let source = tx.create_ranked(718, 1, 2)?;
            let target = tx.with_storage(Storage::Stable, |tx| tx.create_ranked(718, 1, 1))?;
            let leaf = tx.create_ranked(718, 1, 0)?;
            tx.retain(target, leaf)?;
            Ok((source, target))
        })
        .unwrap();
    for _ in 0..1100 {
        store
            .write(OWNER, |tx| {
                let ancestor = create(tx, Storage::Stable)?;
                tx.retain(ancestor, source)
            })
            .unwrap();
    }
    store = Store::open(store.into_memory()).unwrap();
    // The target is populated and source has >1024 ancestors. The saved strict
    // depth proof avoids the dynamic graph budget without weakening cycle safety.
    store.write(OWNER, |tx| tx.retain(source, target)).unwrap();
    assert_eq!(inbound(&store, target), 1);
}

#[test]
fn unrestricted_source_attaches_ranked_closure_without_walking_ancestors() {
    let mut store = store();
    let (source, target) = store
        .write(OWNER, |tx| {
            let source = tx.create(718, 1)?;
            let target = tx.with_storage(Storage::Stable, |tx| tx.create_ranked(718, 1, 1))?;
            let leaf = tx.create_ranked(718, 1, 0)?;
            tx.retain(target, leaf)?;
            Ok((source, target))
        })
        .unwrap();
    for _ in 0..1100 {
        store
            .write(OWNER, |tx| {
                let ancestor = create(tx, Storage::Stable)?;
                tx.retain(ancestor, source)
            })
            .unwrap();
    }
    store = Store::open(store.into_memory()).unwrap();
    store.write(OWNER, |tx| tx.retain(source, target)).unwrap();
    assert_eq!(inbound(&store, target), 1);
    // The ranked closure cannot acquire a path back into the unranked graph.
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retain(target, source)),
        Err(Error::InvalidInput("retention depth"))
    );
}
