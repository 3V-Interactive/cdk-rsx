// Fixed cold-scan fixture. The runner inserts complete SDK methods at the
// marked sites. These types supply only the observations those methods use.
#![allow(dead_code, private_interfaces)]
#[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
compile_error!("native64 scope");

use cdk_rsx_reactor::{Address, QueuedReply};
use driver::PendingReply;
use std::{collections::BTreeMap, marker::PhantomData};

type Result<T> = std::result::Result<T, Error>;
#[derive(PartialEq)]
enum Error {
    InvalidInput(&'static str),
    Corrupt(&'static str),
    Overflow,
}

struct Saved<T>(T);
impl<T> Saved<T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}
struct One<T>([T; 1]);
impl<T> One<T> {
    fn read(&self, _: ()) -> Result<&Self> {
        Ok(self)
    }
    fn values(&self) -> &[T] {
        &self.0
    }
}

// Equality classes for two distinct producers and two distinct routes.
// No Principal, text encoding or heap representation claim.
#[derive(Clone, Copy)]
struct Route(u8);
impl Route {
    fn as_str(&self) -> u8 {
        self.0
    }
}
mod cdk_rsx_reactor {
    #[derive(Clone, Copy)]
    pub struct Address {
        pub canister: u8,
        pub id: u64,
    }
    pub struct QueuedReply {
        pub address: Address,
        pub producer: u8,
        pub route: u8,
    }
}
mod driver {
    use super::*;
    pub struct Target {
        pub key: Key,
        pub attempt: u32,
        pub address: Address,
    }
    pub type PendingReply = (Target, QueuedReply);
}

#[derive(Clone, Copy, PartialEq)]
struct Key {
    namespace: u64,
    execution: u64,
    node: u32,
    visit: u64,
    version: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Work {
    execution: u64,
    node: u32,
    visit: u64,
}
enum Wake {
    Node(Work),
}
struct Wakes(Wake);
impl Wakes {
    fn get(&self, key: &usize) -> Option<&Wake> {
        (*key == 0).then_some(&self.0)
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Waiting,
    Joining,
    Calling,
    QueuedCall,
    Received,
}
#[derive(PartialEq)]
enum Transport {
    Reactor,
}
enum SharedStatus {
    Running,
}
enum SharedOutcome {
    Reply(()),
    Expired,
    Ok(()),
    Err(Failure),
}
enum Failure {
    App(()),
}
struct Request {
    canister: u8,
    route: Route,
    transport: Transport,
}
#[derive(Clone, Copy)]
struct External(Option<Address>);
impl External {
    fn into_option(self) -> Option<Address> {
        self.0
    }
    fn is_some(&self) -> bool {
        self.0.is_some()
    }
}
struct Task {
    key: Key,
    uncertain: bool,
    attempt: u32,
    retries: [u32; 16],
    resolved_through: u32,
    request: Option<Request>,
    external: External,
    handler: bool,
    reply: Option<SharedOutcome>,
}
struct Node<D, E> {
    id: u32,
    visit: u64,
    phase: Phase,
    task: Option<Task>,
    producer: Option<u8>,
    visit_finished: bool,
    wake: Option<usize>,
    queued: bool,
    data: PhantomData<(D, E)>,
}
struct Execution<D, E> {
    id: u64,
    version: u32,
    signature: Option<[u8; 32]>,
    status: SharedStatus,
    nodes: One<Node<D, E>>,
}
struct Engine<D, E> {
    namespace: u64,
    access: (),
    pending: u32,
    logical_calls: u32,
    active_calls: u32,
    physical: [(); 0],
    calls: [Work; 0],
    coordinated: [Work; 0],
    ready: [Work; 0],
    wakes: Wakes,
    executions: One<Execution<D, E>>,
}
impl<D, E> Engine<D, E> {
    fn read_state(&self) -> Result<&Self> {
        Ok(self)
    }
    // SDK_ENGINE
}

// The two address IDs are exactly 0 and 1. Direct indexing models the map
// operations by key. In particular removing a duplicate returns None.
struct TransientMap<T>([Option<T>; 2]);
impl<T> TransientMap<T> {
    fn new() -> Self {
        Self([None, None])
    }
    fn len(&self) -> usize {
        self.0[0].is_some() as usize + self.0[1].is_some() as usize
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn get(&self, id: &u64) -> Option<&T> {
        self.0[*id as usize].as_ref()
    }
    fn contains_key(&self, id: &u64) -> bool {
        self.get(id).is_some()
    }
    fn insert(&mut self, id: u64, value: T) -> Option<T> {
        self.0[id as usize].replace(value)
    }
    fn remove(&mut self, id: &u64) -> Option<T> {
        self.0[*id as usize].take()
    }
}
struct Indexes {
    in_flight: [(); 0],
    outgoing: u64,
    subscriptions: u64,
    recipients: u64,
    incoming: u64,
}
struct RuntimeView<A> {
    canister: u8,
    reader_version: u32,
    watches: Saved<TransientMap<()>>,
    indexes: Saved<Indexes>,
    access: PhantomData<A>,
}
impl<A> RuntimeView<A> {
    // SDK_OUTBOUND
}
#[derive(PartialEq)]
enum CompletionKind {
    Response,
}
struct Completion {
    kind: CompletionKind,
    producer: u8,
    route: Option<Route>,
    value: Option<()>,
    fenced: bool,
}
enum SharedPayload {
    Response { id: u64, route: Route, outcome: SharedOutcome },
}
struct Frame {
    required_reader: u32,
    payload: SharedPayload,
}
struct Entry {
    blocked: bool,
    frame: Frame,
}
struct Lane {
    incoming: Option<(u64, Entry)>,
}
struct PeerKey(u8);
struct Peer {
    lanes: [Lane; 1],
}
// SDK_PRIORITY
struct State {
    completions: TransientMap<Completion>,
    active_calls: u64,
    publications: [(); 0],
    topics: [(); 0],
    peers: [(PeerKey, Peer); 2],
}
struct ReactorView<A> {
    runtime: RuntimeView<A>,
    state: Saved<State>,
}
impl<A> ReactorView<A> {
    // SDK_REACTOR
}

struct Counts {
    physical_calls: u32,
    logical_calls: u32,
    pending: u32,
}
struct Scheduler {
    callback_units: u32,
    permits: u32,
}
struct Runtime {
    permits: Saved<[(); 0]>,
}
impl Runtime {
    fn check(
        &self,
        engines: [Engine<(), ()>; 2],
        reactor: ReactorView<()>,
        scheduler: Scheduler,
        counts: Counts,
        paused: bool,
    ) -> Result<()> {
        let mut replies = Vec::with_capacity(2);
        let upgrade = Some((&reactor, &mut replies));
        // SDK_DRAIN
        let mut pending = 0u32;
        for engine in &engines {
            let returned = engine.pending_upgrade(1, Some([1; 32]), Some(&mut replies))?;
            pending = pending.checked_add(returned).ok_or(Error::Overflow)?;
        }
        let upgrade = Some((&reactor, &mut replies));
        // SDK_ACCOUNTING
        // SDK_PAUSE
        // A short handoff here is a failed proof, never a fixture refusal.
        // Move both emitted owners unchanged into the Reactor slice.
        let [(_, first), (_, second)]: [PendingReply; 2] =
            replies.try_into().ok().expect("two eligible calling nodes must emit two owners");
        reactor.check_queued_reply_upgrade(&[first, second])
    }
}
