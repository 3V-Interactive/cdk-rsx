//! Private state checks against the actual Takt source, not a Wasm certificate.
#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_imports)]
// Test-only source inclusion uses the real application payload contracts against
// this fixture's unchanged production Takt modules.
#[cfg(test)]
extern crate self as cdk_rsx_takt;
#[cfg(test)]
#[path = "carrier_layout.rs"]
mod carrier_layout;
// Keep the production crate's module boundary: its owner-private cell tests now
// also exercise real engine commits. No implementation or schema is copied here.
#[path = "../../src/adapters.rs"]
pub mod adapters;
#[path = "../../src/coordination.rs"]
pub mod coordination;
#[path = "../../src/driver.rs"]
pub mod driver;
#[path = "../../src/engine.rs"]
mod engine;
#[path = "../../src/inspector/mod.rs"]
pub mod inspector;
#[path = "../../src/memory/mod.rs"]
mod memory;
#[path = "../../src/ready.rs"]
mod ready;
#[path = "../../src/runtime.rs"]
pub mod runtime;
#[path = "../../src/state.rs"]
mod state;
#[path = "../../src/types.rs"]
pub mod types;
pub use engine::{
    CallTicket, Engine, EngineView, ExecutionPage, HandlerTicket, HistoryMetadata, NodeSnapshot,
    PreparedRequest, Run, Snapshot,
};
pub use runtime::Runtime;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::memory::{cell::Cell, current::*};
    use cdk_rsx::Principal;
    use cdk_rsx_common::PayloadSize;
    use cdk_rsx_common::hylix::{Map, Payload, Queue, Rc, SharedSlice, retire};
    use cdk_rsx_engine_hylix::{Codec, HylixValue};
    fn slice_eq<T: Codec + Copy>(a: &SharedSlice<T>, b: &SharedSlice<T>) -> bool {
        a.same(b)
    }
    use cdk_rsx_store::{Error, Store};

    #[test]
    fn complete_workflow_physical_graph_uses_checked_tags() {
        const PHYSICAL: cdk_rsx_memory_abi::Physical =
            cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Workflow<u64, u32>>>();
        assert_ne!(PHYSICAL.digest(), [0; 32]);
        println!("workflow physical nodes={}", PHYSICAL.node_count());
        const RUNTIME: cdk_rsx_memory_abi::Physical =
            cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<RuntimeMemory>>();
        println!("runtime physical nodes={}", RUNTIME.node_count());
    }

    #[test]
    fn shared_cell_mutation_uses_one_borrow_and_read_access_cannot_hide_it() {
        let store = cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32])
            .unwrap();
        let cell = store
            .with(|scope| {
                let cell = Cell::new(Map::<u32, u64>::new());
                let alias = cell.share();
                let mut writer = cell.write(scope)?;
                writer.insert(7, 91);
                assert!(matches!(alias.read(scope), Err(Error::Borrowed)));
                drop(writer);
                let read = alias.read(scope)?;
                assert_eq!(read.get(&7).map(|value| *value), Some(91));
                assert!(matches!(cell.write(scope), Err(Error::Borrowed)));
                drop(read);
                retire(alias);
                Ok(cell)
            })
            .unwrap();
        store
            .read(|scope| {
                assert_eq!(cell.read(scope)?.get(&7).map(|value| *value), Some(91));
                Ok(())
            })
            .unwrap();
        store
            .with(|_| {
                retire(cell);
                Ok(())
            })
            .unwrap();
        cdk_rsx_store::assert_quiescent();
    }

    #[test]
    fn forgotten_inner_guard_is_counted_at_frame_finalization() {
        for writable in [false, true] {
            // A failed native actor is quarantined, not resumed without an
            // actual provider-image rollback. Each independent failure case
            // owns its test-host thread and discards that failed actor.
            std::thread::spawn(move || {
                let store =
                    cdk_rsx_common::hylix::initialize(Store::default(), [0xa9; 32]).unwrap();
                let cell = store.with(|_| Ok(Cell::new(17u64))).unwrap();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if writable {
                        store
                            .with(|scope| {
                                std::mem::forget(cell.write(scope)?);
                                Ok(())
                            })
                            .unwrap();
                    } else {
                        store
                            .read(|scope| {
                                std::mem::forget(cell.read(scope)?);
                                Ok(())
                            })
                            .unwrap();
                    }
                }));
                assert!(
                    result.is_err(),
                    "forgotten guard must retain its frame loan"
                );
                cdk_rsx_store::assert_quiescent();
                assert!(matches!(store.read(|_| Ok(())), Err(Error::Hylix)));
                // Native cannot restore an IC image here. Quarantined actors
                // must not run persisted destructors on partially changed state.
                std::mem::forget(store);
            })
            .join()
            .unwrap();
        }
    }

    #[test]
    fn stored_optional_values_project_without_layout_casts() {
        let mut value = StoredOption::from(Some(40u64));
        *value.as_mut().unwrap() += 2;
        assert_eq!(value.as_ref(), Some(&42));
        assert_eq!(value.take(), Some(42));
        assert!(value.is_none());
        assert_eq!(Option::from(StoredOption::Some(9)), Some(9));
        let none = StoredOption::<u64>::default();
        assert_eq!(none.into_option(), None);
    }

    #[test]
    fn public_request_capture_keeps_exact_bytes_metadata_and_retry_sharing() {
        let store = cdk_rsx_common::hylix::initialize(Store::default(), [0xa9; 32]).unwrap();
        store
            .with(|_| {
                for expiry in [None, Some(0), Some(u64::MAX)] {
                    let source = super::types::Request {
                        canister: Principal::from_slice(&(0..29).collect::<std::vec::Vec<u8>>()),
                        caller: Principal::from_slice(&[8, 0, 255]),
                        route: "effect/λ".to_owned(),
                        reader_version: 93,
                        args: std::rc::Rc::from((0..=255u8).collect::<std::vec::Vec<_>>()),
                        expires_at: expiry,
                        transport: Transport::Reactor,
                        priority: Priority::Maintenance,
                    };
                    let expected = source.clone();
                    let saved = Rc::new(source.retain());
                    let retry = saved.share();
                    assert!(Rc::ptr_eq(&saved, &retry));
                    assert!(slice_eq(&saved.args, &retry.args));
                    assert_eq!(saved.args.as_slice(), expected.args.as_ref());
                    assert_eq!(saved.expires_at.into_option(), expiry);
                    assert_eq!(saved.snapshot(), expected);
                    assert_eq!(saved.snapshot().payload_bytes(), expected.payload_bytes());
                    retire(retry);
                    retire(saved);
                }
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn complete_state_is_admitted_and_typed_aliases_preserve_shared_allocations() {
        fn admitted<T: HylixValue>() {}
        admitted::<State<u64, u64>>();
        println!(
            "native head bytes: State={} Execution={} Node={} Task={} SavedRequest={} StoredOption<u64>={}",
            std::mem::size_of::<State<u64, u64>>(),
            std::mem::size_of::<Execution<u64, u64>>(),
            std::mem::size_of::<Node<u64, u64>>(),
            std::mem::size_of::<Task<u64, u64>>(),
            std::mem::size_of::<SavedRequest>(),
            std::mem::size_of::<StoredOption<u64>>()
        );
        let store = cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32])
            .unwrap();
        let (state, execution_copy, results) = store
            .with(|scope| {
                let key = Key {
                    namespace: 1,
                    execution: 2,
                    node: 3,
                    visit: 4,
                    version: 5,
                };
                let input = Payload::new(11u64);
                let args = SharedSlice::copy_from_slice(&[0u8, 255, 0, 128]);
                let request = Rc::new(SavedRequest {
                    canister: Principal::from_slice(&[1, 2, 3]),
                    caller: Principal::from_slice(&[9]),
                    route: "effect".into(),
                    reader_version: 7,
                    args: args.share(),
                    expires_at: StoredOption::Some(93),
                    transport: Transport::Reactor,
                    priority: Priority::Interactive,
                });
                let children = SharedSlice::copy_from_slice(&[8u32, 13]);
                let results = Cell::new(Map::new());
                let task = Task {
                    key,
                    input: input.share(),
                    safety: Safety::Idempotent,
                    safe_until: StoredOption::Some(93),
                    retries: [1; 16],
                    attempt: 6,
                    uncertain: true,
                    reply: StoredOption::Some(SharedOutcome::Err(Failure::App(Payload::new(
                        12u64,
                    )))),
                    request: StoredOption::Some(request.share()),
                    handler: false,
                    external: StoredOption::Some(ExternalAddress {
                        canister: request.canister,
                        id: 81,
                    }),
                    next: StoredOption::Some(18),
                    resolved_through: 5,
                };
                let node = Node {
                    id: 3,
                    parent: StoredOption::Some(Parent { node: 1, branch: 2 }),
                    step: 7,
                    data: input.share(),
                    visit: 4,
                    visit_finished: false,
                    phase: Phase::Blocked(BlockReason::Unknown),
                    task: StoredOption::Some(task),
                    wake: StoredOption::Some(WakeKey { at: 91, ticket: 1 }),
                    queued: false,
                    continuation: StoredOption::Some(18),
                    producer: StoredOption::Some(request.canister),
                    children: StoredOption::Some(children.share()),
                    results: StoredOption::Some(results.share()),
                    remaining: 2,
                };
                let copy = unsafe { node.snapshot_handle() };
                assert!(Payload::ptr_eq(&copy.data, &input));
                assert!(slice_eq(copy.children.as_ref().unwrap(), &children));
                assert!(Cell::ptr_eq(copy.results.as_ref().unwrap(), &results));
                let copy_task = copy.task.as_ref().unwrap();
                assert!(Payload::ptr_eq(&copy_task.input, &input));
                let copy_request = copy_task.request.as_ref().unwrap();
                assert!(Rc::ptr_eq(copy_request, &request));
                assert!(slice_eq(&copy_request.args, &args));
                assert_eq!(copy_request.args.as_slice(), &[0, 255, 0, 128]);
                assert_eq!(copy_request.expires_at.into_option(), Some(93));
                assert_eq!(copy_task.external.as_ref().unwrap().id, 81);
                assert_eq!(copy_task.key, key);
                assert_eq!(copy_task.attempt, 6);
                assert!(copy_task.uncertain);
                let nodes = Cell::new(NodeTable::new());
                let history = Cell::new(Queue::with_capacity(2));
                let execution = Execution {
                    id: 2,
                    version: 5,
                    signature: StoredOption::Some([7; 32]),
                    input,
                    created_at: 33,
                    nodes: nodes.share(),
                    status: SharedStatus::Running,
                    finished_at: StoredOption::None,
                    expiry: StoredOption::None,
                    next_node: 14,
                    history: StoredOption::Some(history.share()),
                    history_capacity: 2,
                    trace_sequence: 3,
                    trace_generation: 4,
                };
                let execution_copy = unsafe { execution.snapshot_handle() };
                assert!(Cell::ptr_eq(&execution_copy.nodes, &nodes));
                assert!(Cell::ptr_eq(
                    execution_copy.history.as_ref().unwrap(),
                    &history
                ));
                let mut state = State::default();
                nodes.write(scope)?.insert(node);
                results
                    .write(scope)?
                    .insert(0, SharedOutcome::Ok(Payload::new(15)));
                history.write(scope)?.push_back(TraceEvent {
                    sequence: 2,
                    at: 90,
                    key,
                    kind: EventKind::Blocked,
                    attempt: 6,
                });
                state.executions.insert(2, execution);
                state.physical.insert(CallIdentity { key, attempt: 6 });
                state.logical_calls = 1;
                state.active_calls = 1;
                state.pending = 1;
                retire(args);
                retire(request);
                retire(children);
                retire(nodes);
                retire(history);
                Ok((state, execution_copy, results))
            })
            .unwrap();
        store
            .read(|scope| {
                assert_eq!(
                    execution_copy.nodes.read(scope)?.get(&3).unwrap().phase,
                    Phase::Blocked(BlockReason::Unknown)
                );
                assert_eq!(
                    execution_copy
                        .history
                        .as_ref()
                        .unwrap()
                        .read(scope)?
                        .front()
                        .unwrap()
                        .attempt,
                    6
                );
                assert_eq!(results.read(scope)?.len(), 1);
                Ok(())
            })
            .unwrap();
        assert_eq!(state.physical.len(), 1);
        assert_eq!(state.logical_calls, 1);
        drop(execution_copy);
        store
            .with(|_| {
                retire(state);
                retire(results);
                Ok(())
            })
            .unwrap();
    }
}
