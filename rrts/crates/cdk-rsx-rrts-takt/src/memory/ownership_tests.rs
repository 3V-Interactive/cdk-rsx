use super::*;
use cdk_rsx_engine_hylix::{Arena, Block, Storage};
use cdk_rsx_platform::memory::VecMemory;
use std::{cell::RefCell, collections::HashSet, rc::Rc as Observer};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Counts {
    reads: usize,
    writes: usize,
    allocations: usize,
    frees: usize,
    live: HashSet<Block>,
}
struct ObservedStorage {
    arena: Arena<VecMemory>,
    counts: Observer<RefCell<Counts>>,
}
impl Storage for ObservedStorage {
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
        let mut counts = self.counts.borrow_mut();
        counts.allocations += 1;
        assert!(counts.live.insert(block));
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(block)?;
        let mut counts = self.counts.borrow_mut();
        counts.frees += 1;
        assert!(counts.live.remove(&block), "retire each actual owner once");
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let next = self.arena.resize(block, len)?;
        let mut counts = self.counts.borrow_mut();
        assert!(counts.live.remove(&block));
        assert!(counts.live.insert(next));
        Ok(next)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.counts.borrow_mut().reads += 1;
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.counts.borrow_mut().reads += 1;
        self.arena.read(block, at, out)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> cdk_rsx_engine_hylix::Result<()>,
    ) -> cdk_rsx_engine_hylix::Result<()> {
        self.counts.borrow_mut().reads += 1;
        self.arena.read_with(block, at, len, visit)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.counts.borrow_mut().writes += 1;
        self.arena.write(block, at, bytes)
    }
}
fn frame(run: impl FnOnce(&RefCell<Counts>)) {
    let counts = Observer::new(RefCell::new(Counts::default()));
    let store = cdk_rsx_store::Store::default()
        .with_hylix(ObservedStorage {
            arena: Arena::format(VecMemory::new(), [0xaa; 32]).unwrap(),
            counts: counts.clone(),
        })
        .unwrap();
    store
        .with(|_| {
            run(&counts);
            Ok(())
        })
        .unwrap();
    let counts = counts.borrow();
    assert!(
        counts.live.is_empty(),
        "no displaced or unpublished owners leak"
    );
    assert_eq!(counts.allocations, counts.frees);
}
fn node() -> Node<u64, u64> {
    let data = Payload::new(11);
    Node {
        id: u32::MAX,
        parent: Some(Parent {
            node: 19,
            branch: 2,
        })
        .into(),
        step: 7,
        task: Some(Task {
            key: Key {
                namespace: 1,
                execution: 2,
                node: u32::MAX,
                visit: 3,
                version: 4,
            },
            input: data.share(),
            safety: Safety::Reconcile,
            safe_until: Some(999).into(),
            retries: [7; 16],
            attempt: 2,
            uncertain: true,
            reply: Some(SharedOutcome::Err(Failure::App(Payload::new(12)))).into(),
            request: Some(Rc::new(SavedRequest {
                canister: Principal::from_slice(&[1]),
                caller: Principal::from_slice(&[2]),
                route: "frozen-effect".into(),
                reader_version: 3,
                args: SharedSlice::copy_from_slice(&[1, 2, 3]),
                expires_at: Some(999).into(),
                transport: Transport::Reactor,
                priority: Priority::Maintenance,
            }))
            .into(),
            handler: false,
            external: Some(ExternalAddress {
                canister: Principal::from_slice(&[3]),
                id: 8,
            })
            .into(),
            next: Some(8).into(),
            resolved_through: 1,
        })
        .into(),
        data,
        visit: 3,
        visit_finished: true,
        phase: Phase::Blocked(BlockReason::Unknown),
        wake: Some(WakeKey {
            at: 900,
            ticket: 18,
        })
        .into(),
        queued: true,
        continuation: Some(9).into(),
        producer: Some(Principal::from_slice(&[4])).into(),
        children: Some(SharedSlice::copy_from_slice(&[8, 9])).into(),
        results: Some(Cell::new(Map::new())).into(),
        remaining: 2,
    }
}
fn execution() -> Execution<u64, u64> {
    Execution {
        id: 2,
        version: 4,
        signature: Some([0x33; 32]).into(),
        input: Payload::new(10),
        created_at: 100,
        nodes: Cell::new(NodeTable::new()),
        status: SharedStatus::Succeeded(Payload::new(20)),
        finished_at: Some(200).into(),
        expiry: Some(WakeKey {
            at: 300,
            ticket: 17,
        })
        .into(),
        next_node: 1000,
        history: Some(Cell::new(Queue::with_capacity(16))).into(),
        history_capacity: 16,
        trace_sequence: 50,
        trace_generation: 3,
    }
}

#[test]
fn typed_row_aliases_preserve_exact_descriptors_without_storage_work() {
    frame(|counts| {
        let node = node();
        let execution = execution();
        let before = counts.borrow().clone();
        let node_alias = unsafe { node.snapshot_handle() };
        let execution_alias = unsafe { execution.snapshot_handle() };
        assert_eq!(node.owners(), node_alias.owners());
        assert_eq!(execution.owners(), execution_alias.owners());
        assert_eq!(
            cdk_rsx_engine_hylix::encode(&node),
            cdk_rsx_engine_hylix::encode(&node_alias)
        );
        assert_eq!(
            cdk_rsx_engine_hylix::encode(&execution),
            cdk_rsx_engine_hylix::encode(&execution_alias)
        );
        assert_eq!(*counts.borrow(), before);
        // Scalar-only publication transfers every edge without retain/retire.
        node.retire_changed(node_alias.owners());
        execution.retire_changed(execution_alias.owners());
        assert_eq!(*counts.borrow(), before);
        cdk_rsx_common::hylix::retire(node_alias);
        cdk_rsx_common::hylix::retire(execution_alias);
    });
}

#[test]
fn changed_optional_and_nested_owners_retire_once_while_unchanged_edges_transfer() {
    frame(|counts| {
        let old = node();
        let mut next = unsafe { old.snapshot_handle() };
        next.data = Payload::new(99);
        let task = next.task.as_mut().unwrap();
        task.attempt += 1;
        task.reply = Some(SharedOutcome::Ok(Payload::new(100))).into();
        task.request = StoredOption::None;
        next.children = StoredOption::None;
        next.results = StoredOption::None;
        old.retire_changed(next.owners());
        assert!(!counts.borrow().live.is_empty());
        assert_eq!(*next.data, 99);
        assert_eq!(*next.task.as_ref().unwrap().input, 11);
        let SharedOutcome::Ok(value) = next.task.as_ref().unwrap().reply.as_ref().unwrap() else {
            panic!("replacement reply");
        };
        assert_eq!(**value, 100);
        cdk_rsx_common::hylix::retire(next);
    });
    frame(|_| {
        let old = execution();
        let mut next = unsafe { old.snapshot_handle() };
        next.input = Payload::new(99);
        next.nodes = Cell::new(NodeTable::new());
        next.status = SharedStatus::Failed(Failure::App(Payload::new(100)));
        next.history = StoredOption::None;
        old.retire_changed(next.owners());
        assert_eq!(*next.input, 99);
        let SharedStatus::Failed(Failure::App(value)) = &next.status else {
            panic!("replacement failure");
        };
        assert_eq!(**value, 100);
        cdk_rsx_common::hylix::retire(next);
    });
}

#[test]
fn payload_variant_tags_distinguish_shared_edges_with_the_same_allocation() {
    frame(|_| {
        let value = Payload::new(7);
        let next: SharedOutcome<u64, u64> = SharedOutcome::Err(Failure::App(value.share()));
        let old: SharedOutcome<u64, u64> = SharedOutcome::Ok(value);
        assert_ne!(old.owner(), next.owner());
        old.retire_changed(next.owner());
        cdk_rsx_common::hylix::retire(next);
    });
}

#[test]
fn same_turn_new_task_and_new_reply_retire_before_clearing_without_saved_edge_loss() {
    frame(|_| {
        let mut saved = node();
        let task = saved.task.take().unwrap();
        cdk_rsx_common::hylix::retire(task);
        let mut next = unsafe { saved.snapshot_handle() };
        let mut temporary_node = node();
        let mut temporary = temporary_node.task.take().unwrap();
        cdk_rsx_common::hylix::retire(temporary_node);
        // Give this fresh task the node's admitted input, as a local visit does.
        cdk_rsx_common::hylix::replace(&mut temporary.input, next.data.share());
        next.task = Some(temporary).into();
        next.retire_unsaved_task(Some(&saved));
        next.task = StoredOption::None;
        saved.retire_changed(next.owners());
        cdk_rsx_common::hylix::retire(next);
    });
    frame(|_| {
        let saved = node();
        let mut next = unsafe { saved.snapshot_handle() };
        next.task.as_mut().unwrap().reply = Some(SharedOutcome::Ok(Payload::new(100))).into();
        next.retire_unsaved_task(Some(&saved));
        next.task = StoredOption::None;
        saved.retire_changed(next.owners());
        cdk_rsx_common::hylix::retire(next);
    });
}
