//! Private ordinary heap records. Immutable payloads share allocations across
//! task inputs, graph edges and results; no codec or persistence system exists.
use crate::types::*;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, VecDeque},
    rc::Rc,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Work {
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct WakeKey {
    pub at: u64,
    pub ticket: u64,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Wake {
    Node(Work),
    Expire(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CallIdentity {
    pub key: Key,
    pub attempt: u32,
}
#[derive(Clone, Copy)]
pub(crate) struct Parent {
    pub node: u32,
    pub branch: u32,
}
#[derive(Clone)]
pub(crate) enum SharedOutcome<D, E> {
    Ok(Rc<D>),
    Err(Failure<Rc<E>>),
}
#[derive(Clone)]
pub(crate) enum SharedStatus<D, E> {
    Running,
    Succeeded(Rc<D>),
    Failed(Failure<Rc<E>>),
}
#[derive(Clone)]
pub(crate) struct Task<D, E> {
    pub key: Key,
    pub input: Rc<D>,
    pub safety: Safety,
    pub safe_until: Option<u64>,
    pub retries: [u32; 16],
    pub attempt: u32,
    pub uncertain: bool,
    pub reply: Option<SharedOutcome<D, E>>,
    pub request: Option<Rc<Request>>,
    pub handler: bool,
    pub external: Option<ExternalAddress>,
    pub next: Option<u32>,
    pub resolved_through: u32,
}
#[derive(Clone)]
pub(crate) struct Node<D, E> {
    pub id: u32,
    pub parent: Option<Parent>,
    pub step: u32,
    pub data: Rc<D>,
    pub visit: u64,
    pub visit_finished: bool,
    pub phase: Phase,
    pub task: Option<Task<D, E>>,
    pub wake: Option<WakeKey>,
    pub queued: bool,
    pub continuation: Option<u32>,
    pub producer: Option<Principal>,
    pub children: Option<Rc<[u32]>>,
    pub results: Option<Rc<RefCell<BTreeMap<u32, SharedOutcome<D, E>>>>>,
    pub remaining: u32,
}
pub(crate) type Nodes<D, E> = Rc<RefCell<BTreeMap<u32, Node<D, E>>>>;
#[derive(Clone)]
pub(crate) struct Execution<D, E> {
    pub id: u64,
    pub version: u32,
    pub signature: Option<[u8; 32]>,
    pub input: Rc<D>,
    pub created_at: u64,
    pub nodes: Nodes<D, E>,
    pub status: SharedStatus<D, E>,
    pub finished_at: Option<u64>,
    pub expiry: Option<WakeKey>,
    pub next_node: u32,
    pub history: Option<Rc<RefCell<VecDeque<TraceEvent>>>>,
    pub history_capacity: usize,
    pub trace_sequence: u64,
    pub trace_generation: u64,
}
pub(crate) struct State<D, E> {
    pub executions: BTreeMap<u64, Execution<D, E>>,
    pub results: BTreeSet<u64>,
    pub ready: VecDeque<Work>,
    pub calls: VecDeque<Work>,
    pub coordinated: VecDeque<Work>,
    pub wakes: BTreeMap<WakeKey, Wake>,
    pub physical: BTreeSet<CallIdentity>,
    pub prefer_coordinated: bool,
    pub next_id: u64,
    pub next_wake: u64,
    pub pending: u32,
    pub logical_calls: u32,
    pub active_calls: u32,
}
impl<D, E> Default for State<D, E> {
    fn default() -> Self {
        Self {
            executions: BTreeMap::new(),
            results: BTreeSet::new(),
            ready: VecDeque::new(),
            calls: VecDeque::new(),
            coordinated: VecDeque::new(),
            wakes: BTreeMap::new(),
            physical: BTreeSet::new(),
            prefer_coordinated: true,
            next_id: 0,
            next_wake: 0,
            pending: 0,
            logical_calls: 0,
            active_calls: 0,
        }
    }
}
