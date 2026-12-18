// Single-row, single-caller fixture. SDK_ markers receive pinned source bytes.
// The buffers here are values. Allocation, sharing and persistent layout are outside this check.
use std::cell::{Cell, Ref, RefCell, RefMut};

type Timestamp = u64;
type Principal = u8;
type String = u64;
type Result<T, E = Error> = std::result::Result<T, E>;
type Outcome<T> = Result<Result<T, Problem>>;

// SDK_MANUAL_GUARD

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Error {
    Corrupt(&'static str),
    Overflow,
    OutsideDomain,
}

trait NyxusData: Copy + Eq {}
impl NyxusData for u8 {}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Rc<T>(T);
type SavedRc<T> = Rc<T>;
impl<T> Rc<T> {
    fn new(value: T) -> Self {
        Self(value)
    }
}
impl<T> std::ops::Deref for Rc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

mod cdk_rsx_collections {
    pub mod nyxus {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub struct SharedSlice<T>(pub [T; 8]);
        impl<T: Copy> SharedSlice<T> {
            pub fn copy_from_slice(bytes: &[T; 8]) -> Self {
                Self(*bytes)
            }
        }
    }
}
use cdk_rsx_collections::nyxus::SharedSlice;

mod input {
    use super::{Principal, Priority, SavedRequest, String, Transport, cdk_rsx_collections};
    pub trait Bounded {
        type Value;
    }
    impl Bounded for [u8] {
        type Value = [u8; 8];
    }
    type Rc<T> = <T as Bounded>::Value;
    // SDK_REQUEST
}
use input::Request;

mod driver {
    use super::{ExternalAddress as Address, Key};
    // SDK_TARGET
}

// SDK_OPTION
// SDK_ROWS
// SDK_VARIANTS
// SDK_TYPES
// SDK_TICKETS

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PreparedRequest(SavedRc<SavedRequest>);
impl PreparedRequest {
    // SDK_TRANSPORT
}

#[derive(Clone, Copy)]
struct Execution<D: NyxusData, E: NyxusData> {
    id: u64,
    version: u32,
    signature: StoredOption<u64>,
    status: SharedStatus<D, E>,
}

#[derive(Clone, Copy)]
struct Node<D: NyxusData, E: NyxusData> {
    id: u32,
    step: u32,
    visit: u64,
    phase: Phase,
    data: Rc<D>,
    task: StoredOption<Task<D, E>>,
    queued: bool,
    wake: StoredOption<WakeKey>,
}

// The graph supplies a selected retry rule, a constant policy and an evidence deadline.
// Retry selection itself and the peer's interpretation of that deadline are separate obligations.
trait Definition {
    type Data;
    type Error;
    const VERSION: u32;
    fn policy(&self, step: u32) -> TaskPolicy;
    fn safe_until(&self, step: u32, data: &Self::Data) -> Option<u64>;
    fn retry_rule(&self, step: u32, failure: &Failure<Self::Error>) -> Option<(u8, Backoff)>;
    fn next_event(&self, _: u32) -> bool {
        false
    }
    fn catch(&self, _: u32, _: &Self::Data, _: &Failure<Self::Error>) -> Option<(u32, Self::Data)> {
        None
    }
}

#[derive(Clone, Copy)]
struct Graph {
    safety: Safety,
    until: Option<u64>,
    has_rule: bool,
    rule: (u8, Backoff),
}
impl Definition for Graph {
    type Data = u8;
    type Error = u8;
    const VERSION: u32 = 3;

    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: self.safety,
            timeout_millis: 2,
            call_timeout_millis: 1,
            on_exhausted: Exhausted::Pause,
        }
    }
    fn safe_until(&self, _: u32, _: &u8) -> Option<u64> {
        self.until
    }
    fn retry_rule(&self, _: u32, _: &Failure<u8>) -> Option<(u8, Backoff)> {
        self.has_rule.then_some(self.rule)
    }
}

// One slot per queue. The selected graph never spills. A second unconsumed entry
// causes a checked failure, as does leaving the modeled success path for row writes.
#[derive(Clone, Copy)]
struct ReadyQueue<T>(Option<T>);
impl<T> ReadyQueue<T> {
    fn new() -> Self {
        Self(None)
    }
    fn push_back(&mut self, value: T) {
        if self.0.replace(value).is_some() {
            panic!("queue exceeds one entry")
        }
    }
    fn pop_front(&mut self) -> Option<T> {
        self.0.take()
    }
}

struct WakeMap(Option<(WakeKey, Wake)>);
impl WakeMap {
    fn insert(&mut self, key: WakeKey, value: Wake) {
        if self.0.replace((key, value)).is_some() {
            panic!("wake exceeds one entry")
        }
    }
    fn remove(&mut self, key: &WakeKey) {
        if self.0.is_some_and(|(k, _)| k == *key) {
            self.0 = None;
        }
    }
}

struct Physical(Option<CallIdentity>);
impl Physical {
    fn insert(&mut self, id: CallIdentity) {
        if self.0.replace(id).is_some() {
            panic!("native call exceeds one entry")
        }
    }
    fn remove(&mut self, id: &CallIdentity) -> bool {
        if self.0 == Some(*id) {
            self.0 = None;
            true
        } else {
            false
        }
    }
}

struct State {
    calls: ReadyQueue<Work>,
    coordinated: ReadyQueue<Work>,
    wakes: WakeMap,
    next_wake: u64,
    logical_calls: u32,
    active_calls: u32,
    physical: Physical,
    prefer_coordinated: bool,
}

struct Runtime {
    current: Cell<Option<CallIdentity>>,
    active: Cell<Option<CallIdentity>>,
}
impl Runtime {
    fn can_start(&self, native: bool) -> Result<bool> {
        Ok(self.current.get().is_none() && (!native || self.active.get().is_none()))
    }
    fn started(&self, native: bool, identity: CallIdentity) -> Result<()> {
        if !self.can_start(native)? {
            return Err(Error::OutsideDomain);
        }
        self.current.set(Some(identity));
        if native {
            self.active.set(Some(identity));
        }
        Ok(())
    }
    fn replied(&self) -> Result<()> {
        self.current.take().ok_or(Error::OutsideDomain)?;
        Ok(())
    }
    fn released(&self, id: CallIdentity) -> Result<()> {
        if self.active.get() != Some(id) {
            return Err(Error::OutsideDomain);
        }
        self.active.set(None);
        Ok(())
    }
}

struct Settings {
    max_concurrent: u32,
    max_data_bytes: u32,
    max_error_bytes: u32,
}
struct Binding(Option<u64>);
impl Binding {
    fn bind_definition<F: Definition>(&self) -> Result<Option<u64>> {
        Ok(self.0)
    }
}

struct Engine<D: NyxusData, E: NyxusData> {
    namespace: u64,
    engine: Binding,
    settings: Settings,
    execution: Cell<Execution<D, E>>,
    node: Cell<Node<D, E>>,
    state: RefCell<State>,
    runtime: Runtime,
    ready: Cell<Option<Work>>,
    trace_event: Cell<Option<(EventKind, u64)>>,
    dirty: Cell<bool>,
}

impl<D: NyxusData, E: NyxusData> Engine<D, E> {
    // SDK_ENGINE

    // Entry to the retained remote branch of process. The initial request is
    // already within the route and size limits. A retry supplies a distinct
    // request so accidental recapture is observable.
    fn prepare<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        request: Request,
        now: u64,
    ) -> Result<()> {
        let mut e = self.execution.get();
        let mut n = self.node.get();
        if n.phase != Phase::Ready {
            return Err(Error::OutsideDomain);
        }
        n.queued = false;
        let kind = NodeKind::Remote;
        let out = &mut ReadyQueue::new();
        // SDK_PREPARE
        let mut new_coordinated = None;
        let next = None;
        // SDK_RETAIN
        if let Some(work) = new_coordinated {
            self.write_state()?.coordinated.push_back(work);
        }
        self.save_node(&e, &mut n)
    }

    // Stop immediately before reading the Reactor mailbox.
    #[allow(unused_variables, unused_mut)]
    fn bound<F: Definition<Data = D, Error = E>>(
        &self,
        target: driver::Target,
        now: u64,
    ) -> Result<bool> {
        // SDK_BIND
        Ok(true)
    }

    // A one-row map through locate_key, including the saved-task version exception.
    fn execution(&self, id: u64) -> Result<Option<Execution<D, E>>> {
        let e = self.execution.get();
        Ok((id == e.id).then_some(e))
    }
    fn node_entry(&self, e: &Execution<D, E>, id: u32) -> Result<Option<Node<D, E>>> {
        let n = self.node.get();
        Ok((self.execution.get().id == e.id && id == n.id).then_some(n))
    }
    fn inspect_key<R>(
        &self,
        key: Key,
        inspect: impl FnOnce(&Execution<D, E>, &Node<D, E>) -> R,
    ) -> Result<Option<R>> {
        Ok(self.locate_key(key)?.map(|(e, n)| inspect(&e, &n)))
    }
    fn edit_key<R>(
        &self,
        key: Key,
        edit: impl FnOnce(&Execution<D, E>, &mut Node<D, E>) -> Result<R>,
    ) -> Result<Option<R>> {
        let Some((e, mut n)) = self.locate_key(key)? else {
            return Ok(None);
        };
        let result = edit(&e, &mut n)?;
        self.save_node(&e, &mut n)?;
        Ok(Some(result))
    }
    fn edit_traced_key<R>(
        &self,
        key: Key,
        event: EventKind,
        now: u64,
        edit: impl FnOnce(&Execution<D, E>, &mut Node<D, E>) -> R,
    ) -> Result<Option<R>> {
        let Some((mut e, mut n)) = self.locate_key(key)? else {
            return Ok(None);
        };
        let result = edit(&e, &mut n);
        self.trace(&mut e, &n, event, now)?;
        self.save_node(&e, &mut n)?;
        Ok(Some(result))
    }
    fn save_node(&self, e: &Execution<D, E>, n: &mut Node<D, E>) -> Result<()> {
        if self.execution.get().id != e.id || self.node.get().id != n.id {
            return Err(Error::OutsideDomain);
        }
        self.node.set(*n);
        Ok(())
    }
    fn save_execution(&self, e: &mut Execution<D, E>) -> Result<()> {
        if self.execution.get().id != e.id {
            return Err(Error::OutsideDomain);
        }
        self.execution.set(*e);
        Ok(())
    }
    fn read_state(&self) -> Result<Ref<'_, State>> {
        Ok(self.state.borrow())
    }
    fn write_state(&self) -> Result<RefMut<'_, State>> {
        Ok(self.state.borrow_mut())
    }
    fn flush(&self, out: &mut ReadyQueue<Work>) -> Result<()> {
        if let Some(value) = out.pop_front() {
            if self.ready.replace(Some(value)).is_some() {
                return Err(Error::OutsideDomain);
            }
        }
        Ok(())
    }
    fn changed(&self) {
        self.dirty.set(true);
    }
    fn trace(
        &self,
        _: &mut Execution<D, E>,
        _: &Node<D, E>,
        event: EventKind,
        now: u64,
    ) -> Result<()> {
        self.trace_event.set(Some((event, now)));
        Ok(())
    }
    fn callback_data_fits(&self, _: &D) -> bool {
        size_of::<D>() <= self.settings.max_data_bytes as usize
    }
    fn callback_error_fits(&self, _: &E) -> bool {
        size_of::<E>() <= self.settings.max_error_bytes as usize
    }
    fn data_fits<F: Definition>(_: &F, _: &D, max: u32) -> bool {
        size_of::<D>() <= max as usize
    }
    fn error_fits<F: Definition>(_: &F, _: &E, max: u32) -> bool {
        size_of::<E>() <= max as usize
    }

    // consume is checked for failed attempts and pause on exhaustion.
    // Leaving that domain is a verifier failure via the caller's unwrap.
    fn advance_shared(
        &self,
        _: &mut Execution<D, E>,
        _: &mut Node<D, E>,
        _: Rc<D>,
        _: Option<u32>,
        _: u64,
        _: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        Err(Error::OutsideDomain)
    }
    fn finish_visit(
        &self,
        _: &mut Execution<D, E>,
        _: &mut Node<D, E>,
        _: EventKind,
        _: u64,
    ) -> Result<()> {
        Err(Error::OutsideDomain)
    }
    fn advance<F: Definition>(
        &self,
        _: &F,
        _: &mut Execution<D, E>,
        _: &mut Node<D, E>,
        _: D,
        _: Option<u32>,
        _: u64,
        _: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        Err(Error::OutsideDomain)
    }
    fn complete(
        &self,
        _: &mut Execution<D, E>,
        _: &mut Node<D, E>,
        _: SharedOutcome<D, E>,
        _: u64,
        _: &mut ReadyQueue<Work>,
    ) -> Result<()> {
        Err(Error::OutsideDomain)
    }
}
