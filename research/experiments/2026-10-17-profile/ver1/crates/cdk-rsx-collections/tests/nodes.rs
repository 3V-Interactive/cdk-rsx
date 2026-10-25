#![cfg(feature = "derive")]

mod support;
use cdk_rsx_collections::UpgradeCollections;
use cdk_rsx_collections::{
    cell::Cell,
    map::Map,
    nodes::{NodeId, NodeStore},
};
use cdk_rsx_store::codec::{BoundedVec, to_bytes};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Persistent, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};

const OWNER: OwnerId = OwnerId(71);

#[derive(Debug, PartialEq, Persistent)]
struct Node {
    value: u64,
    children: BoundedVec<NodeId<Node>, 8>,
}

#[derive(Persistent)]
struct RelocatedNode {
    children: BoundedVec<NodeId<RelocatedNode>, 8>,
    value: u64,
}

#[derive(Persistent)]
struct ChangedNode {
    value: u32,
    children: BoundedVec<NodeId<ChangedNode>, 8>,
}

#[derive(Persistent)]
struct Memory {
    nodes: NodeStore<Node>,
    root: Option<NodeId<Node>>,
}
impl cdk_rsx_store::MemoryContract for Memory {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct ChangedMemory {
    nodes: NodeStore<ChangedNode>,
    root: Option<NodeId<ChangedNode>>,
}
impl cdk_rsx_store::MemoryContract for ChangedMemory {
    const VERSION: u32 = 2;
}

fn node(value: u64) -> Node {
    Node {
        value,
        children: BoundedVec::default(),
    }
}

#[test]
fn recursive_types_have_finite_structural_schemas() {
    assert_eq!(Node::SCHEMA, RelocatedNode::SCHEMA);
    assert_eq!(
        NodeStore::<Node>::SCHEMA,
        NodeStore::<RelocatedNode>::SCHEMA
    );
    assert_ne!(Node::SCHEMA, ChangedNode::SCHEMA);
    assert_ne!(NodeStore::<Node>::SCHEMA, NodeStore::<ChangedNode>::SCHEMA);
    assert_ne!(Memory::SCHEMA, ChangedMemory::SCHEMA);
    let () = <NodeStore<Node> as Codec>::VALIDATE;
    // A logical ID deliberately does not recursively include its node schema.
    assert_eq!(NodeId::<Node>::SCHEMA, NodeId::<ChangedNode>::SCHEMA);
}

#[test]
fn nested_nodes_reopen_edit_and_keep_logical_cycles() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let root = Module::create(&mut store, |tx| {
        let nodes = NodeStore::new(tx)?;
        let first = nodes.insert(tx, node(10))?;
        let second = nodes.insert(
            tx,
            Node {
                value: 20,
                children: BoundedVec::new(vec![first])?,
            },
        )?;
        nodes.edit(tx, first, |value| value.children.push(second))?;
        Ok(Memory {
            nodes,
            root: Some(first),
        })
    })?;
    root.update(&mut store, |tx, root| {
        root.nodes.edit(tx, root.root.unwrap(), |value| {
            value.value = 11;
            Ok(())
        })
    })?;
    let store = Store::open(store.into_memory())?;
    let root = Module::<Memory>::open(&store)?;
    root.read(&store, |read, memory| {
        let first_id = memory.root.unwrap();
        let first = memory.nodes.get(read, first_id)?.unwrap();
        let second = memory.nodes.get(read, first.children[0])?.unwrap();
        assert_eq!(first.value, 11);
        assert_eq!(second.value, 20);
        assert_eq!(second.children[0], first_id);
        assert_eq!(memory.nodes.len(read)?, 2);
        assert!(!memory.nodes.is_empty(read)?);
        assert!(memory.nodes.contains(read, first_id)?);
        let mut refs = Vec::new();
        first.visit_references(&mut |id| refs.push(id));
        assert!(refs.is_empty(), "logical cycles are not retention cycles");
        Ok(())
    })?;
    assert!(matches!(
        Module::<ChangedMemory>::open(&store),
        Err(Error::SchemaMismatch)
    ));
    Ok(())
}

#[test]
fn every_id_operation_rejects_another_store() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (first, second, id) = store.write(OWNER, |tx| {
        let first = NodeStore::new(tx)?;
        let second = NodeStore::new(tx)?;
        let id = first.insert(tx, node(1))?;
        Ok((first, second, id))
    })?;
    let wrong = Error::InvalidInput("node ID belongs to another store");
    assert_eq!(
        store.read(OWNER, |read| second.get(read, id)),
        Err(wrong.clone())
    );
    assert_eq!(
        store.read(OWNER, |read| second.contains(read, id)),
        Err(wrong.clone())
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| second.edit(tx, id, |_| Ok(()))),
        Err(wrong.clone())
    );
    assert_eq!(
        support::write(&mut store, OWNER, |tx| second.remove(tx, id)),
        Err(wrong)
    );
    assert_eq!(
        store
            .read(OWNER, |read| first.get(read, id))?
            .unwrap()
            .value,
        1
    );
    Ok(())
}

#[test]
fn deletion_never_reuses_an_id_and_dangling_links_are_explicit() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (nodes, removed, parent) = store.write(OWNER, |tx| {
        let nodes = NodeStore::new(tx)?;
        let removed = nodes.insert(tx, node(1))?;
        let parent = nodes.insert(
            tx,
            Node {
                value: 2,
                children: BoundedVec::new(vec![removed])?,
            },
        )?;
        assert!(nodes.remove(tx, removed)?);
        assert!(!nodes.remove(tx, removed)?);
        Ok((nodes, removed, parent))
    })?;
    let fresh = store.write(OWNER, |tx| nodes.insert(tx, node(3)))?;
    assert_ne!(removed, fresh);
    store.read(OWNER, |read| {
        assert!(nodes.get(read, removed)?.is_none());
        let parent = nodes.get(read, parent)?.unwrap();
        assert_eq!(parent.children[0], removed);
        assert!(nodes.get(read, parent.children[0])?.is_none());
        Ok(())
    })?;
    Ok(())
}

#[test]
fn failed_insert_restores_values_and_identity_counter() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let nodes = store.write(OWNER, |tx| NodeStore::<Node>::new(tx))?;
    let mut escaped = None;
    let failed: Result<()> = support::write(&mut store, OWNER, |tx| {
        escaped = Some(nodes.insert(tx, node(99))?);
        Err(Error::InvalidInput("abort insertion"))
    });
    assert_eq!(failed, Err(Error::InvalidInput("abort insertion")));
    store = Store::open(store.into_memory())?;
    let escaped = escaped.unwrap();
    store.read(OWNER, |read| {
        assert!(nodes.is_empty(read)?);
        assert!(nodes.get(read, escaped)?.is_none());
        Ok(())
    })?;
    let committed = store.write(OWNER, |tx| nodes.insert(tx, node(7)))?;
    assert_eq!(escaped, committed); // Uncommitted identities disappear with the message.
    assert_eq!(store.read(OWNER, |read| nodes.len(read))?, 1);
    Ok(())
}

#[test]
fn failed_edit_and_outer_rollback_restore_nodes() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (nodes, id) = store.write(OWNER, |tx| {
        let nodes = NodeStore::new(tx)?;
        Ok((nodes, nodes.insert(tx, node(5))?))
    })?;
    store.write(OWNER, |tx| {
        let result: Result<()> = nodes.edit(tx, id, |value| {
            value.value = 99;
            Err(Error::Bounds)
        });
        assert_eq!(result, Err(Error::Bounds));
        Ok(())
    })?;
    let result: Result<()> = support::write(&mut store, OWNER, |tx| {
        nodes.edit(tx, id, |value| {
            value.value = 44;
            Ok(())
        })?;
        Err(Error::Bounds)
    });
    assert_eq!(result, Err(Error::Bounds));
    assert_eq!(
        store
            .read(OWNER, |read| nodes.get(read, id))?
            .unwrap()
            .value,
        5
    );
    Ok(())
}

#[test]
fn node_id_is_nonowning_and_has_exact_validated_encoding() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (nodes, id) = store.write(OWNER, |tx| {
        let nodes = NodeStore::new(tx)?;
        Ok((nodes, nodes.insert(tx, node(5))?))
    })?;
    let bytes = to_bytes(&id)?;
    assert_eq!(NodeId::<Node>::decode(&bytes)?, id);
    for len in 0..bytes.len() {
        assert!(NodeId::<Node>::decode(&bytes[..len]).is_err());
    }
    let mut zero_serial = bytes.clone();
    zero_serial[32..].fill(0);
    assert!(NodeId::<Node>::decode(&zero_serial).is_err());
    let mut extra = bytes;
    extra.push(0);
    assert!(NodeId::<Node>::decode(&extra).is_err());
    let mut id_refs = Vec::new();
    id.visit_references(&mut |resource| id_refs.push(resource));
    assert!(id_refs.is_empty());
    let mut store_refs = Vec::new();
    nodes.visit_references(&mut |resource| store_refs.push(resource));
    assert_eq!(store_refs.len(), 2);
    Ok(())
}

#[test]
fn retiring_store_reclaims_nodes_and_releases_real_resource_pins() -> Result<()> {
    #[derive(Persistent)]
    struct WithResource {
        payload: Cell<u64>,
    }
    let mut store = Store::format(VecMemory::new())?;
    let (nodes, payload) = store.write(OWNER, |tx| {
        let nodes = NodeStore::new(tx)?;
        let payload = Cell::new(tx, 10u64)?;
        nodes.insert(tx, WithResource { payload })?;
        Ok((nodes, payload))
    })?;
    assert_eq!(
        store.read(OWNER, |read| read.inbound_refs(payload.resource()))?,
        1
    );
    store.write(OWNER, |tx| nodes.retire(tx))?;
    for _ in 0..100 {
        if store.write(OWNER, |tx| tx.reclaim_step(16))? == 0 {
            break;
        }
    }
    assert_eq!(
        store.read(OWNER, |read| read.inbound_refs(payload.resource()))?,
        0
    );
    assert_eq!(store.read(OWNER, |read| payload.get(read))?, 10);
    assert!(store.read(OWNER, |read| nodes.len(read)).is_err());
    Ok(())
}

#[test]
fn bounded_scan_resumes_after_a_removed_node() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let nodes = store.write(OWNER, |tx| {
        let nodes = NodeStore::new(tx)?;
        for value in 0..7 {
            nodes.insert(tx, node(value))?;
        }
        Ok(nodes)
    })?;
    let first = store.read(OWNER, |read| nodes.scan(read, None, 2))?;
    assert_eq!(
        first.iter().map(|(_, node)| node.value).collect::<Vec<_>>(),
        vec![0, 1]
    );
    let after = first.last().unwrap().0;
    store.write(OWNER, |tx| nodes.remove(tx, after))?;
    let second = store.read(OWNER, |read| nodes.scan(read, Some(after), 3))?;
    assert_eq!(
        second
            .iter()
            .map(|(_, node)| node.value)
            .collect::<Vec<_>>(),
        vec![2, 3, 4]
    );
    let last = store.read(OWNER, |read| {
        nodes.scan(read, Some(second.last().unwrap().0), 3)
    })?;
    assert_eq!(
        last.iter().map(|(_, node)| node.value).collect::<Vec<_>>(),
        vec![5, 6]
    );
    Ok(())
}

#[test]
fn typed_upgrade_preserves_namespace_and_all_logical_links() -> Result<()> {
    fn upgrade(cx: &mut UpgradeContext<'_>, old: &Memory) -> Result<ChangedMemory> {
        Ok(ChangedMemory {
            nodes: cx.rebuild_nodes(old.nodes, |node| {
                Ok(ChangedNode {
                    value: u32::try_from(node.value + 100).map_err(|_| Error::Overflow)?,
                    children: BoundedVec::new(
                        node.children
                            .into_vec()
                            .into_iter()
                            .map(NodeId::rebind)
                            .collect(),
                    )?,
                })
            })?,
            root: old.root.map(NodeId::rebind),
        })
    }
    const PLAN: UpgradePlan<Memory, ChangedMemory> = UpgradePlan::new([221; 32], upgrade);
    let mut store = Store::format(VecMemory::new())?;
    let root = Module::create(&mut store, |tx| {
        let nodes = NodeStore::new(tx)?;
        let first = nodes.insert(tx, node(1))?;
        let second = nodes.insert(
            tx,
            Node {
                value: 2,
                children: BoundedVec::new(vec![first])?,
            },
        )?;
        nodes.edit(tx, first, |node| node.children.push(second))?;
        Ok(Memory {
            nodes,
            root: Some(first),
        })
    })?;
    let old_id = root.read(&store, |_, memory| Ok(memory.root.unwrap()))?;
    let baseline = store.stats()?.live_resources;
    PLAN.begin(&root, &mut store)?;
    let mut complete = false;
    for _ in 0..200 {
        store = Store::open(store.into_memory())?;
        let job = PLAN.open(&store)?;
        if job.step(&mut store, WorkBudget::new(2, 4096))?.phase == MigrationPhase::Complete {
            for _ in 0..200 {
                if store.write(job.owner(), |tx| tx.reclaim_step(8))? == 0 {
                    break;
                }
            }
            complete = true;
            break;
        }
    }
    assert!(complete, "node store migration must finish");
    Module::<ChangedMemory>::open(&store)?.read(&store, |read, memory| {
        assert_eq!(memory.root.unwrap(), old_id.rebind::<ChangedNode>());
        let first = memory.nodes.get(read, memory.root.unwrap())?.unwrap();
        let second = memory.nodes.get(read, first.children[0])?.unwrap();
        assert_eq!(first.value, 101);
        assert_eq!(second.value, 102);
        assert_eq!(second.children[0], memory.root.unwrap());
        assert_eq!(memory.nodes.len(read)?, 2);
        Ok(())
    })?;
    assert_eq!(store.stats()?.live_resources, baseline);
    Ok(())
}

#[test]
fn recursive_map_links_upgrade_without_rebuilding_and_keep_stable_placement() -> Result<()> {
    #[derive(Persistent)]
    struct OldNode {
        children: Map<u64, NodeId<OldNode>>,
    }
    #[derive(Persistent)]
    struct NewNode {
        children: Map<u64, NodeId<NewNode>>,
        count: Cell<u64>,
    }
    #[derive(Persistent)]
    struct OldRoot {
        nodes: NodeStore<OldNode>,
        root: NodeId<OldNode>,
    }
    impl cdk_rsx_store::MemoryContract for OldRoot {
        const VERSION: u32 = 1;
    }
    #[derive(Persistent)]
    struct NewRoot {
        nodes: NodeStore<NewNode>,
        root: NodeId<NewNode>,
    }
    impl cdk_rsx_store::MemoryContract for NewRoot {
        const VERSION: u32 = 2;
    }
    fn upgrade(cx: &mut UpgradeContext<'_>, old: &OldRoot) -> Result<NewRoot> {
        Ok(NewRoot {
            nodes: cx.rebuild_nodes_with(old.nodes, |cx, old| {
                Ok(NewNode {
                    // The children map's byte interpretation is unchanged:
                    // NodeId's phantom target is interpreted through NodeStore.
                    children: Map::from_id(old.children.id()),
                    count: cx.create(|tx| Cell::new(tx, 1u64))?,
                })
            })?,
            root: old.root.rebind(),
        })
    }
    const PLAN: UpgradePlan<OldRoot, NewRoot> = UpgradePlan::new([222; 32], upgrade);
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        tx.with_storage(Storage::Stable, |tx| {
            let nodes = NodeStore::new(tx)?;
            let children = Map::new(tx)?;
            let root = nodes.insert(tx, OldNode { children })?;
            children.put(tx, 1, root)?;
            Ok(OldRoot { nodes, root })
        })
    })?;
    let (old_id, old_children) = root.read(&store, |read, root| {
        Ok((
            root.root,
            root.nodes.get(read, root.root)?.unwrap().children.id(),
        ))
    })?;
    let baseline = store.stats()?.live_resources;
    PLAN.begin(&root, &mut store)?;
    let mut complete = false;
    for _ in 0..200 {
        store = Store::open(store.into_memory())?;
        let job = PLAN.open(&store)?;
        if job.step(&mut store, WorkBudget::new(2, 4096))?.phase == MigrationPhase::Complete {
            for _ in 0..200 {
                if store.write(job.owner(), |tx| tx.reclaim_step(8))? == 0 {
                    break;
                }
            }
            complete = true;
            break;
        }
    }
    assert!(complete);
    Module::<NewRoot>::open(&store)?.read(&store, |read, root| {
        assert_eq!(root.root, old_id.rebind::<NewNode>());
        let node = root.nodes.get(read, root.root)?.unwrap();
        assert_eq!(node.children.id(), old_children);
        assert_eq!(node.children.get(read, &1)?, Some(root.root));
        assert_eq!(node.count.get(read)?, 1);
        let mut resources = Vec::new();
        root.nodes.visit_references(&mut |id| resources.push(id));
        for resource in resources {
            assert_eq!(read.storage(resource)?, Storage::Stable);
        }
        Ok(())
    })?;
    assert_eq!(store.stats()?.live_resources, baseline + 1);
    Ok(())
}
