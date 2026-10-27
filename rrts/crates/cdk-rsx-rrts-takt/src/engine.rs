//! One typed engine binding; borrowed views reuse the caller's root frame.
use cdk_rsx_common::hylix::ReadOptionExt as _;
use crate::ready::ReadyQueue;
use crate::{
    memory::{cell::Cell as NyxusCell, current as Mem},
    runtime::{Runtime, RuntimeView},
    state::*,
    types::*,
};
use cdk_rsx_common::hylix::{Map as SavedMap, Queue as SavedQueue, Rc as SavedRc, SharedSlice, Payload as SavedPayload};
use cdk_rsx_common::{Error, PayloadSize, Result};
use cdk_rsx_reactor::{WorkPriority, scheduler::Readiness};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    hylix::binding::{Memory, MemoryView},
};
use std::{cell::RefCell, ops::Deref, rc::Rc};

struct PayloadSizing<D, E> {
    data: Option<fn(&D) -> usize>,
    error: Option<fn(&E) -> usize>,
}

pub struct Engine<D: PayloadContract, E: PayloadContract> {
    namespace: u64,
    settings: Settings,
    state: Memory<Mem::Workflow<D, E>>,
    runtime: Rc<Runtime>,
    payload_sizing: std::cell::OnceCell<Box<PayloadSizing<D, E>>>,
}
#[cfg(test)]
#[path = "engine_layout_tests.rs"]
mod layout_tests;
/// Query/update operations on one already-open actor frame.
pub struct EngineView<'a, A: Access, D: PayloadContract, E: PayloadContract> {
    engine: &'a Engine<D, E>,
    state: MemoryView<'a, A, Mem::Workflow<D, E>>,
    runtime: RuntimeView<'a, A>,
    access: &'a A,
}
impl<A: Access, D: PayloadContract, E: PayloadContract> Deref for EngineView<'_, A, D, E> {
    type Target = Engine<D, E>;
    fn deref(&self) -> &Self::Target {
        self.engine
    }
}
impl<D: PayloadContract + PayloadSize + Clone, E: PayloadContract + PayloadSize + Clone>
    Engine<D, E>
{
    pub fn bind(
        reference: ModuleRef<Mem::Workflow<D, E>>,
        namespace: u64,
        settings: Settings,
        runtime: Rc<Runtime>,
    ) -> Result<Self> {
        if settings.max_pending == 0
            || settings.max_concurrent == 0
            || settings.max_nodes == 0
            || settings.max_nodes > 128
            || settings.max_results == 0
            || settings.result_retention_nanos == 0
            || settings.max_data_bytes == 0
            || settings.max_error_bytes == 0
            || settings.trace_events > 4096
        {
            return Err(Error::InvalidInput("invalid workflow storage bounds"));
        }
        Ok(Self {
            namespace,
            settings,
            state: Mem::Workflow::bind(reference),
            runtime,
            payload_sizing: std::cell::OnceCell::new(),
        })
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> EngineView<'a, A, D, E> {
        EngineView {
            engine: self,
            state: self.state.view(access),
            runtime: self.runtime.view(access),
            access,
        }
    }
    pub fn runtime_handle(&self) -> Rc<Runtime> {
        self.runtime.clone()
    }
    /// Bind the compiled callback bounds once per actor lifetime. The shared
    /// driver does this at startup; raw hosts must also bind after reopening
    /// memory, before delivering replies or resolving saved work.
    pub fn bind_definition<F: Definition<Data = D, Error = E>>(&self) -> Result<Option<[u8; 32]>> {
        // The ordinary PayloadSize path compiles this entire branch away.
        if F::DATA_BYTES.is_some() || F::ERROR_BYTES.is_some() {
            self.payload_sizing.get_or_init(|| Box::new(PayloadSizing {
                data: F::DATA_BYTES,
                error: F::ERROR_BYTES,
            }));
        }
        Ok(F::SIGNATURE)
    }
    pub fn namespace(&self) -> Result<u64> {
        Ok(self.namespace)
    }
}
/// Exact immutable request DTO materialized before leaving the actor frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedRequest(Request);
impl PreparedRequest {
    pub fn canister(&self) -> Principal {
        self.0.canister
    }
    pub fn caller(&self) -> Principal {
        self.0.caller
    }
    pub fn route(&self) -> &str {
        self.0.route.as_str()
    }
    pub fn reader_version(&self) -> u32 {
        self.0.reader_version
    }
    pub fn args(&self) -> &[u8] {
        self.0.args.as_ref()
    }
    pub fn expires_at(&self) -> Option<u64> {
        self.0.expires_at
    }
    pub fn transport(&self) -> Transport {
        self.0.transport
    }
    pub fn priority(&self) -> Priority {
        self.0.priority
    }
}
impl From<Request> for PreparedRequest {
    fn from(value: Request) -> Self {
        Self(value)
    }
}
#[derive(Clone, Debug)]
pub struct CallTicket {
    pub context: Context,
    pub request: PreparedRequest,
}
#[derive(Clone, Debug)]
pub struct HandlerTicket {
    pub context: Context,
    pub node: u32,
}
#[derive(Clone, Debug)]
pub enum Run {
    Idle,
    Progress,
    Call(CallTicket),
    Handler(HandlerTicket),
}
// Internal call preparation stays inside one synchronous engine operation.
// Only materialize() may turn its saved alias into a public, owned call DTO.
pub(crate) enum Started {
    Idle,
    Progress,
    Call { context: Context, request: SavedRc<SavedRequest> },
    Handler(HandlerTicket),
}
impl Started {
    fn materialize(self) -> Run {
        match self {
            Self::Idle => Run::Idle,
            Self::Progress => Run::Progress,
            Self::Handler(ticket) => Run::Handler(ticket),
            Self::Call { context, request } => Run::Call(CallTicket {
                context,
                request: PreparedRequest(request.snapshot()),
            }),
        }
    }
}
#[derive(Clone, Debug)]
pub struct NodeSnapshot<D, E> {
    pub key: Key,
    pub operation_key: Option<Key>,
    pub parent: Option<(u32, u32)>,
    pub children: Vec<u32>,
    pub remaining: u32,
    pub failure: Option<Failure<E>>,
    pub confirmed_success: bool,
    pub step: u32,
    pub data: D,
    pub phase: Phase,
    pub attempt: u32,
    pub uncertain: bool,
    pub wake_at: Option<u64>,
    pub external: Option<ExternalAddress>,
    pub request: Option<Request>,
}
#[derive(Clone, Debug)]
pub struct Snapshot<D, E> {
    pub id: u64,
    pub version: u32,
    /// Saved executable identity; a numeric version alone cannot identify a graph.
    pub signature: Option<[u8; 32]>,
    pub input: D,
    pub status: crate::Status<D, E>,
    pub created_at: u64,
    pub finished_at: Option<u64>,
    pub expires_at: Option<u64>,
    pub nodes: Vec<NodeSnapshot<D, E>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HistoryMetadata {
    pub first_sequence: u64,
    pub next_sequence: u64,
    pub retained: u64,
    pub capacity: u64,
    pub first_at: Option<u64>,
    pub last_at: Option<u64>,
}

/// Indexed, inclusive cursor paging over this workflow's retained executions.
#[derive(Clone, Debug)]
pub struct ExecutionPage<D, E> {
    pub entries: Vec<Snapshot<D, E>>,
    pub next_from: Option<u64>,
}

impl<
    'a,
    A: Access,
    D: PayloadContract + PayloadSize + Clone,
    E: PayloadContract + PayloadSize + Clone,
> EngineView<'a, A, D, E>
{
    fn read_state(&self) -> Result<cdk_rsx_store::hylix::Read<'_, State<D, E>>> {
        Ok(self.state.read()?)
    }
    fn execution(&self, id: u64) -> Result<Option<Execution<D, E>>> {
        // SAFETY: this detached edit transfers only the saved row's existing
        // edges; save_execution retires the fields that its replacement removes.
        Ok(self.state.field(State::<D, E>::FIELDS.executions).read()?.get(&id).map(|row| unsafe {
            row.snapshot_handle()
        }))
    }
    fn node_entry(&self, e: &Execution<D, E>, id: u32) -> Result<Option<Node<D, E>>> {
        // SAFETY: the synchronous edit either replaces the original row or
        // removes it, explicitly retiring its displaced and unpublished edges.
        Ok(e.nodes.read(self.access)?.get(&id).map(|row| unsafe {
            row.snapshot_handle()
        }))
    }
    /// Copy only an operation's callback inputs, never a complete saved row.
    /// This private projection must not call application code or return loans.
    fn inspect_key<R>(
        &self,
        key: Key,
        inspect: impl FnOnce(&Execution<D, E>, &Node<D, E>) -> R,
    ) -> Result<Option<R>> {
        if key.namespace != self.namespace {
            return Ok(None);
        }
        let executions = self.state.field(State::<D, E>::FIELDS.executions).read()?;
        let Some(execution) = executions.get(&key.execution) else {
            return Ok(None);
        };
        let nodes = execution.nodes.read(self.access)?;
        let Some(node) = nodes.get(&key.node) else {
            return Ok(None);
        };
        if node.visit != key.visit
            || (execution.version != key.version
                && !node.task.as_ref().is_some_and(|task| task.key == key))
        {
            return Ok(None);
        }
        Ok(Some(inspect(&execution, &node)))
    }
    fn load_failure(failure: &Failure<SavedPayload<E>>) -> Failure<E> {
        match failure {
            Failure::App(e) => Failure::App((**e).clone()),
            Failure::Unknown => Failure::Unknown,
            Failure::Timeout => Failure::Timeout,
            Failure::Capacity => Failure::Capacity,
        }
    }
    fn load_status(status: &SharedStatus<D, E>) -> Status<D, E> {
        match status {
            SharedStatus::Running => Status::Running,
            SharedStatus::Succeeded(d) => Status::Succeeded((**d).clone()),
            SharedStatus::Failed(e) => Status::Failed(Self::load_failure(e)),
        }
    }
    pub fn execution_page(&self, from: Option<u64>, limit: usize) -> Result<ExecutionPage<D, E>> {
        let limit = limit.clamp(1, 128);
        let keys = self.state
            .field(State::<D, E>::FIELDS.executions)
            .read()?
            .range(from.unwrap_or(0)..)
            .take(limit + 1)
            .map(|(k, _)| *k)
            .collect::<Vec<_>>();
        let next_from = keys.get(limit).copied();
        let entries = keys
            .into_iter()
            .take(limit)
            .map(|id| self.snapshot(id).map(|e| e.expect("current execution")))
            .collect::<Result<_>>()?;
        Ok(ExecutionPage { entries, next_from })
    }
    pub fn snapshot(&self, id: u64) -> Result<Option<Snapshot<D, E>>> {
        let Some(e) = self.execution(id)? else {
            return Ok(None);
        };
        let nodes = e
            .nodes
            .read(self.access)?
            .values()
            .map(|n| NodeSnapshot {
                key: Self::key(self.namespace, &e, &n),
                operation_key: n.task.as_ref().map(|t| t.key),
                parent: n.parent.map(|p| (p.node, p.branch)),
                children: n
                    .children
                    .as_ref()
                    .map_or_else(Vec::new, |children| children.as_slice().to_vec()),
                remaining: n.remaining,
                failure: n.task.as_ref().and_then(|t| match t.reply.as_ref() {
                    Some(SharedOutcome::Err(e)) => Some(Self::load_failure(e)),
                    _ => None,
                }),
                confirmed_success: n
                    .task
                    .as_ref()
                    .is_some_and(|t| matches!(t.reply.as_ref(), Some(SharedOutcome::Ok(_)))),
                step: n.step,
                data: (*n.data).clone(),
                phase: n.phase,
                attempt: n.task.as_ref().map_or(0, |t| t.attempt),
                uncertain: n.task.as_ref().is_some_and(|t| t.uncertain),
                wake_at: n.wake.map(|w| w.at),
                external: n.task.as_ref().and_then(|t| t.external.into_option()),
                request: n
                    .task
                    .as_ref()
                    .and_then(|t| t.request.as_deref())
                    .map(SavedRequest::snapshot),
            })
            .collect();
        Ok(Some(Snapshot {
            id: e.id,
            version: e.version,
            signature: e.signature.into_option(),
            input: (*e.input).clone(),
            status: Self::load_status(&e.status),
            created_at: e.created_at,
            finished_at: e.finished_at.into_option(),
            expires_at: e.expiry.map(|k| k.at),
            nodes,
        }))
    }
    pub fn status(&self, id: u64, now: u64) -> Result<Option<Snapshot<D, E>>> {
        Ok(self
            .snapshot(id)?
            .filter(|e| e.expires_at.is_none_or(|at| now < at)))
    }
    pub fn tracing(&self, id: u64) -> Result<Option<(bool, u64)>> {
        Ok(self
            .execution(id)?
            .map(|e| (e.history.is_some(), e.trace_generation)))
    }
    pub fn runtime_handle(&self) -> Rc<Runtime> {
        self.engine.runtime.clone()
    }
    pub fn namespace(&self) -> Result<u64> {
        Ok(self.namespace)
    }
    pub fn pending(&self) -> Result<u32> {
        Ok(*self.state.field(State::<D, E>::FIELDS.pending).read()?)
    }
    pub fn physical_calls(&self) -> Result<u32> {
        Ok(*self.state.field(State::<D, E>::FIELDS.active_calls).read()?)
    }
    pub fn deadline(&self) -> Result<Option<u64>> {
        Ok(self.state
            .field(State::<D, E>::FIELDS.wakes)
            .read()?
            .first_key_value()
            .map(|(k, _)| k.at))
    }
    fn has_ready_in(&self, s: &State<D, E>) -> Result<bool> {
        Ok(!s.ready.is_empty()
            || (s.logical_calls < self.settings.max_concurrent
                && ((!s.calls.is_empty()
                    && s.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64)
                    && self.runtime.can_start(true)?)
                    || (!s.coordinated.is_empty() && self.runtime.can_start(false)?))))
    }
    pub fn has_ready(&self) -> Result<bool> {
        let state = self.read_state()?;
        self.has_ready_in(&state)
    }
    pub fn readiness(&self, now: u64) -> Result<Readiness<WorkPriority>> {
        let state = self.read_state()?;
        let deadline = state.wakes.first_key_value().map(|(key, _)| key.at);
        Ok(Readiness {
            priority: if self.has_ready_in(&state)? || deadline.is_some_and(|at| at <= now) {
                Some(WorkPriority::Interactive)
            } else {
                None
            },
            deadline,
            backlog: u64::from(state.pending),
        })
    }
    pub fn history_metadata(&self, id: u64) -> Result<HistoryMetadata> {
        let Some(e) = self.execution(id)? else {
            return Ok(HistoryMetadata::default());
        };
        let Some(history) = e.history.into_option() else {
            return Ok(HistoryMetadata::default());
        };
        let history = history.read(self.access)?;
        Ok(HistoryMetadata {
            first_sequence: history.front().map_or(e.trace_sequence, |e| e.sequence),
            next_sequence: e.trace_sequence,
            retained: history.len() as u64,
            capacity: e.history_capacity as u64,
            first_at: history.front().map(|e| e.at),
            last_at: history.back().map(|e| e.at),
        })
    }
    pub fn history(&self, id: u64, from: u64, limit: usize) -> Result<Vec<TraceEvent>> {
        let Some(e) = self.execution(id)? else {
            return Ok(Vec::new());
        };
        let Some(history) = e.history.as_ref() else {
            return Ok(Vec::new());
        };
        let events = history
            .read(self.access)?
            .iter()
            .filter(|e| e.sequence >= from)
            .take(limit.min(128))
            .map(|value|*value)
            .collect();
        Ok(events)
    }

    fn key(namespace: u64, e: &Execution<D, E>, n: &Node<D, E>) -> Key {
        Key {
            namespace,
            execution: e.id,
            node: n.id,
            visit: n.visit,
            version: e.version,
        }
    }
    fn work(e: &Execution<D, E>, n: &Node<D, E>) -> Work {
        Work {
            execution: e.id,
            node: n.id,
            visit: n.visit,
        }
    }
    fn fits<T: PayloadSize>(v: &T, max: u32) -> bool {
        T::FIXED_BYTES.is_some_and(|n| n <= max as usize) || v.payload_bytes() <= max as usize
    }
    fn data_fits<F: Definition<Data = D, Error = E>>(_def: &F, v: &D, max: u32) -> bool {
        F::DATA_BYTES.map_or_else(|| Self::fits(v, max), |size| size(v) <= max as usize)
    }
    fn error_fits<F: Definition<Data = D, Error = E>>(_def: &F, v: &E, max: u32) -> bool {
        F::ERROR_BYTES.map_or_else(|| Self::fits(v, max), |size| size(v) <= max as usize)
    }
    fn callback_data_fits(&self, value: &D) -> bool {
        self.payload_sizing.get().and_then(|s| s.data).map_or_else(
            || Self::fits(value, self.settings.max_data_bytes),
            |size| size(value) <= self.settings.max_data_bytes as usize,
        )
    }
    fn callback_error_fits(&self, value: &E) -> bool {
        self.payload_sizing.get().and_then(|s| s.error).map_or_else(
            || Self::fits(value, self.settings.max_error_bytes),
            |size| size(value) <= self.settings.max_error_bytes as usize,
        )
    }
    fn node(id: u32, step: u32, data: SavedPayload<D>, parent: Option<Parent>) -> Node<D, E> {
        Node {
            id,
            parent: parent.into(),
            step,
            data,
            visit: 0,
            visit_finished: false,
            phase: Phase::Ready,
            task: (None).into(),
            wake: (None).into(),
            queued: false,
            continuation: (None).into(),
            producer: (None).into(),
            children: (None).into(),
            results: (None).into(),
            remaining: 0,
        }
    }
    fn context<F: Definition<Data = D, Error = E>>(
        &self,
        e: &Execution<D, E>,
        n: &Node<D, E>,
        def: &F,
        now: u64,
    ) -> Result<Context> {
        let key = Self::key(self.namespace, e, n);
        let policy = def.policy(n.step);
        Ok(Context {
            key: n.task.as_ref().map_or(key, |t| t.key),
            attempt: n.task.as_ref().map_or(1, |t| t.attempt),
            now,
            call_timeout_millis: policy.call_timeout_millis,
            next_event: if def.next_event(n.step) {
                Some(Key {
                    visit: key.visit.checked_add(1).ok_or(Error::Overflow)?,
                    ..key
                })
            } else {
                None
            },
        })
    }
    fn replay_allowed(n: &Node<D, E>, now: u64) -> bool {
        n.task.as_ref().is_none_or(|t| {
            t.safety != Safety::Idempotent || t.safe_until.is_none_or(|at| now < at)
        })
    }
    fn locate_visit(&self, key: Key) -> Outcome<(Execution<D, E>, Node<D, E>)> {
        if key.namespace != self.namespace {
            return Ok(Err(Problem::StaleKey));
        }
        let Some(e) = self.execution(key.execution)? else {
            return Ok(Err(Problem::Missing));
        };
        let Some(n) = self.node_entry(&e, key.node)? else {
            return Ok(Err(Problem::Missing));
        };
        if n.visit != key.visit {
            return Ok(Err(Problem::Missing));
        }
        Ok(Ok((e, n)))
    }
    fn locate_key(&self, key: Key) -> Result<Option<(Execution<D, E>, Node<D, E>)>> {
        let (e, n) = match self.locate_visit(key)? {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        if e.version != key.version && !n.task.as_ref().is_some_and(|t| t.key == key) {
            return Ok(None);
        }
        Ok(Some((e, n)))
    }
    fn retry_candidate(
        &self,
        e: &Execution<D, E>,
        n: &Node<D, E>,
        key: Key,
        now: u64,
    ) -> std::result::Result<(), Problem> {
        if !matches!(e.status, SharedStatus::Running) {
            return Err(Problem::StaleKey);
        }
        if !matches!(n.phase, Phase::Blocked(_)) {
            return Err(Problem::NotBlocked);
        }
        if matches!(n.phase, Phase::Blocked(BlockReason::StorageLimit)) {
            return Err(Problem::UnsafeRetry);
        }
        let Some(t) = n.task.as_ref() else {
            return Err(Problem::NotBlocked);
        };
        if t.key != key {
            return Err(Problem::StaleKey);
        }
        if t.external.is_some() {
            return Err(Problem::Pending);
        }
        if (t.uncertain && t.safety == Safety::Reconcile) || !Self::replay_allowed(n, now) {
            return Err(Problem::UnsafeRetry);
        }
        Ok(())
    }
    pub(crate) fn resolution_task(
        &self,
        key: Key,
        now: u64,
    ) -> Outcome<(Context, Option<ExternalAddress>)> {
        let (e, n) = match self.locate_visit(key)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        if !matches!(e.status, SharedStatus::Running) {
            return Ok(Err(Problem::StaleKey));
        }
        if !matches!(n.phase, Phase::Blocked(_)) {
            return Ok(Err(Problem::NotBlocked));
        }
        let Some(t) = n.task.as_ref() else {
            return Ok(Err(Problem::NotBlocked));
        };
        if t.key != key {
            return Ok(Err(Problem::StaleKey));
        }
        Ok(Ok((
            Context {
                key: t.key,
                attempt: t.attempt,
                now,
                call_timeout_millis: 0,
                next_event: None,
            },
            t.external.into_option(),
        )))
    }
}
impl<'a, 's, D: PayloadContract + PayloadSize + Clone, E: PayloadContract + PayloadSize + Clone>
    EngineView<'a, Scope<'s>, D, E>
{
    fn write_state(&self) -> Result<cdk_rsx_store::hylix::Write<'_, State<D, E>>> {
        Ok(self.state.write()?)
    }
    fn save_execution(&self, e: Execution<D, E>) -> Result<()> {
        let owners = e.owners();
        let old = { self.state.field(State::<D, E>::FIELDS.executions).write()?.insert(e.id, e) };
        if let Some(old) = old {
            old.retire_changed(owners);
        }

        Ok(())
    }
    fn save_node(&self, e: &Execution<D, E>, n: Node<D, E>) -> Result<()> {
        let owners = n.owners();
        let old = { e.nodes.write(self.state.scope())?.insert(n) };
        if let Some(old) = old {
            old.retire_changed(owners);
        }

        Ok(())
    }
    /// Synchronous infrastructure only: no definition/size/runtime callback,
    /// allocation or destruction of displaced owning values inside `edit`.
    /// Row identity stays fixed. Any displaced owners leave with the result,
    /// after both row guards have been released.
    fn edit_key<R>(
        &self,
        key: Key,
        edit: impl FnOnce(&mut Execution<D, E>, &mut Node<D, E>) -> Result<R>,
    ) -> Result<Option<R>> {
        if key.namespace != self.namespace {
            return Ok(None);
        }
        let mut executions = self.state.field(State::<D, E>::FIELDS.executions).write()?;
        let Some(mut execution) = executions.get_mut(&key.execution) else {
            return Ok(None);
        };
        let saved_nodes = unsafe { execution.nodes.snapshot_handle() };
        let mut nodes = saved_nodes.write(self.state.scope())?;
        let Some(mut node) = nodes.get_mut(&key.node) else {
            return Ok(None);
        };
        if node.visit != key.visit
            || (execution.version != key.version
                && !node.task.as_ref().is_some_and(|task| task.key == key))
        {
            return Ok(None);
        }
        Ok(Some(edit(&mut execution, &mut node)?))
    }

    /// Record accounting before publication, as the detached-row path does.
    /// Acquire every fallible Hylix loan before changing either row. The
    /// remaining edit and trace append have no application callback.
    fn edit_traced_key<R>(
        &self,
        key: Key,
        kind: EventKind,
        now: u64,
        edit: impl FnOnce(&Execution<D, E>, &mut Node<D, E>) -> R,
    ) -> Result<Option<R>> {
        self.runtime.record(kind)?;
        self.edit_key(key, |execution, node| {
            let saved_history = execution
                .history
                .as_ref()
                .map(|history| unsafe { history.snapshot_handle() });
            let mut history = saved_history
                .as_ref()
                .map(|history| history.write(self.state.scope()))
                .transpose()?;
            let result = edit(execution, node);
            if let Some(history) = history.as_mut() {
                if history.len() == execution.history_capacity {
                    history.pop_front();
                }
                history.push_back(TraceEvent {
                    sequence: execution.trace_sequence,
                    at: now,
                    key: Self::key(self.namespace, execution, node),
                    kind,
                    attempt: node.task.as_ref().map_or(0, |task| task.attempt),
                });
                execution.trace_sequence += 1;
            }
            Ok(result)
        })
    }
    fn shared_failure(failure: Failure<E>) -> Failure<SavedPayload<E>> {
        match failure {
            Failure::App(e) => Failure::App(SavedPayload::new(e)),
            Failure::Unknown => Failure::Unknown,
            Failure::Timeout => Failure::Timeout,
            Failure::Capacity => Failure::Capacity,
        }
    }
    pub fn configure_tracing(&self, enabled: bool) -> Result<()> {
        self.runtime.configure_tracing(self.namespace, enabled)?;
        Ok(())
    }
    pub fn set_tracing(&self, id: u64, enabled: bool, now: u64) -> Outcome<()> {
        let Some(mut e) = self.execution(id)? else {
            return Ok(Err(Problem::Missing));
        };
        if e.history.is_some() == enabled {
            return Ok(Ok(()));
        }
        e.trace_generation = e.trace_generation.checked_add(1).ok_or(Error::Overflow)?;
        e.trace_sequence = 0;
        e.history_capacity = if enabled {
            self.settings.trace_events.max(128) as usize
        } else {
            0
        };
        e.history = (enabled.then(|| {
            NyxusCell::new(SavedQueue::with_capacity(
                e.history_capacity,
            ))
        }))
        .into();
        if enabled {
            let nodes = e
                .nodes
                .read(self.access)?
                .values()
                .map(|value| unsafe { value.snapshot_handle() })
                .collect::<Vec<_>>();
            for n in nodes {
                self.trace(&mut e, &n, EventKind::Restored, now)?;
            }
        }
        self.save_execution(e)?;
        Ok(Ok(()))
    }
    fn changed(&self) {
        self.runtime.changed(self.namespace);
    }
    fn trace(
        &self,
        e: &mut Execution<D, E>,
        n: &Node<D, E>,
        kind: EventKind,
        now: u64,
    ) -> Result<()> {
        self.runtime.record(kind)?;
        if let Some(history) = e.history.as_ref() {
            let mut history = history.write(self.state.scope())?;
            if history.len() == e.history_capacity {
                history.pop_front();
            }
            history.push_back(TraceEvent {
                sequence: e.trace_sequence,
                at: now,
                key: Self::key(self.namespace, e, n),
                kind,
                attempt: n.task.as_ref().map_or(0, |t| t.attempt),
            });
            e.trace_sequence += 1;
        }

        Ok(())
    }
    fn finish_visit(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        kind: EventKind,
        now: u64,
    ) -> Result<()> {
        if !n.visit_finished {
            n.visit_finished = true;
            self.trace(e, n, kind, now)?;
        }

        Ok(())
    }
    fn cancel_wake(&self, n: &mut Node<D, E>) -> Result<()> {
        if let Some(k) = n.wake.take() {
            self.state.field(State::<D, E>::FIELDS.wakes).write()?.remove(&k);
        }

        Ok(())
    }
    fn wake(&self, at: u64, wake: Wake) -> Result<WakeKey> {
        let mut s = self.write_state()?;
        let ticket = s.next_wake;
        s.next_wake = s.next_wake.checked_add(1).ok_or(Error::Overflow)?;
        let key = WakeKey { at, ticket };
        s.wakes.insert(key, wake);
        Ok(key)
    }
    fn queue(e: &Execution<D, E>, n: &mut Node<D, E>, out: &mut ReadyQueue<Work>) {
        if !n.queued {
            n.queued = true;
            out.push_back(Self::work(e, n));
        }
    }
    fn flush(&self, out: &mut ReadyQueue<Work>) -> Result<()> {
        if out.is_empty() {
            return Ok(());
        }
        let mut ready = self.state.field(State::<D, E>::FIELDS.ready).write()?;
        match out {
            ReadyQueue::Inline(work) => {
                if let Some(work) = work.take() {
                    ready.push_back(work);
                }
            }
            ReadyQueue::Spilled(queue) => ready.extend(queue.drain(..)),
        }

        Ok(())
    }
    fn queue_call(&self, e: &Execution<D, E>, n: &Node<D, E>) -> Result<()> {
        let t = n.task.as_ref().expect("queued task");
        let coordinated = !t.handler
            && t.request.as_ref().expect("prepared request").transport == Transport::Reactor;
        let field = if coordinated {
            State::<D, E>::FIELDS.coordinated
        } else {
            State::<D, E>::FIELDS.calls
        };
        self.state.field(field).write()?.push_back(Self::work(e, n));

        Ok(())
    }
    fn blocked(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        reason: BlockReason,
        now: u64,
    ) -> Result<()> {
        self.cancel_wake(n)?;
        n.phase = Phase::Blocked(reason);
        self.trace(e, n, EventKind::Blocked, now)?;

        Ok(())
    }
    fn advance<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        data: D,
        next: Option<u32>,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
            self.blocked(e, n, BlockReason::StorageLimit, now)?;
            return Ok(false);
        }
        self.advance_shared(e, n, SavedPayload::new(data), next, now, out)
    }
    fn advance_shared(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        data: SavedPayload<D>,
        next: Option<u32>,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        self.cancel_wake(n)?;
        if let Some(step) = next {
            self.finish_visit(e, n, EventKind::Completed, now)?;
            n.step = step;
            n.data = data;
            n.visit = n.visit.checked_add(1).ok_or(Error::Overflow)?;
            n.visit_finished = false;
            let saved=self.node_entry(e,n.id)?;
            n.retire_unsaved_task(saved.as_ref());
            n.task = (None).into();
            n.phase = Phase::Ready;
            n.queued = false;
            n.producer = (None).into();
            n.continuation = (None).into();
            n.children = (None).into();
            n.results = (None).into();
            n.remaining = 0;
            self.trace(e, n, EventKind::Entered, now)?;
            Self::queue(e, n, out);
            Ok(false)
        } else {
            let data = if SavedPayload::ptr_eq(&data, &n.data) { data.share() } else { data };
            self.complete(e, n, SharedOutcome::Ok(data), now, out)?;
            Ok(true)
        }
    }
    fn complete(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        result: SharedOutcome<D, E>,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<()> {
        self.cancel_wake(n)?;
        self.finish_visit(
            e,
            n,
            if matches!(result, SharedOutcome::Ok(_)) {
                EventKind::Completed
            } else {
                EventKind::Failed
            },
            now,
        )?;
        if let Some(link) = n.parent.into_option() {
            let mut parent = self
                .node_entry(e, link.node)?
                .ok_or(Error::Corrupt("missing workflow join parent"))?;
            if parent
                .results
                .as_ref()
                .expect("joining results")
                .read(self.access)?
                .contains_key(&link.branch)
            {
                return Err(Error::Corrupt("workflow branch completed twice"));
            }
            parent
                .results
                .as_ref()
                .expect("joining results")
                .write(self.state.scope())?
                .insert(link.branch, result);
            parent.remaining = parent
                .remaining
                .checked_sub(1)
                .ok_or(Error::Corrupt("completed excess branch"))?;
            let saved = { e.nodes.write(self.state.scope())?.remove(&n.id) };
            if let Some(saved) = saved {
                unsafe { n.snapshot_handle() }.retire_changed(saved.owners());
                cdk_rsx_common::hylix::retire(saved);
            }
            if parent.remaining == 0 {
                Self::queue(e, &mut parent, out);
            }
            self.save_node(e, parent)?;
        } else {
            let success = matches!(result, SharedOutcome::Ok(_));
            e.status = match result {
                SharedOutcome::Ok(d) => SharedStatus::Succeeded(d),
                SharedOutcome::Err(e) => SharedStatus::Failed(e),
            };
            e.finished_at = (Some(now)).into();
            let saved = { e.nodes.write(self.state.scope())?.remove(&n.id) };
            if let Some(saved) = saved {
                unsafe { n.snapshot_handle() }.retire_changed(saved.owners());
                cdk_rsx_common::hylix::retire(saved);
            }
            let mut s = self.write_state()?;
            s.pending = s.pending.checked_sub(1).expect("balanced engine admission");
            let evict = if s.results.len() >= self.settings.max_results as usize {
                s.results.pop_first()
            } else {
                None
            };
            drop(s);
            if let Some(id) = evict {
                self.forget_inner(id)?;
            }
            self.runtime.finished(success)?;
            self.state.field(State::<D, E>::FIELDS.results).write()?.insert(e.id);
            e.expiry = (Some(self.wake(
                now.saturating_add(self.settings.result_retention_nanos),
                Wake::Expire(e.id),
            )?))
            .into();
        }
        Ok(())
    }
    fn fail<F: Definition<Data = D, Error = E>>(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        failure: Failure<E>,
        def: &F,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        self.finish_visit(e, n, EventKind::Failed, now)?;
        if let Some((step, data)) = def.catch(n.step, &n.data, &failure) {
            self.advance(def, e, n, data, Some(step), now, out)
        } else {
            self.complete(
                e,
                n,
                SharedOutcome::Err(Self::shared_failure(failure)),
                now,
                out,
            )?;
            Ok(true)
        }
    }
    fn consume<F: Definition<Data = D, Error = E>>(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        def: &F,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        let task = n
            .task
            .as_ref()
            .ok_or(Error::Corrupt("missing workflow task"))?;
        let next = task.next.into_option();
        let reply = task
            .reply
            .as_ref()
            .map(|reply| unsafe { reply.snapshot_handle() })
            .ok_or(Error::Corrupt("missing workflow reply"))?;
        match reply {
            SharedOutcome::Ok(data) => {
                if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
                    self.blocked(e, n, BlockReason::StorageLimit, now)?;
                    return Ok(false);
                }
                self.advance_shared(e, n, data.share(), next, now, out)
            }
            SharedOutcome::Err(saved_failure) => {
                let failure = Self::load_failure(&saved_failure);
                if let Failure::App(error) = &failure {
                    if !Self::error_fits(def, error, self.settings.max_error_bytes) {
                        self.blocked(e, n, BlockReason::StorageLimit, now)?;
                        return Ok(false);
                    }
                }
                let policy = def.policy(n.step);
                let selected = def.retry_rule(n.step, &failure);
                if let Some((index, rule)) = selected {
                    let t = n.task.as_mut().unwrap();
                    let count = t
                        .retries
                        .get_mut(usize::from(index))
                        .expect("generator limits retries to sixteen");
                    let at = now.saturating_add(rule.delay_nanos(*count));
                    if *count < rule.max_retries
                        && !(t.uncertain && t.safety == Safety::Reconcile)
                        && (t.safety != Safety::Idempotent
                            || t.safe_until.is_none_or(|until| at < until))
                        && t.external.is_none()
                    {
                        *count += 1;
                        n.phase = Phase::RetryWait;
                        n.wake = (Some(self.wake(at, Wake::Node(Self::work(e, n)))?)).into();
                        self.trace(e, n, EventKind::RetryScheduled, now)?;
                        return Ok(false);
                    }
                }
                let t = n.task.as_ref().unwrap();
                if t.uncertain && t.safety != Safety::ReadOnly {
                    self.blocked(
                        e,
                        n,
                        if matches!(failure, Failure::Timeout) {
                            BlockReason::Timeout
                        } else {
                            BlockReason::Unknown
                        },
                        now,
                    )?;
                    Ok(false)
                } else if selected.is_some() && policy.on_exhausted == Exhausted::Pause {
                    self.blocked(e, n, BlockReason::RetryExhausted, now)?;
                    Ok(false)
                } else {
                    self.finish_visit(e, n, EventKind::Failed, now)?;
                    if let Some((step, data)) = def.catch(n.step, &n.data, &failure) {
                        self.advance(def, e, n, data, Some(step), now, out)
                    } else {
                        self.complete(e, n, SharedOutcome::Err(Mem::share_failure(&saved_failure)), now, out)?;
                        Ok(true)
                    }
                }
            }
        }
    }
    /// Admission and all requested inline local steps commit synchronously.
    /// Coordinated requests may start synchronously after their exact request is
    /// saved; other work remains queued for the shared scheduler.
    pub fn send<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        input: D,
        now: u64,
        inline_steps: usize,
    ) -> Outcome<u64> {
        self.engine.bind_definition::<F>()?;
        if !Self::data_fits(def, &input, self.settings.max_data_bytes) {
            return Ok(Err(Problem::PayloadTooLarge));
        }
        if self.read_state()?.pending >= self.settings.max_pending || !self.runtime.can_admit()? {
            return Ok(Err(Problem::Busy));
        }
        let id = {
            let mut s = self.write_state()?;
            let id = s.next_id;
            s.next_id = s.next_id.checked_add(1).ok_or(Error::Overflow)?;
            s.pending += 1;
            id
        };
        let trace_capacity =
            self.runtime
                .trace_capacity(self.namespace, self.settings.trace_events)? as usize;
        let input = SavedPayload::new(input);
        let mut e = Execution {
            id,
            version: F::VERSION,
            signature: (F::SIGNATURE).into(),
            input: input.share(),
            created_at: now,
            nodes: NyxusCell::new(Mem::NodeTable::new()),
            status: SharedStatus::Running,
            finished_at: (None).into(),
            expiry: (None).into(),
            next_node: 1,
            history: ((trace_capacity > 0).then(|| {
                NyxusCell::new(SavedQueue::with_capacity(trace_capacity))
            }))
            .into(),
            history_capacity: trace_capacity,
            trace_sequence: 0,
            trace_generation: 0,
        };
        let mut n = Self::node(0, F::START, input, None);
        let mut ready = ReadyQueue::new();
        self.trace(&mut e, &n, EventKind::Entered, now)?;
        Self::queue(&e, &mut n, &mut ready);
        self.save_node(&e, n)?;
        self.save_execution(e)?;
        self.runtime.admitted()?;
        let ready = RefCell::new(ready);
        let steps = std::cell::Cell::new(0usize);
        self.runtime.scheduler().run_inline(
            self.state.scope(),
            cdk_rsx_reactor::Priority::Interactive,
            || now,
            crate::runtime::instructions,
            || steps.get() < inline_steps && !ready.borrow().is_empty(),
            || {
                let work = ready.borrow_mut().pop_front().expect("inline ready work");
                steps.set(steps.get() + 1);
                self.process(work, def, now, &mut ready.borrow_mut())
            },
        )?;
        self.flush(&mut ready.into_inner())?;
        self.changed();
        Ok(Ok(id))
    }
    fn process<F: Definition<Data = D, Error = E>>(
        &self,
        work: Work,
        def: &F,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<()> {
        let Some(mut e) = self.execution(work.execution)? else {
            return Ok(());
        };
        if e.version != F::VERSION
            || e.signature.into_option() != F::SIGNATURE
            || !matches!(e.status, SharedStatus::Running)
        {
            return Ok(());
        }
        let Some(mut n) = self.node_entry(&e, work.node)? else {
            return Ok(());
        };
        if n.visit != work.visit {
            return Ok(());
        }
        n.queued = false;
        let mut new_coordinated = None;
        let removed = match n.phase {
            Phase::Received => self.consume(&mut e, &mut n, def, now, out)?,
            Phase::Waiting => {
                let data = unsafe { n.data.snapshot_handle() };
                let next = n.continuation.into_option();
                self.advance_shared(&mut e, &mut n, data, next, now, out)?
            }
            Phase::Joining => {
                if n.remaining != 0 {
                    false
                } else {
                    let results = n
                        .results
                        .as_ref()
                        .expect("joining results")
                        .read(self.access)?
                        .values()
                        .map(|value| unsafe { value.snapshot_handle() })
                        .collect::<Vec<_>>();
                    let error = results.iter().find_map(|x| match x {
                        SharedOutcome::Err(e) => Some(Self::load_failure(e)),
                        _ => None,
                    });
                    if let Some(error) = error {
                        self.fail(&mut e, &mut n, error, def, now, out)?
                    } else {
                        let values = results
                            .into_iter()
                            .map(|x| match x {
                                SharedOutcome::Ok(d) => (*d).clone(),
                                _ => unreachable!(),
                            })
                            .collect::<Vec<_>>();
                        let data = def.join(n.step, &n.data, &values);
                        let next = n.continuation.into_option();
                        self.advance(def, &mut e, &mut n, data, next, now, out)?
                    }
                }
            }
            Phase::Ready => {
                let kind = def.kind(n.step);
                if matches!(kind, NodeKind::Local | NodeKind::Remote) {
                    if n.task.is_none() {
                        let policy = def.policy(n.step);
                        n.task = (Some(Task {
                            key: Self::key(self.namespace, &e, &n),
                            input: n.data.share(),
                            safety: policy.safety,
                            safe_until: (def.safe_until(n.step, &n.data)).into(),
                            retries: [0; 16],
                            attempt: 0,
                            uncertain: false,
                            reply: (None).into(),
                            request: (None).into(),
                            handler: false,
                            external: (None).into(),
                            next: (None).into(),
                            resolved_through: 0,
                        }))
                        .into();
                    }
                    if !Self::replay_allowed(&n, now) {
                        let uncertain = n.task.as_ref().unwrap().uncertain;
                        self.blocked(
                            &mut e,
                            &mut n,
                            if uncertain {
                                BlockReason::Unknown
                            } else {
                                BlockReason::RetryExhausted
                            },
                            now,
                        )?;
                        self.save_node(&e, n)?;
                        self.save_execution(e)?;
                        return Ok(());
                    }
                    let t = n.task.as_ref().unwrap();
                    if kind == NodeKind::Remote && (t.request.is_some() || t.handler) {
                        n.phase = Phase::QueuedCall;
                        self.queue_call(&e, &n)?;
                        self.save_node(&e, n)?;
                        self.save_execution(e)?;
                        return Ok(());
                    }
                    if kind == NodeKind::Remote && t.reply.is_some() {
                        let t = n.task.as_mut().unwrap();
                        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                        self.trace(&mut e, &n, EventKind::AttemptStarted, now)?;
                        n.phase = Phase::Received;
                        let removed = self.consume(&mut e, &mut n, def, now, out)?;
                        if !removed {
                            self.save_node(&e, n)?;
                        }
                        self.save_execution(e)?;
                        return Ok(());
                    }
                    if kind == NodeKind::Local {
                        let t = n.task.as_mut().unwrap();
                        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                        self.trace(&mut e, &n, EventKind::AttemptStarted, now)?;
                    }
                }
                let context = self.context(&e, &n, def, now)?;
                let input = n.data.clone();
                match def.step(n.step, &input, &context) {
                    Step::Next { node, data } => {
                        self.advance(def, &mut e, &mut n, data, Some(node), now, out)?
                    }
                    Step::Succeed(data) => {
                        self.advance(def, &mut e, &mut n, data, None, now, out)?
                    }
                    Step::Fail(error) => {
                        if !Self::error_fits(def, &error, self.settings.max_error_bytes) {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                            false
                        } else {
                            self.fail(&mut e, &mut n, Failure::App(error), def, now, out)?
                        }
                    }
                    Step::Local { reply, next } => {
                        let fits = match &reply {
                            Known::Ok(d) => Self::data_fits(def, d, self.settings.max_data_bytes),
                            Known::Err(e) => {
                                Self::error_fits(def, e, self.settings.max_error_bytes)
                            }
                        };
                        if !fits {
                            if let Some(t) = n.task.as_mut() {
                                t.uncertain = true;
                            }
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                            false
                        } else {
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated local node kind mismatch"))?;
                            t.next = (next).into();
                            t.reply = (Some(match reply {
                                Known::Ok(d) => SharedOutcome::Ok(SavedPayload::new(d)),
                                Known::Err(e) => SharedOutcome::Err(Failure::App(SavedPayload::new(e))),
                            }))
                            .into();
                            n.phase = Phase::Received;
                            self.consume(&mut e, &mut n, def, now, out)?
                        }
                    }
                    Step::Handler { next } => {
                        let t = n
                            .task
                            .as_mut()
                            .ok_or(Error::Corrupt("generated handler kind mismatch"))?;
                        t.handler = true;
                        t.next = (next).into();
                        n.phase = Phase::QueuedCall;
                        self.queue_call(&e, &n)?;
                        false
                    }
                    Step::Remote { request, next } => {
                        let size = F::DATA_BYTES
                            .map_or_else(|| input.payload_bytes(), |size| size(&input))
                            .saturating_add(request.payload_bytes());
                        if request.route.len() > 128
                            || request.args.len() > 65536
                            || size > self.settings.max_data_bytes as usize
                        {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                        } else {
                            let coordinated = request.transport == Transport::Reactor;
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated remote node kind mismatch"))?;
                            t.request = (Some(SavedRc::new(request.retain()))).into();
                            t.next = (next).into();
                            n.phase = Phase::QueuedCall;
                            if coordinated {
                                new_coordinated = Some(Self::work(&e, &n));
                            } else {
                                self.queue_call(&e, &n)?;
                            }
                        }
                        false
                    }
                    Step::RemoteReply { reply, next } => {
                        let fits = match &reply {
                            Reply::Ok(d) | Reply::Resolved(Known::Ok(d)) => {
                                Self::data_fits(def, d, self.settings.max_data_bytes)
                            }
                            Reply::Err(e) | Reply::Resolved(Known::Err(e)) => {
                                Self::error_fits(def, e, self.settings.max_error_bytes)
                            }
                            Reply::Unknown => true,
                        };
                        if !fits {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                            false
                        } else {
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated remote node kind mismatch"))?;
                            t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                            t.next = (next).into();
                            t.reply = (Some(match reply {
                                Reply::Ok(d) | Reply::Resolved(Known::Ok(d)) => {
                                    SharedOutcome::Ok(SavedPayload::new(d))
                                }
                                Reply::Err(e) | Reply::Resolved(Known::Err(e)) => {
                                    SharedOutcome::Err(Failure::App(SavedPayload::new(e)))
                                }
                                Reply::Unknown => {
                                    t.uncertain = t.safety != Safety::ReadOnly;
                                    SharedOutcome::Err(Failure::Unknown)
                                }
                            }))
                            .into();
                            self.trace(&mut e, &n, EventKind::AttemptStarted, now)?;
                            n.phase = Phase::Received;
                            self.consume(&mut e, &mut n, def, now, out)?
                        }
                    }
                    Step::Wait { until, next, data } => {
                        if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                        } else {
                            n.data = SavedPayload::new(data);
                            n.continuation = (next).into();
                            n.phase = Phase::Waiting;
                            n.wake =
                                (Some(self.wake(until, Wake::Node(Self::work(&e, &n)))?)).into();
                            self.trace(&mut e, &n, EventKind::Waiting, now)?;
                        }
                        false
                    }
                    Step::Await { producer, next } => {
                        n.producer = (Some(producer)).into();
                        n.continuation = (next).into();
                        n.phase = Phase::Awaiting;
                        self.trace(&mut e, &n, EventKind::Waiting, now)?;
                        false
                    }
                    Step::Parallel { branches, next } => {
                        let count = branches.len();
                        if e.nodes.read(self.access)?.len().saturating_add(count)
                            > self.settings.max_nodes as usize
                        {
                            self.fail(&mut e, &mut n, Failure::Capacity, def, now, out)?
                        } else if branches
                            .iter()
                            .any(|(_, d)| !Self::data_fits(def, d, self.settings.max_data_bytes))
                        {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now)?;
                            false
                        } else {
                            let mut children = Vec::with_capacity(count);
                            for (index, (step, data)) in branches.into_iter().enumerate() {
                                let id = e.next_node;
                                e.next_node = e.next_node.checked_add(1).ok_or(Error::Overflow)?;
                                let mut child = Self::node(
                                    id,
                                    step,
                                    SavedPayload::new(data),
                                    Some(Parent {
                                        node: n.id,
                                        branch: index as u32,
                                    }),
                                );
                                self.trace(&mut e, &child, EventKind::Entered, now)?;
                                Self::queue(&e, &mut child, out);
                                self.save_node(&e, child)?;
                                children.push(id);
                            }
                            n.children = (Some(SharedSlice::copy_from_slice(&children))).into();
                            n.results =
                                (Some(NyxusCell::new(SavedMap::new()))).into();
                            n.remaining = count as u32;
                            n.continuation = (next).into();
                            n.phase = Phase::Joining;
                            if count == 0 {
                                Self::queue(&e, &mut n, out);
                            }
                            false
                        }
                    }
                }
            }
            _ => false,
        };
        if !removed {
            self.save_node(&e, n)?;
        }
        self.save_execution(e)?;
        if let Some(work) = new_coordinated {
            self.schedule_coordinated(work, def, now, out)?;
        }
        Ok(())
    }
    fn pop_due(state: &mut State<D, E>, now: u64) -> Option<(WakeKey, Wake)> {
        match state.wakes.first_key_value() {
            Some((key, _)) if key.at <= now => state.wakes.pop_first(),
            _ => None,
        }
    }
    fn run_wake(&self, key: WakeKey, wake: Wake, now: u64) -> Result<()> {
        match wake {
            Wake::Expire(id) => self.forget_inner(id)?,
            Wake::Node(work) => self.wake_node(work, key, now)?,
        }
        Ok(())
    }
    /// Drain one due deadline before any addressed completion or ready task.
    pub fn run_due(&self, now: u64) -> Result<bool> {
        let due = {
            let mut state = self.write_state()?;
            Self::pop_due(&mut state, now)
        };
        let Some((key, wake)) = due else {
            return Ok(false);
        };
        self.run_wake(key, wake, now)?;
        Ok(true)
    }
    /// One bounded interpreter work item. Native launch tickets must be sent
    /// after this method returns; no heap borrow survives a handler or await.
    pub fn run_one<F: Definition<Data = D, Error = E>>(&self, def: &F, now: u64) -> Result<Run> {
        self.engine.bind_definition::<F>()?;
        self.run_one_prepared(def, now).map(Started::materialize)
    }
    /// The shared driver consumes this internal preparation synchronously. It
    /// materializes owned native DTOs before a launch can leave the Store scope.
    pub(crate) fn run_one_prepared<F: Definition<Data = D, Error = E>>(&self, def: &F, now: u64) -> Result<Started> {
        // Due selection, lane choice and FIFO front/pop inspect one state
        // borrow. Release it before running any application definition.
        enum Turn {
            Due(WakeKey, Wake),
            Ready(Work),
            Call(Work, bool),
            Idle,
        }
        let turn = {
            let mut state = self.write_state()?;
            if let Some((key, wake)) = Self::pop_due(&mut state, now) {
                Turn::Due(key, wake)
            } else {
                let logical = state.logical_calls < self.settings.max_concurrent;
                let native = logical
                    && !state.calls.is_empty()
                    && state.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64)
                    && self.runtime.can_start(true)?;
                let coordinated =
                    logical && !state.coordinated.is_empty() && self.runtime.can_start(false)?;
                let selected = if state.prefer_coordinated && coordinated {
                    Some(true)
                } else if native {
                    Some(false)
                } else if coordinated {
                    Some(true)
                } else {
                    None
                };
                if let Some(coordinated) = selected {
                    let work = if coordinated {
                        state.coordinated.front().copied()
                    } else {
                        state.calls.front().copied()
                    };
                    work.map_or(Turn::Idle, |work| Turn::Call(work, coordinated))
                } else {
                    state.ready.pop_front().map_or(Turn::Idle, Turn::Ready)
                }
            }
        };
        match turn {
            Turn::Due(key, wake) => {
                self.run_wake(key, wake, now)?;
                Ok(Started::Progress)
            }
            Turn::Ready(work) => {
                let mut out = ReadyQueue::new();
                self.process(work, def, now, &mut out)?;
                self.flush(&mut out)?;
                Ok(Started::Progress)
            }
            Turn::Call(work, coordinated) => self.start_call(work, def, now, Some(coordinated)),
            Turn::Idle => Ok(Started::Idle),
        }
    }
    fn pop_call(&self, queued: Option<bool>) -> Result<()> {
        if let Some(coordinated) = queued {
            let field = if coordinated {
                State::<D, E>::FIELDS.coordinated
            } else {
                State::<D, E>::FIELDS.calls
            };
            self.state.field(field).write()?.pop_front();
        }
        Ok(())
    }
    /// Both FIFO selection and newly prepared coordinated admission use the
    /// same replay, attempt, deadline, publication and accounting transition.
    fn start_call<F: Definition<Data = D, Error = E>>(
        &self,
        work: Work,
        def: &F,
        now: u64,
        queued: Option<bool>,
    ) -> Result<Started> {
        let Some(mut e) = self.execution(work.execution)? else {
            self.pop_call(queued)?;
            return Ok(Started::Progress);
        };
        let Some(mut n) = self.node_entry(&e, work.node)? else {
            self.pop_call(queued)?;
            return Ok(Started::Progress);
        };
        if e.version != F::VERSION
            || e.signature.into_option() != F::SIGNATURE
            || !matches!(e.status, SharedStatus::Running)
            || n.visit != work.visit
            || n.phase != Phase::QueuedCall
        {
            self.pop_call(queued)?;
            return Ok(Started::Progress);
        }
        if !Self::replay_allowed(&n, now) {
            self.pop_call(queued)?;
            let uncertain = n.task.as_ref().unwrap().uncertain;
            self.blocked(
                &mut e,
                &mut n,
                if uncertain {
                    BlockReason::Unknown
                } else {
                    BlockReason::RetryExhausted
                },
                now,
            )?;
            self.save_node(&e, n)?;
            self.save_execution(e)?;
            return Ok(Started::Progress);
        }
        let task = n.task.as_ref().unwrap();
        let handler = task.handler;
        // SAFETY: preparation remains synchronous and the published task owns
        // this immutable request throughout Started's private lifetime.
        let request = task.request.as_ref().map(|request| unsafe { request.snapshot_handle() });
        let native =
            handler || request.as_ref().expect("prepared request").transport != Transport::Reactor;
        let node = n.step;
        let available = {
            let s = self.read_state()?;
            s.logical_calls < self.settings.max_concurrent
                && (!native
                    || s.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64))
                && self.runtime.can_start(native)?
        };
        if !available {
            return Ok(Started::Idle);
        }
        self.pop_call(queued)?;
        // Publication completes before the adapter can enqueue or watch effects.
        let t = n.task.as_mut().unwrap();
        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
        t.reply = (None).into();
        let identity = CallIdentity {
            key: t.key,
            attempt: t.attempt,
        };
        n.phase = Phase::Calling;
        n.wake = (Some(self.wake(
            now.saturating_add(def.policy(n.step).timeout_millis.saturating_mul(1_000_000)),
            Wake::Node(work),
        )?))
        .into();
        let context = self.context(&e, &n, def, now)?;
        self.trace(&mut e, &n, EventKind::AttemptStarted, now)?;
        self.save_node(&e, n)?;
        self.save_execution(e)?;
        let mut s = self.write_state()?;
        s.logical_calls += 1;
        if native {
            s.active_calls += 1;
            s.physical.insert(identity);
        }
        if queued.is_some() {
            s.prefer_coordinated = native;
        }
        drop(s);
        self.runtime.started(native, identity)?;
        Ok(if handler {
            Started::Handler(HandlerTicket { context, node })
        } else {
            Started::Call {
                context,
                request: request.expect("prepared request"),
            }
        })
    }
    fn schedule_coordinated<F: Definition<Data = D, Error = E>>(
        &self,
        work: Work,
        def: &F,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<()> {
        let binding = self.runtime.coordinated::<E>(self.namespace)?;
        let eligible = {
            let s = self.read_state()?;
            s.coordinated.is_empty()
                && s.logical_calls < self.settings.max_concurrent
                && self.runtime.can_start(false)?
        };
        if let Some(binding) = binding.filter(|_| eligible) {
            match self.start_call(work, def, now, None)? {
                Started::Call { context, request } => {
                    let key = context.key;
                    let attempt = context.attempt;
                    let wake = binding.wake.clone();
                    if let Some(error) = self.request_reactor_prepared(
                        &binding.reactor.view(self.state.scope()),
                        &context,
                        &request,
                        Rc::new(move |_, address| {
                            wake(crate::driver::Target {
                                key,
                                attempt,
                                address,
                            })
                        }),
                        now,
                    )? {
                        self.apply_reply_to::<true>(
                            &context,
                            Reply::Err((binding.send_error)(error)),
                            now,
                            Some(out),
                        )?;
                    }
                    return Ok(());
                }
                Started::Progress => return Ok(()),
                Started::Idle => {}
                Started::Handler(_) => unreachable!("new Reactor request is not a handler"),
            }
        }
        self.state.field(State::<D, E>::FIELDS.coordinated).write()?.push_back(work);
        Ok(())
    }
    fn wake_node(&self, work: Work, key: WakeKey, now: u64) -> Result<()> {
        let Some(mut e) = self.execution(work.execution)? else {
            return Ok(());
        };
        let Some(mut n) = self.node_entry(&e, work.node)? else {
            return Ok(());
        };
        if n.visit != work.visit
            || n.wake.into_option() != Some(key)
            || !matches!(e.status, SharedStatus::Running)
        {
            return Ok(());
        }
        n.wake = (None).into();
        let mut unresolved = false;
        match n.phase {
            Phase::Calling => {
                self.logical_finished()?;
                let t = n.task.as_mut().unwrap();
                t.uncertain = t.safety != Safety::ReadOnly;
                t.reply = (Some(SharedOutcome::Err(Failure::Timeout))).into();
                unresolved = t.external.is_some();
                n.phase = Phase::Received;
            }
            Phase::RetryWait => n.phase = Phase::Ready,
            Phase::Waiting => {}
            _ => return Ok(()),
        }
        let mut out = ReadyQueue::new();
        self.trace(&mut e, &n, EventKind::Received, now)?;
        if unresolved {
            self.blocked(&mut e, &mut n, BlockReason::Unknown, now)?;
        } else {
            Self::queue(&e, &mut n, &mut out);
        }
        self.save_node(&e, n)?;
        self.save_execution(e)?;
        self.flush(&mut out)?;
        Ok(())
    }
    fn logical_finished(&self) -> Result<()> {
        let mut logical = self.state.field(State::<D, E>::FIELDS.logical_calls).write()?;
        *logical = logical.checked_sub(1).expect("balanced engine logical call");
        drop(logical);
        self.runtime.replied()?;

        Ok(())
    }
    pub fn physical_exit(&self, ticket: &CallTicket) -> Result<bool> {
        self.exit_physical(&ticket.context)
    }
    pub fn handler_exit(&self, ticket: &HandlerTicket) -> Result<bool> {
        self.exit_physical(&ticket.context)
    }
    fn exit_physical(&self, context: &Context) -> Result<bool> {
        let identity = CallIdentity {
            key: context.key,
            attempt: context.attempt,
        };
        let mut s = self.write_state()?;
        if !s.physical.remove(&identity) {
            return Ok(false);
        }
        s.active_calls = s
            .active_calls
            .checked_sub(1)
            .expect("balanced physical call");
        drop(s);
        self.runtime.released(identity)?;
        self.changed();
        Ok(true)
    }
    /// A synchronous nonowning projection of the immutable request. The
    /// adapter shares its body only after this exact task/attempt is validated.
    pub(crate) fn reactor_request(&self, ticket: &CallTicket) -> Result<SavedRc<SavedRequest>> {
        self.inspect_key(ticket.context.key, |execution, node| {
            let task = node.task.as_ref().ok_or(Error::InvalidInput("stale Reactor launch ticket"))?;
            let request = task.request.as_ref().ok_or(Error::InvalidInput("handler sent through Reactor adapter"))?;
            if !matches!(execution.status, SharedStatus::Running)
                || node.phase != Phase::Calling
                || task.key != ticket.context.key
                || task.attempt != ticket.context.attempt
                || task.external.is_some()
            {
                return Err(Error::InvalidInput("stale Reactor launch ticket"));
            }
            if request.transport != Transport::Reactor {
                return Err(Error::InvalidInput("native task sent through Reactor adapter"));
            }
            // SAFETY: this handle adds no edge and is consumed synchronously
            // by request_reactor while the saved task still owns the request.
            Ok(unsafe { request.snapshot_handle() })
        })?.ok_or(Error::InvalidInput("stale Reactor launch ticket"))?
    }
    pub fn attach_address(&self, ticket: &CallTicket, address: ExternalAddress) -> Outcome<()> {
        if ticket.request.transport() != Transport::Reactor {
            return Ok(Err(Problem::StaleKey));
        }
        self.attach_reactor_address(&ticket.context, address)
    }
    pub(crate) fn attach_reactor_address(&self, context: &Context, address: ExternalAddress) -> Outcome<()> {
        Ok(self
            .edit_key(context.key, |_, node| {
                let task = node
                    .task
                    .as_mut()
                    .ok_or(Error::Corrupt("address without task"))?;
                Ok(
                    if task.attempt != context.attempt
                        || task.external.is_some()
                    {
                        Err(Problem::StaleKey)
                    } else {
                        task.external = Some(address).into();
                        Ok(())
                    },
                )
            })?
            .unwrap_or(Err(Problem::StaleKey)))
    }
    pub fn clear_address(&self, key: Key, address: ExternalAddress) -> Result<bool> {
        Ok(self
            .edit_key(key, |_, node| {
                let Some(task) = node.task.as_mut() else {
                    return Ok(false);
                };
                if task.external.into_option() != Some(address) {
                    return Ok(false);
                }
                task.external = None.into();
                Ok(true)
            })?
            .unwrap_or(false))
    }
    pub fn reply(&self, ticket: &CallTicket, reply: Reply<D, E>, now: u64) -> Result<bool> {
        self.apply_reply(&ticket.context, reply, now)
    }
    pub fn handler_reply(
        &self,
        ticket: &HandlerTicket,
        reply: Reply<D, E>,
        now: u64,
    ) -> Result<bool> {
        self.apply_reply(&ticket.context, reply, now)
    }
    pub fn prepare_handler<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        ticket: &HandlerTicket,
        sink: ReplySink<D, E>,
    ) -> Result<HandlerFuture> {
        let Some((_, n)) = self.locate_key(ticket.context.key)? else {
            return Err(Error::Corrupt("handler launch lost its task"));
        };
        let task = n
            .task
            .as_ref()
            .ok_or(Error::Corrupt("handler launch missing task"))?;
        if !task.handler || task.attempt != ticket.context.attempt || n.phase != Phase::Calling {
            return Err(Error::Corrupt("stale handler launch"));
        }
        def.handler(ticket.node, (*task.input).clone(), ticket.context, sink)
            .ok_or(Error::Corrupt("generated handler missing future"))
    }
    pub(crate) fn apply_reply(&self, context: &Context, reply: Reply<D, E>, now: u64) -> Result<bool> {
        self.apply_reply_to::<true>(context, reply, now, None)
    }
    fn apply_reply_to<const CHECK_SIZE: bool>(
        &self,
        context: &Context,
        reply: Reply<D, E>,
        now: u64,
        inline: Option<&mut ReadyQueue<Work>>,
    ) -> Result<bool> {
        let positive = matches!(reply, Reply::Ok(_) | Reply::Resolved(Known::Ok(_)));
        let resolved = matches!(reply, Reply::Resolved(_));
        let Some((calling, wake, mut uncertain, safety, attempt)) = self
            .inspect_key(context.key, |e, n| {
                let t = n.task.as_ref()?;
                if t.key != context.key
                    || context.attempt <= t.resolved_through
                    || !matches!(e.status, SharedStatus::Running)
                    || matches!(t.reply.as_ref(), Some(SharedOutcome::Ok(_)))
                    || (!positive
                        && (context.attempt != t.attempt
                            || (n.phase != Phase::Calling && !resolved)))
                {
                    return None;
                }
                Some((
                    n.phase == Phase::Calling,
                    n.wake.into_option(),
                    t.uncertain,
                    t.safety,
                    t.attempt,
                ))
            })?
            .flatten()
        else {
            return Ok(false);
        };
        if calling {
            self.logical_finished()?;
        }
        if let Some(wake) = wake {
            self.state.field(State::<D, E>::FIELDS.wakes).write()?.remove(&wake);
        }
        // The configured pure bound may read this engine again. Accounting
        // has changed, but the stored Node is still old; no guard crosses it.
        // Explicit resolution already checked once before changing accounting.
        let fits = !CHECK_SIZE || match &reply {
            Reply::Ok(data) | Reply::Resolved(Known::Ok(data)) => {
                self.callback_data_fits(data)
            }
            Reply::Err(error) | Reply::Resolved(Known::Err(error)) => {
                self.callback_error_fits(error)
            }
            Reply::Unknown => true,
        };
        if !fits {
            self.edit_traced_key(context.key, EventKind::Blocked, now, |_, node| {
                node.task.as_mut().expect("validated reply task").uncertain = true;
                node.wake = None.into();
                node.phase = Phase::Blocked(BlockReason::StorageLimit);
            })?
            .ok_or(Error::Corrupt("reply task changed during pure size check"))?;
            return Ok(true);
        }
        // Construct or discard application values before borrowing saved rows.
        let outcome = match reply {
            Reply::Ok(data) => {
                uncertain = false;
                SharedOutcome::Ok(SavedPayload::new(data))
            }
            Reply::Err(error) => {
                if uncertain {
                    SharedOutcome::Err(Failure::Unknown)
                } else {
                    SharedOutcome::Err(Failure::App(SavedPayload::new(error)))
                }
            }
            Reply::Unknown => {
                uncertain = safety != Safety::ReadOnly;
                SharedOutcome::Err(Failure::Unknown)
            }
            Reply::Resolved(known) => {
                uncertain = false;
                match known {
                    Known::Ok(data) => SharedOutcome::Ok(SavedPayload::new(data)),
                    Known::Err(error) => SharedOutcome::Err(Failure::App(SavedPayload::new(error))),
                }
            }
        };
        // Keep ownership outside the edit closure too: if a history loan fails,
        // the fresh application value must drop after the outer row guards.
        let mut outcome = Some(outcome);
        let mut out = ReadyQueue::new();
        let displaced = self
            .edit_traced_key(context.key, EventKind::Received, now, |execution, node| {
                let task = node.task.as_mut().expect("validated reply task");
                task.uncertain = uncertain;
                if resolved {
                    task.resolved_through = attempt;
                }
                let displaced = std::mem::replace(&mut task.reply, outcome.take().into());
                node.wake = None.into();
                node.phase = Phase::Received;
                Self::queue(execution, node, &mut out);
                displaced
            })?
            .ok_or(Error::Corrupt("reply task changed during pure size check"))?;
        // An application error/data destructor can reenter services. Its last
        // owner is released only after the callback-free row edit has ended.
        cdk_rsx_common::hylix::retire(displaced);
        if let Some(inline) = inline {
            while let Some(work) = out.pop_front() {
                inline.push_back(work);
            }
        } else {
            self.flush(&mut out)?;
        }
        self.changed();
        Ok(true)
    }
    pub fn receive<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        ticket: &CallTicket,
        bytes: &[u8],
        now: u64,
    ) -> Result<bool> {
        self.engine.bind_definition::<F>()?;
        let Some((step, input)) = self
            .inspect_key(ticket.context.key, |e, n| {
                if e.version != F::VERSION || e.signature.into_option() != F::SIGNATURE {
                    return None;
                }
                n.task.as_ref().map(|task| (n.step, task.input.clone()))
            })?
            .flatten()
        else {
            return Ok(false);
        };
        let reply = def.reply(step, &input, bytes, &ticket.context);
        self.reply(ticket, reply, now)
    }
    pub fn receive_address<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        target: crate::driver::Target,
        now: u64,
    ) -> Result<bool> {
        self.engine.bind_definition::<F>()?;
        let Some((step, input, mut context, next_key)) = self
            .inspect_key(target.key, |e, n| {
                if !matches!(e.status, SharedStatus::Running)
                    || e.version != F::VERSION
                    || e.signature.into_option() != F::SIGNATURE
                {
                    return None;
                }
                let task = n.task.as_ref()?;
                if task.key != target.key
                    || task.attempt != target.attempt
                    || task.external.into_option()
                        != Some(ExternalAddress {
                            canister: target.address.canister,
                            id: target.address.id,
                        })
                    || task.request.is_none()
                {
                    return None;
                }
                Some((
                    n.step,
                    task.input.clone(),
                    Context {
                        key: task.key,
                        attempt: task.attempt,
                        now,
                        call_timeout_millis: 0,
                        next_event: None,
                    },
                    Self::key(self.namespace, e, n),
                ))
            })?
            .flatten()
        else {
            return Ok(false);
        };
        let Some(outcome) = reactor.result(target.address)? else {
            return Ok(false);
        };
        // The original mapper still sees the original mailbox and saved node.
        // Policy, next-event and mapping all execute after releasing row loans.
        context.call_timeout_millis = def.policy(step).call_timeout_millis;
        if def.next_event(step) {
            context.next_event = Some(Key {
                visit: next_key.visit.checked_add(1).ok_or(Error::Overflow)?,
                ..next_key
            });
        }
        let reply = match outcome {
            cdk_rsx_reactor::Outcome::Reply(bytes) => def.reply(step, &input, &bytes, &context),
            cdk_rsx_reactor::Outcome::Expired => Reply::Unknown,
        };
        let accepted = self.apply_reply(&context, reply, now)?;
        reactor.take_result(target.address)?;
        self.clear_address(
            target.key,
            ExternalAddress {
                canister: target.address.canister,
                id: target.address.id,
            },
        )?;
        Ok(accepted)
    }
    pub fn signal<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        key: Key,
        producer: Principal,
        bytes: &[u8],
        now: u64,
    ) -> Outcome<()> {
        let (mut e, mut n) = match self.locate_visit(key)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        if !matches!(e.status, SharedStatus::Running)
            || e.version != F::VERSION
            || e.signature.into_option() != F::SIGNATURE
            || key.version != e.version
        {
            return Ok(Err(Problem::StaleKey));
        }
        if def.kind(n.step) != NodeKind::Await {
            return Ok(Err(Problem::InvalidEvent));
        }
        if def.event_source(n.step, &n.data) != Some(producer) {
            return Ok(Err(Problem::InvalidEvent));
        }
        if n.phase == Phase::Ready {
            return Ok(Err(Problem::Pending));
        }
        if n.phase != Phase::Awaiting {
            return Ok(Err(Problem::StaleKey));
        }
        let Some(data) = def.event(n.step, &n.data, producer, bytes) else {
            return Ok(Err(Problem::InvalidEvent));
        };
        if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
            return Ok(Err(Problem::PayloadTooLarge));
        }
        let mut out = ReadyQueue::new();
        let next = n.continuation.into_option();
        let removed = self.advance(def, &mut e, &mut n, data, next, now, &mut out)?;
        if !removed {
            self.save_node(&e, n)?;
        }
        self.save_execution(e)?;
        self.flush(&mut out)?;
        self.changed();
        Ok(Ok(()))
    }
    fn resume_node(
        &self,
        e: &Execution<D, E>,
        mut n: Node<D, E>,
        out: &mut ReadyQueue<Work>,
    ) -> Result<()> {
        n.task.as_mut().unwrap().retries = [0; 16];
        n.phase = Phase::Ready;
        Self::queue(e, &mut n, out);
        self.save_node(e, n)?;

        Ok(())
    }
    pub fn resume(&self, key: Key, now: u64) -> Outcome<()> {
        let (e, n) = match self.locate_visit(key)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        if let Err(p) = self.retry_candidate(&e, &n, key, now) {
            return Ok(Err(p));
        }
        let mut out = ReadyQueue::new();
        self.resume_node(&e, n, &mut out)?;
        self.flush(&mut out)?;
        self.changed();
        Ok(Ok(()))
    }
    pub fn retry_execution(&self, id: u64, now: u64) -> Outcome<()> {
        let Some(e) = self.execution(id)? else {
            return Ok(Err(Problem::Missing));
        };
        if !matches!(e.status, SharedStatus::Running) {
            return Ok(Err(Problem::StaleKey));
        }
        let nodes = e
            .nodes
            .read(self.access)?
            .values()
            .filter(|n| matches!(n.phase, Phase::Blocked(_)))
            .map(|value| unsafe { value.snapshot_handle() })
            .collect::<Vec<_>>();
        for n in &nodes {
            let key = n
                .task
                .as_ref()
                .map_or(Self::key(self.namespace, &e, &n), |t| t.key);
            if let Err(p) = self.retry_candidate(&e, n, key, now) {
                return Ok(Err(p));
            }
        }
        if nodes.is_empty() {
            return Ok(Err(Problem::NotBlocked));
        }
        let mut out = ReadyQueue::new();
        for n in nodes {
            self.resume_node(&e, n, &mut out)?;
        }
        self.flush(&mut out)?;
        self.changed();
        Ok(Ok(()))
    }
    pub fn resolve(&self, key: Key, result: Known<D, E>, now: u64) -> Outcome<()> {
        let (context, _) = match self.resolution_task(key, now)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        let fits = match &result {
            Known::Ok(d) => self.callback_data_fits(d),
            Known::Err(e) => self.callback_error_fits(e),
        };
        if !fits {
            return Ok(Err(Problem::PayloadTooLarge));
        }
        Ok(
            if self.apply_reply_to::<false>(&context, Reply::Resolved(result), now, None)? {
                Ok(())
            } else {
                Err(Problem::StaleKey)
            },
        )
    }
    pub fn forget_execution(&self, id: u64) -> Outcome<()> {
        let Some(e) = self.execution(id)? else {
            return Ok(Err(Problem::Missing));
        };
        if matches!(e.status, SharedStatus::Running) {
            return Ok(Err(Problem::Pending));
        }
        self.forget_inner(id)?;
        self.changed();
        Ok(Ok(()))
    }
    fn forget_inner(&self, id: u64) -> Result<()> {
        let removed = {
            let mut state = self.write_state()?;
            let Some(execution) = state.executions.get(&id) else {
                return Ok(());
            };
            if matches!(execution.status, SharedStatus::Running) {
                return Ok(());
            }
            let expiry = execution.expiry.into_option();
            drop(execution);
            if let Some(key) = expiry {
                state.wakes.remove(&key);
            }
            let removed = state.executions.remove(&id);
            state.results.remove(&id);
            removed
        };
        if let Some(removed) = removed {
            cdk_rsx_common::hylix::retire(removed);
        }
        Ok(())
    }
}
