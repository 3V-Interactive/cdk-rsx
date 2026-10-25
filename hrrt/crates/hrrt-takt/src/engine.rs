use crate::ready::ReadyQueue;
use crate::{runtime::Runtime, state::*, types::*};
use hrrt_common::{Error, PayloadSize, Result};
use hrrt_reactor::{WorkPriority, scheduler::Readiness};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};

pub struct Engine<D, E> {
    namespace: u64,
    settings: Settings,
    state: RefCell<State<D, E>>,
    runtime: Rc<Runtime>,
}
#[derive(Clone, Debug)]
pub struct CallTicket {
    pub context: Context,
    pub request: Rc<Request>,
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

impl<D: PayloadSize + Clone, E: PayloadSize + Clone + 'static> Engine<D, E> {
    pub fn new(namespace: u64, settings: Settings, runtime: Rc<Runtime>) -> Result<Self> {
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
            state: RefCell::new(State::default()),
            runtime,
        })
    }
    fn execution(&self, id: u64) -> Option<Execution<D, E>> {
        self.state.borrow().executions.get(&id).cloned()
    }
    fn node_entry(e: &Execution<D, E>, id: u32) -> Option<Node<D, E>> {
        e.nodes.borrow().get(&id).cloned()
    }
    fn save_execution(&self, e: Execution<D, E>) {
        self.state.borrow_mut().executions.insert(e.id, e);
    }
    fn save_node(e: &Execution<D, E>, n: Node<D, E>) {
        e.nodes.borrow_mut().insert(n.id, n);
    }
    fn shared_failure(failure: Failure<E>) -> Failure<Rc<E>> {
        match failure {
            Failure::App(e) => Failure::App(Rc::new(e)),
            Failure::Unknown => Failure::Unknown,
            Failure::Timeout => Failure::Timeout,
            Failure::Capacity => Failure::Capacity,
        }
    }
    fn load_failure(failure: &Failure<Rc<E>>) -> Failure<E> {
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
        let keys = self
            .state
            .borrow()
            .executions
            .range(from.unwrap_or(0)..)
            .take(limit + 1)
            .map(|(&k, _)| k)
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
        let Some(e) = self.execution(id) else {
            return Ok(None);
        };
        let nodes = e
            .nodes
            .borrow()
            .values()
            .map(|n| NodeSnapshot {
                key: Self::key(self.namespace, &e, n),
                operation_key: n.task.as_ref().map(|t| t.key),
                parent: n.parent.map(|p| (p.node, p.branch)),
                children: n.children.as_deref().unwrap_or_default().to_vec(),
                remaining: n.remaining,
                failure: n.task.as_ref().and_then(|t| match &t.reply {
                    Some(SharedOutcome::Err(e)) => Some(Self::load_failure(e)),
                    _ => None,
                }),
                confirmed_success: n
                    .task
                    .as_ref()
                    .is_some_and(|t| matches!(t.reply, Some(SharedOutcome::Ok(_)))),
                step: n.step,
                data: (*n.data).clone(),
                phase: n.phase,
                attempt: n.task.as_ref().map_or(0, |t| t.attempt),
                uncertain: n.task.as_ref().is_some_and(|t| t.uncertain),
                wake_at: n.wake.map(|w| w.at),
                external: n.task.as_ref().and_then(|t| t.external),
                request: n.task.as_ref().and_then(|t| t.request.as_deref()).cloned(),
            })
            .collect();
        Ok(Some(Snapshot {
            id: e.id,
            version: e.version,
            input: (*e.input).clone(),
            status: Self::load_status(&e.status),
            created_at: e.created_at,
            finished_at: e.finished_at,
            expires_at: e.expiry.map(|k| k.at),
            nodes,
        }))
    }
    pub fn status(&self, id: u64, now: u64) -> Result<Option<Snapshot<D, E>>> {
        Ok(self
            .snapshot(id)?
            .filter(|e| e.expires_at.is_none_or(|at| now < at)))
    }
    pub fn configure_tracing(&self, enabled: bool) -> Result<()> {
        self.runtime.configure_tracing(self.namespace, enabled);
        Ok(())
    }
    pub fn tracing(&self, id: u64) -> Result<Option<(bool, u64)>> {
        Ok(self
            .execution(id)
            .map(|e| (e.history.is_some(), e.trace_generation)))
    }
    pub fn runtime_handle(&self) -> Rc<Runtime> {
        self.runtime.clone()
    }
    pub fn namespace(&self) -> Result<u64> {
        Ok(self.namespace)
    }
    pub fn pending(&self) -> Result<u32> {
        Ok(self.state.borrow().pending)
    }
    pub fn physical_calls(&self) -> Result<u32> {
        Ok(self.state.borrow().active_calls)
    }
    pub fn deadline(&self) -> Result<Option<u64>> {
        Ok(self
            .state
            .borrow()
            .wakes
            .first_key_value()
            .map(|(k, _)| k.at))
    }
    pub fn has_ready(&self) -> Result<bool> {
        let s = self.state.borrow();
        Ok(!s.ready.is_empty()
            || (s.logical_calls < self.settings.max_concurrent
                && ((!s.calls.is_empty()
                    && s.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64)
                    && self.runtime.can_start(true))
                    || (!s.coordinated.is_empty() && self.runtime.can_start(false)))))
    }
    pub fn readiness(&self, now: u64) -> Result<Readiness<WorkPriority>> {
        let deadline = self.deadline()?;
        Ok(Readiness {
            priority: if self.has_ready()? || deadline.is_some_and(|at| at <= now) {
                Some(WorkPriority::Interactive)
            } else {
                None
            },
            deadline,
            backlog: u64::from(self.pending()?),
        })
    }
    pub fn history_metadata(&self, id: u64) -> Result<HistoryMetadata> {
        let Some(e) = self.execution(id) else {
            return Ok(HistoryMetadata::default());
        };
        let Some(history) = e.history else {
            return Ok(HistoryMetadata::default());
        };
        let history = history.borrow();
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
        let Some(e) = self.execution(id) else {
            return Ok(Vec::new());
        };
        Ok(e.history.map_or_else(Vec::new, |h| {
            h.borrow()
                .iter()
                .filter(|e| e.sequence >= from)
                .take(limit.min(128))
                .copied()
                .collect()
        }))
    }
    pub fn set_tracing(&self, id: u64, enabled: bool, now: u64) -> Outcome<()> {
        let Some(mut e) = self.execution(id) else {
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
        e.history =
            enabled.then(|| Rc::new(RefCell::new(VecDeque::with_capacity(e.history_capacity))));
        if enabled {
            let nodes = e.nodes.borrow().values().cloned().collect::<Vec<_>>();
            for n in nodes {
                self.trace(&mut e, &n, EventKind::Restored, now);
            }
        }
        self.save_execution(e);
        Ok(Ok(()))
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
    fn data_fits<F: Definition<Data = D, Error = E>>(def: &F, v: &D, max: u32) -> bool {
        def.data_bytes(v)
            .map_or_else(|| Self::fits(v, max), |n| n <= max as usize)
    }
    fn error_fits<F: Definition<Data = D, Error = E>>(def: &F, v: &E, max: u32) -> bool {
        def.error_bytes(v)
            .map_or_else(|| Self::fits(v, max), |n| n <= max as usize)
    }
    fn node(id: u32, step: u32, data: Rc<D>, parent: Option<Parent>) -> Node<D, E> {
        Node {
            id,
            parent,
            step,
            data,
            visit: 0,
            visit_finished: false,
            phase: Phase::Ready,
            task: None,
            wake: None,
            queued: false,
            continuation: None,
            producer: None,
            children: None,
            results: None,
            remaining: 0,
        }
    }
    fn changed(&self) {
        self.runtime.changed(self.namespace);
    }
    fn trace(&self, e: &mut Execution<D, E>, n: &Node<D, E>, kind: EventKind, now: u64) {
        self.runtime.record(kind);
        if let Some(history) = &e.history {
            let mut history = history.borrow_mut();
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
    }
    fn finish_visit(&self, e: &mut Execution<D, E>, n: &mut Node<D, E>, kind: EventKind, now: u64) {
        if !n.visit_finished {
            n.visit_finished = true;
            self.trace(e, n, kind, now);
        }
    }
    fn cancel_wake(&self, n: &mut Node<D, E>) {
        if let Some(k) = n.wake.take() {
            self.state.borrow_mut().wakes.remove(&k);
        }
    }
    fn wake(&self, at: u64, wake: Wake) -> Result<WakeKey> {
        let mut s = self.state.borrow_mut();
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
    fn flush(&self, out: &mut ReadyQueue<Work>) {
        let mut state = self.state.borrow_mut();
        match out {
            ReadyQueue::Inline(work) => {
                if let Some(work) = work.take() {
                    state.ready.push_back(work);
                }
            }
            ReadyQueue::Spilled(queue) => state.ready.append(queue),
        }
    }
    fn queue_call(&self, e: &Execution<D, E>, n: &Node<D, E>) {
        let t = n.task.as_ref().expect("queued task");
        let coordinated = !t.handler
            && t.request.as_ref().expect("prepared request").transport == Transport::Reactor;
        let mut s = self.state.borrow_mut();
        if coordinated {
            s.coordinated.push_back(Self::work(e, n));
        } else {
            s.calls.push_back(Self::work(e, n));
        }
    }
    fn blocked(&self, e: &mut Execution<D, E>, n: &mut Node<D, E>, reason: BlockReason, now: u64) {
        self.cancel_wake(n);
        n.phase = Phase::Blocked(reason);
        self.trace(e, n, EventKind::Blocked, now);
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
            self.blocked(e, n, BlockReason::StorageLimit, now);
            return Ok(false);
        }
        self.advance_shared(e, n, Rc::new(data), next, now, out)
    }
    fn advance_shared(
        &self,
        e: &mut Execution<D, E>,
        n: &mut Node<D, E>,
        data: Rc<D>,
        next: Option<u32>,
        now: u64,
        out: &mut ReadyQueue<Work>,
    ) -> Result<bool> {
        self.cancel_wake(n);
        if let Some(step) = next {
            self.finish_visit(e, n, EventKind::Completed, now);
            n.step = step;
            n.data = data;
            n.visit = n.visit.checked_add(1).ok_or(Error::Overflow)?;
            n.visit_finished = false;
            n.task = None;
            n.phase = Phase::Ready;
            n.queued = false;
            n.producer = None;
            n.continuation = None;
            n.children = None;
            n.results = None;
            n.remaining = 0;
            self.trace(e, n, EventKind::Entered, now);
            Self::queue(e, n, out);
            Ok(false)
        } else {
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
        self.cancel_wake(n);
        self.finish_visit(
            e,
            n,
            if matches!(result, SharedOutcome::Ok(_)) {
                EventKind::Completed
            } else {
                EventKind::Failed
            },
            now,
        );
        if let Some(link) = n.parent {
            let mut parent = Self::node_entry(e, link.node)
                .ok_or(Error::Corrupt("missing workflow join parent"))?;
            if parent
                .results
                .as_ref()
                .expect("joining results")
                .borrow()
                .contains_key(&link.branch)
            {
                return Err(Error::Corrupt("workflow branch completed twice"));
            }
            parent
                .results
                .as_ref()
                .expect("joining results")
                .borrow_mut()
                .insert(link.branch, result);
            parent.remaining = parent
                .remaining
                .checked_sub(1)
                .ok_or(Error::Corrupt("completed excess branch"))?;
            e.nodes.borrow_mut().remove(&n.id);
            if parent.remaining == 0 {
                Self::queue(e, &mut parent, out);
            }
            Self::save_node(e, parent);
        } else {
            let success = matches!(result, SharedOutcome::Ok(_));
            e.status = match result {
                SharedOutcome::Ok(d) => SharedStatus::Succeeded(d),
                SharedOutcome::Err(e) => SharedStatus::Failed(e),
            };
            e.finished_at = Some(now);
            e.nodes.borrow_mut().remove(&n.id);
            let mut s = self.state.borrow_mut();
            s.pending = s.pending.checked_sub(1).expect("balanced engine admission");
            let evict = if s.results.len() >= self.settings.max_results as usize {
                s.results.pop_first()
            } else {
                None
            };
            drop(s);
            if let Some(id) = evict {
                self.forget_inner(id);
            }
            self.runtime.finished(success);
            self.state.borrow_mut().results.insert(e.id);
            e.expiry = Some(self.wake(
                now.saturating_add(self.settings.result_retention_nanos),
                Wake::Expire(e.id),
            )?);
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
        self.finish_visit(e, n, EventKind::Failed, now);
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
        let next = task.next;
        let reply = task
            .reply
            .clone()
            .ok_or(Error::Corrupt("missing workflow reply"))?;
        match reply {
            SharedOutcome::Ok(data) => {
                if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
                    self.blocked(e, n, BlockReason::StorageLimit, now);
                    return Ok(false);
                }
                self.advance_shared(e, n, data, next, now, out)
            }
            SharedOutcome::Err(saved_failure) => {
                let failure = Self::load_failure(&saved_failure);
                if let Failure::App(error) = &failure {
                    if !Self::error_fits(def, error, self.settings.max_error_bytes) {
                        self.blocked(e, n, BlockReason::StorageLimit, now);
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
                        n.wake = Some(self.wake(at, Wake::Node(Self::work(e, n)))?);
                        self.trace(e, n, EventKind::RetryScheduled, now);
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
                    );
                    Ok(false)
                } else if selected.is_some() && policy.on_exhausted == Exhausted::Pause {
                    self.blocked(e, n, BlockReason::RetryExhausted, now);
                    Ok(false)
                } else {
                    self.finish_visit(e, n, EventKind::Failed, now);
                    if let Some((step, data)) = def.catch(n.step, &n.data, &failure) {
                        self.advance(def, e, n, data, Some(step), now, out)
                    } else {
                        self.complete(e, n, SharedOutcome::Err(saved_failure), now, out)?;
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
        if !Self::data_fits(def, &input, self.settings.max_data_bytes) {
            return Ok(Err(Problem::PayloadTooLarge));
        }
        if self.state.borrow().pending >= self.settings.max_pending || !self.runtime.can_admit() {
            return Ok(Err(Problem::Busy));
        }
        let id = {
            let mut s = self.state.borrow_mut();
            let id = s.next_id;
            s.next_id = s.next_id.checked_add(1).ok_or(Error::Overflow)?;
            s.pending += 1;
            id
        };
        let trace_capacity =
            self.runtime
                .trace_capacity(self.namespace, self.settings.trace_events) as usize;
        let input = Rc::new(input);
        let mut e = Execution {
            id,
            version: F::VERSION,
            signature: F::SIGNATURE,
            input: input.clone(),
            created_at: now,
            nodes: Rc::new(RefCell::new(BTreeMap::new())),
            status: SharedStatus::Running,
            finished_at: None,
            expiry: None,
            next_node: 1,
            history: (trace_capacity > 0)
                .then(|| Rc::new(RefCell::new(VecDeque::with_capacity(trace_capacity)))),
            history_capacity: trace_capacity,
            trace_sequence: 0,
            trace_generation: 0,
        };
        let mut n = Self::node(0, F::START, input, None);
        let mut ready = ReadyQueue::new();
        self.trace(&mut e, &n, EventKind::Entered, now);
        Self::queue(&e, &mut n, &mut ready);
        Self::save_node(&e, n);
        self.save_execution(e);
        self.runtime.admitted();
        let ready = RefCell::new(ready);
        let steps = std::cell::Cell::new(0usize);
        self.runtime.scheduler().run_inline(
            hrrt_reactor::Priority::Interactive,
            || now,
            crate::runtime::instructions,
            || steps.get() < inline_steps && !ready.borrow().is_empty(),
            || {
                let work = ready.borrow_mut().pop_front().expect("inline ready work");
                steps.set(steps.get() + 1);
                self.process(work, def, now, &mut ready.borrow_mut())
            },
        )?;
        self.flush(&mut ready.into_inner());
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
        let Some(mut e) = self.execution(work.execution) else {
            return Ok(());
        };
        if e.version != F::VERSION
            || e.signature != F::SIGNATURE
            || !matches!(e.status, SharedStatus::Running)
        {
            return Ok(());
        }
        let Some(mut n) = Self::node_entry(&e, work.node) else {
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
                let data = n.data.clone();
                let next = n.continuation;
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
                        .borrow()
                        .values()
                        .cloned()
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
                        let next = n.continuation;
                        self.advance(def, &mut e, &mut n, data, next, now, out)?
                    }
                }
            }
            Phase::Ready => {
                let kind = def.kind(n.step);
                if matches!(kind, NodeKind::Local | NodeKind::Remote) {
                    if n.task.is_none() {
                        let policy = def.policy(n.step);
                        n.task = Some(Task {
                            key: Self::key(self.namespace, &e, &n),
                            input: n.data.clone(),
                            safety: policy.safety,
                            safe_until: def.safe_until(n.step, &n.data),
                            retries: [0; 16],
                            attempt: 0,
                            uncertain: false,
                            reply: None,
                            request: None,
                            handler: false,
                            external: None,
                            next: None,
                            resolved_through: 0,
                        });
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
                        );
                        Self::save_node(&e, n);
                        self.save_execution(e);
                        return Ok(());
                    }
                    let t = n.task.as_ref().unwrap();
                    if kind == NodeKind::Remote && (t.request.is_some() || t.handler) {
                        n.phase = Phase::QueuedCall;
                        self.queue_call(&e, &n);
                        Self::save_node(&e, n);
                        self.save_execution(e);
                        return Ok(());
                    }
                    if kind == NodeKind::Remote && t.reply.is_some() {
                        let t = n.task.as_mut().unwrap();
                        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                        self.trace(&mut e, &n, EventKind::AttemptStarted, now);
                        n.phase = Phase::Received;
                        let removed = self.consume(&mut e, &mut n, def, now, out)?;
                        if !removed {
                            Self::save_node(&e, n);
                        }
                        self.save_execution(e);
                        return Ok(());
                    }
                    if kind == NodeKind::Local {
                        let t = n.task.as_mut().unwrap();
                        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                        self.trace(&mut e, &n, EventKind::AttemptStarted, now);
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
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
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
                            if let Some(t) = &mut n.task {
                                t.uncertain = true;
                            }
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
                            false
                        } else {
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated local node kind mismatch"))?;
                            t.next = next;
                            t.reply = Some(match reply {
                                Known::Ok(d) => SharedOutcome::Ok(Rc::new(d)),
                                Known::Err(e) => SharedOutcome::Err(Failure::App(Rc::new(e))),
                            });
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
                        t.next = next;
                        n.phase = Phase::QueuedCall;
                        self.queue_call(&e, &n);
                        false
                    }
                    Step::Remote { request, next } => {
                        let size = def
                            .data_bytes(&input)
                            .unwrap_or_else(|| input.payload_bytes())
                            .saturating_add(request.payload_bytes());
                        if request.route.len() > 128
                            || request.args.len() > 65536
                            || size > self.settings.max_data_bytes as usize
                        {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
                        } else {
                            let coordinated = request.transport == Transport::Reactor;
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated remote node kind mismatch"))?;
                            t.request = Some(Rc::new(request));
                            t.next = next;
                            n.phase = Phase::QueuedCall;
                            if coordinated {
                                new_coordinated = Some(Self::work(&e, &n));
                            } else {
                                self.queue_call(&e, &n);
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
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
                            false
                        } else {
                            let t = n
                                .task
                                .as_mut()
                                .ok_or(Error::Corrupt("generated remote node kind mismatch"))?;
                            t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
                            t.next = next;
                            t.reply = Some(match reply {
                                Reply::Ok(d) | Reply::Resolved(Known::Ok(d)) => {
                                    SharedOutcome::Ok(Rc::new(d))
                                }
                                Reply::Err(e) | Reply::Resolved(Known::Err(e)) => {
                                    SharedOutcome::Err(Failure::App(Rc::new(e)))
                                }
                                Reply::Unknown => {
                                    t.uncertain = t.safety != Safety::ReadOnly;
                                    SharedOutcome::Err(Failure::Unknown)
                                }
                            });
                            self.trace(&mut e, &n, EventKind::AttemptStarted, now);
                            n.phase = Phase::Received;
                            self.consume(&mut e, &mut n, def, now, out)?
                        }
                    }
                    Step::Wait { until, next, data } => {
                        if !Self::data_fits(def, &data, self.settings.max_data_bytes) {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
                        } else {
                            n.data = Rc::new(data);
                            n.continuation = next;
                            n.phase = Phase::Waiting;
                            n.wake = Some(self.wake(until, Wake::Node(Self::work(&e, &n)))?);
                            self.trace(&mut e, &n, EventKind::Waiting, now);
                        }
                        false
                    }
                    Step::Await { producer, next } => {
                        n.producer = Some(producer);
                        n.continuation = next;
                        n.phase = Phase::Awaiting;
                        self.trace(&mut e, &n, EventKind::Waiting, now);
                        false
                    }
                    Step::Parallel { branches, next } => {
                        let count = branches.len();
                        if e.nodes.borrow().len().saturating_add(count)
                            > self.settings.max_nodes as usize
                        {
                            self.fail(&mut e, &mut n, Failure::Capacity, def, now, out)?
                        } else if branches
                            .iter()
                            .any(|(_, d)| !Self::data_fits(def, d, self.settings.max_data_bytes))
                        {
                            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
                            false
                        } else {
                            let mut children = Vec::with_capacity(count);
                            for (index, (step, data)) in branches.into_iter().enumerate() {
                                let id = e.next_node;
                                e.next_node = e.next_node.checked_add(1).ok_or(Error::Overflow)?;
                                let mut child = Self::node(
                                    id,
                                    step,
                                    Rc::new(data),
                                    Some(Parent {
                                        node: n.id,
                                        branch: index as u32,
                                    }),
                                );
                                self.trace(&mut e, &child, EventKind::Entered, now);
                                Self::queue(&e, &mut child, out);
                                Self::save_node(&e, child);
                                children.push(id);
                            }
                            n.children = Some(children.into());
                            n.results = Some(Rc::new(RefCell::new(BTreeMap::new())));
                            n.remaining = count as u32;
                            n.continuation = next;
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
            Self::save_node(&e, n);
        }
        self.save_execution(e);
        if let Some(work) = new_coordinated {
            self.schedule_coordinated(work, def, now, out)?;
        }
        Ok(())
    }
    /// Drain one due deadline before any addressed completion or ready task.
    pub fn run_due(&self, now: u64) -> Result<bool> {
        let due = {
            let mut s = self.state.borrow_mut();
            match s.wakes.first_key_value() {
                Some((k, _)) if k.at <= now => s.wakes.pop_first(),
                _ => None,
            }
        };
        let Some((key, wake)) = due else {
            return Ok(false);
        };
        match wake {
            Wake::Expire(id) => self.forget_inner(id),
            Wake::Node(work) => self.wake_node(work, key, now)?,
        }
        Ok(true)
    }
    /// One bounded interpreter work item. Native launch tickets must be sent
    /// after this method returns; no heap borrow survives a handler or await.
    pub fn run_one<F: Definition<Data = D, Error = E>>(&self, def: &F, now: u64) -> Result<Run> {
        if self.run_due(now)? {
            return Ok(Run::Progress);
        }
        let selected = {
            let s = self.state.borrow();
            let logical = s.logical_calls < self.settings.max_concurrent;
            let native = logical
                && !s.calls.is_empty()
                && s.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64)
                && self.runtime.can_start(true);
            let coordinated = logical && !s.coordinated.is_empty() && self.runtime.can_start(false);
            if s.prefer_coordinated && coordinated {
                Some(true)
            } else if native {
                Some(false)
            } else if coordinated {
                Some(true)
            } else {
                None
            }
        };
        let Some(coordinated) = selected else {
            let work = self.state.borrow_mut().ready.pop_front();
            if let Some(work) = work {
                let mut out = ReadyQueue::new();
                self.process(work, def, now, &mut out)?;
                self.flush(&mut out);
                return Ok(Run::Progress);
            }
            return Ok(Run::Idle);
        };
        let work = {
            let s = self.state.borrow();
            if coordinated {
                s.coordinated.front().copied()
            } else {
                s.calls.front().copied()
            }
        };
        match work {
            Some(work) => self.start_call(work, def, now, Some(coordinated)),
            None => Ok(Run::Idle),
        }
    }
    fn pop_call(&self, queued: Option<bool>) {
        if let Some(coordinated) = queued {
            let mut s = self.state.borrow_mut();
            if coordinated {
                s.coordinated.pop_front();
            } else {
                s.calls.pop_front();
            }
        }
    }
    /// Both FIFO selection and newly prepared coordinated admission use the
    /// same replay, attempt, deadline, publication and accounting transition.
    fn start_call<F: Definition<Data = D, Error = E>>(
        &self,
        work: Work,
        def: &F,
        now: u64,
        queued: Option<bool>,
    ) -> Result<Run> {
        let Some(mut e) = self.execution(work.execution) else {
            self.pop_call(queued);
            return Ok(Run::Progress);
        };
        let Some(mut n) = Self::node_entry(&e, work.node) else {
            self.pop_call(queued);
            return Ok(Run::Progress);
        };
        if e.version != F::VERSION
            || e.signature != F::SIGNATURE
            || !matches!(e.status, SharedStatus::Running)
            || n.visit != work.visit
            || n.phase != Phase::QueuedCall
        {
            self.pop_call(queued);
            return Ok(Run::Progress);
        }
        if !Self::replay_allowed(&n, now) {
            self.pop_call(queued);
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
            );
            Self::save_node(&e, n);
            self.save_execution(e);
            return Ok(Run::Progress);
        }
        let task = n.task.as_ref().unwrap();
        let handler = task.handler;
        let request = task.request.clone();
        let native =
            handler || request.as_ref().expect("prepared request").transport != Transport::Reactor;
        let node = n.step;
        let available = {
            let s = self.state.borrow();
            s.logical_calls < self.settings.max_concurrent
                && (!native
                    || s.active_calls < self.settings.max_concurrent.saturating_mul(4).min(64))
                && self.runtime.can_start(native)
        };
        if !available {
            return Ok(Run::Idle);
        }
        self.pop_call(queued);
        // Publication completes before the adapter can enqueue or watch effects.
        let t = n.task.as_mut().unwrap();
        t.attempt = t.attempt.checked_add(1).ok_or(Error::Overflow)?;
        t.reply = None;
        let identity = CallIdentity {
            key: t.key,
            attempt: t.attempt,
        };
        n.phase = Phase::Calling;
        n.wake = Some(self.wake(
            now.saturating_add(def.policy(n.step).timeout_millis.saturating_mul(1_000_000)),
            Wake::Node(work),
        )?);
        let context = self.context(&e, &n, def, now)?;
        self.trace(&mut e, &n, EventKind::AttemptStarted, now);
        Self::save_node(&e, n);
        self.save_execution(e);
        let mut s = self.state.borrow_mut();
        s.logical_calls += 1;
        if native {
            s.active_calls += 1;
            s.physical.insert(identity);
        }
        if queued.is_some() {
            s.prefer_coordinated = native;
        }
        drop(s);
        self.runtime.started(native, identity);
        Ok(if handler {
            Run::Handler(HandlerTicket { context, node })
        } else {
            Run::Call(CallTicket {
                context,
                request: request.expect("prepared request"),
            })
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
            let s = self.state.borrow();
            s.coordinated.is_empty()
                && s.logical_calls < self.settings.max_concurrent
                && self.runtime.can_start(false)
        };
        if let Some(binding) = binding.filter(|_| eligible) {
            match self.start_call(work, def, now, None)? {
                Run::Call(ticket) => {
                    let key = ticket.context.key;
                    let attempt = ticket.context.attempt;
                    let wake = binding.wake.clone();
                    if let Some(error) = self.request_reactor(
                        &binding.reactor,
                        &ticket,
                        Rc::new(move |address| {
                            wake(crate::driver::Target {
                                key,
                                attempt,
                                address,
                            })
                        }),
                        now,
                    )? {
                        self.apply_reply_to(
                            &ticket.context,
                            Reply::Err((binding.send_error)(error)),
                            now,
                            Some(out),
                        )?;
                    }
                    return Ok(());
                }
                Run::Progress => return Ok(()),
                Run::Idle => {}
                Run::Handler(_) => unreachable!("new Reactor request is not a handler"),
            }
        }
        self.state.borrow_mut().coordinated.push_back(work);
        Ok(())
    }
    fn wake_node(&self, work: Work, key: WakeKey, now: u64) -> Result<()> {
        let Some(mut e) = self.execution(work.execution) else {
            return Ok(());
        };
        let Some(mut n) = Self::node_entry(&e, work.node) else {
            return Ok(());
        };
        if n.visit != work.visit
            || n.wake != Some(key)
            || !matches!(e.status, SharedStatus::Running)
        {
            return Ok(());
        }
        n.wake = None;
        let mut unresolved = false;
        match n.phase {
            Phase::Calling => {
                self.logical_finished();
                let t = n.task.as_mut().unwrap();
                t.uncertain = t.safety != Safety::ReadOnly;
                t.reply = Some(SharedOutcome::Err(Failure::Timeout));
                unresolved = t.external.is_some();
                n.phase = Phase::Received;
            }
            Phase::RetryWait => n.phase = Phase::Ready,
            Phase::Waiting => {}
            _ => return Ok(()),
        }
        let mut out = ReadyQueue::new();
        self.trace(&mut e, &n, EventKind::Received, now);
        if unresolved {
            self.blocked(&mut e, &mut n, BlockReason::Unknown, now);
        } else {
            Self::queue(&e, &mut n, &mut out);
        }
        Self::save_node(&e, n);
        self.save_execution(e);
        self.flush(&mut out);
        Ok(())
    }
    fn logical_finished(&self) {
        let mut s = self.state.borrow_mut();
        s.logical_calls = s
            .logical_calls
            .checked_sub(1)
            .expect("balanced engine logical call");
        drop(s);
        self.runtime.replied();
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
        let mut s = self.state.borrow_mut();
        if !s.physical.remove(&identity) {
            return Ok(false);
        }
        s.active_calls = s
            .active_calls
            .checked_sub(1)
            .expect("balanced physical call");
        drop(s);
        self.runtime.released(identity);
        self.changed();
        Ok(true)
    }
    fn locate_visit(
        &self,
        key: Key,
    ) -> std::result::Result<(Execution<D, E>, Node<D, E>), Problem> {
        if key.namespace != self.namespace {
            return Err(Problem::StaleKey);
        }
        let e = self.execution(key.execution).ok_or(Problem::Missing)?;
        let n = Self::node_entry(&e, key.node).ok_or(Problem::Missing)?;
        if n.visit != key.visit {
            return Err(Problem::Missing);
        }
        Ok((e, n))
    }
    fn locate_key(&self, key: Key) -> Option<(Execution<D, E>, Node<D, E>)> {
        let (e, n) = self.locate_visit(key).ok()?;
        if e.version != key.version && !n.task.as_ref().is_some_and(|t| t.key == key) {
            return None;
        }
        Some((e, n))
    }
    pub fn attach_address(&self, ticket: &CallTicket, address: ExternalAddress) -> Outcome<()> {
        let Some((e, mut n)) = self.locate_key(ticket.context.key) else {
            return Ok(Err(Problem::StaleKey));
        };
        let t = n
            .task
            .as_mut()
            .ok_or(Error::Corrupt("address without task"))?;
        if t.attempt != ticket.context.attempt
            || t.external.is_some()
            || ticket.request.transport != Transport::Reactor
        {
            return Ok(Err(Problem::StaleKey));
        }
        t.external = Some(address);
        Self::save_node(&e, n);
        Ok(Ok(()))
    }
    pub fn clear_address(&self, key: Key, address: ExternalAddress) -> Result<bool> {
        let Some((e, mut n)) = self.locate_key(key) else {
            return Ok(false);
        };
        let Some(t) = n.task.as_mut() else {
            return Ok(false);
        };
        if t.external != Some(address) {
            return Ok(false);
        }
        t.external = None;
        Self::save_node(&e, n);
        Ok(true)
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
        let Some((_, n)) = self.locate_key(ticket.context.key) else {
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
    fn apply_reply(&self, context: &Context, reply: Reply<D, E>, now: u64) -> Result<bool> {
        self.apply_reply_to(context, reply, now, None)
    }
    fn apply_reply_to(
        &self,
        context: &Context,
        reply: Reply<D, E>,
        now: u64,
        inline: Option<&mut ReadyQueue<Work>>,
    ) -> Result<bool> {
        let Some((mut e, mut n)) = self.locate_key(context.key) else {
            return Ok(false);
        };
        let Some(t) = n.task.as_ref() else {
            return Ok(false);
        };
        if t.key != context.key
            || context.attempt <= t.resolved_through
            || !matches!(e.status, SharedStatus::Running)
        {
            return Ok(false);
        }
        if matches!(t.reply, Some(SharedOutcome::Ok(_))) {
            return Ok(false);
        }
        let positive = matches!(reply, Reply::Ok(_) | Reply::Resolved(Known::Ok(_)));
        let resolved = matches!(reply, Reply::Resolved(_));
        if !positive && (context.attempt != t.attempt || (n.phase != Phase::Calling && !resolved)) {
            return Ok(false);
        }
        if n.phase == Phase::Calling {
            self.logical_finished();
        }
        self.cancel_wake(&mut n);
        let fits = match &reply {
            Reply::Ok(d) | Reply::Resolved(Known::Ok(d)) => {
                Self::fits(d, self.settings.max_data_bytes)
            }
            Reply::Err(e) | Reply::Resolved(Known::Err(e)) => {
                Self::fits(e, self.settings.max_error_bytes)
            }
            Reply::Unknown => true,
        };
        if !fits {
            n.task.as_mut().unwrap().uncertain = true;
            self.blocked(&mut e, &mut n, BlockReason::StorageLimit, now);
            Self::save_node(&e, n);
            self.save_execution(e);
            return Ok(true);
        }
        let t = n.task.as_mut().unwrap();
        t.reply = Some(match reply {
            Reply::Ok(d) => {
                t.uncertain = false;
                SharedOutcome::Ok(Rc::new(d))
            }
            Reply::Err(e) => {
                if t.uncertain {
                    SharedOutcome::Err(Failure::Unknown)
                } else {
                    SharedOutcome::Err(Failure::App(Rc::new(e)))
                }
            }
            Reply::Unknown => {
                t.uncertain = t.safety != Safety::ReadOnly;
                SharedOutcome::Err(Failure::Unknown)
            }
            Reply::Resolved(k) => {
                t.resolved_through = t.attempt;
                t.uncertain = false;
                match k {
                    Known::Ok(d) => SharedOutcome::Ok(Rc::new(d)),
                    Known::Err(e) => SharedOutcome::Err(Failure::App(Rc::new(e))),
                }
            }
        });
        n.phase = Phase::Received;
        let mut out = ReadyQueue::new();
        Self::queue(&e, &mut n, &mut out);
        self.trace(&mut e, &n, EventKind::Received, now);
        Self::save_node(&e, n);
        self.save_execution(e);
        if let Some(inline) = inline {
            while let Some(work) = out.pop_front() {
                inline.push_back(work);
            }
        } else {
            self.flush(&mut out);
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
        let Some((e, n)) = self.locate_key(ticket.context.key) else {
            return Ok(false);
        };
        if e.version != F::VERSION || e.signature != F::SIGNATURE {
            return Ok(false);
        }
        let Some(t) = &n.task else { return Ok(false) };
        let reply = def.reply(n.step, &t.input, bytes, &ticket.context);
        self.reply(ticket, reply, now)
    }
    pub fn receive_address<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        reactor: &hrrt_reactor::Reactor,
        target: crate::driver::Target,
        now: u64,
    ) -> Result<bool> {
        let Some((e, n)) = self.locate_key(target.key) else {
            return Ok(false);
        };
        if !matches!(e.status, SharedStatus::Running)
            || e.version != F::VERSION
            || e.signature != F::SIGNATURE
        {
            return Ok(false);
        }
        let Some(t) = n.task.as_ref() else {
            return Ok(false);
        };
        if t.key != target.key
            || t.attempt != target.attempt
            || t.external
                != Some(ExternalAddress {
                    canister: target.address.canister,
                    id: target.address.id,
                })
            || t.request.is_none()
        {
            return Ok(false);
        }
        let Some(outcome) = reactor.shared_result(target.address)? else {
            return Ok(false);
        };
        let context = self.context(&e, &n, def, now)?;
        let reply = match outcome {
            hrrt_reactor::SharedOutcome::Reply(bytes) => {
                def.reply(n.step, &t.input, &bytes, &context)
            }
            hrrt_reactor::SharedOutcome::Expired => Reply::Unknown,
        };
        let accepted = self.apply_reply(&context, reply, now)?;
        reactor.take_shared_result(target.address)?;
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
        let (mut e, mut n) = match self.locate_visit(key) {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        if !matches!(e.status, SharedStatus::Running)
            || e.version != F::VERSION
            || e.signature != F::SIGNATURE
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
        let next = n.continuation;
        let removed = self.advance(def, &mut e, &mut n, data, next, now, &mut out)?;
        if !removed {
            Self::save_node(&e, n);
        }
        self.save_execution(e);
        self.flush(&mut out);
        self.changed();
        Ok(Ok(()))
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
    fn resume_node(e: &Execution<D, E>, mut n: Node<D, E>, out: &mut ReadyQueue<Work>) {
        n.task.as_mut().unwrap().retries = [0; 16];
        n.phase = Phase::Ready;
        Self::queue(e, &mut n, out);
        Self::save_node(e, n);
    }
    pub fn resume(&self, key: Key, now: u64) -> Outcome<()> {
        let (e, n) = match self.locate_visit(key) {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        if let Err(p) = self.retry_candidate(&e, &n, key, now) {
            return Ok(Err(p));
        }
        let mut out = ReadyQueue::new();
        Self::resume_node(&e, n, &mut out);
        self.flush(&mut out);
        self.changed();
        Ok(Ok(()))
    }
    pub fn retry_execution(&self, id: u64, now: u64) -> Outcome<()> {
        let Some(e) = self.execution(id) else {
            return Ok(Err(Problem::Missing));
        };
        if !matches!(e.status, SharedStatus::Running) {
            return Ok(Err(Problem::StaleKey));
        }
        let nodes = e
            .nodes
            .borrow()
            .values()
            .filter(|n| matches!(n.phase, Phase::Blocked(_)))
            .cloned()
            .collect::<Vec<_>>();
        for n in &nodes {
            let key = n
                .task
                .as_ref()
                .map_or(Self::key(self.namespace, &e, n), |t| t.key);
            if let Err(p) = self.retry_candidate(&e, n, key, now) {
                return Ok(Err(p));
            }
        }
        if nodes.is_empty() {
            return Ok(Err(Problem::NotBlocked));
        }
        let mut out = ReadyQueue::new();
        for n in nodes {
            Self::resume_node(&e, n, &mut out);
        }
        self.flush(&mut out);
        self.changed();
        Ok(Ok(()))
    }
    pub(crate) fn resolution_task(
        &self,
        key: Key,
        now: u64,
    ) -> Outcome<(Context, Option<ExternalAddress>)> {
        let (e, n) = match self.locate_visit(key) {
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
            t.external,
        )))
    }
    pub fn resolve(&self, key: Key, result: Known<D, E>, now: u64) -> Outcome<()> {
        let (context, _) = match self.resolution_task(key, now)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        let fits = match &result {
            Known::Ok(d) => Self::fits(d, self.settings.max_data_bytes),
            Known::Err(e) => Self::fits(e, self.settings.max_error_bytes),
        };
        if !fits {
            return Ok(Err(Problem::PayloadTooLarge));
        }
        Ok(
            if self.apply_reply(&context, Reply::Resolved(result), now)? {
                Ok(())
            } else {
                Err(Problem::StaleKey)
            },
        )
    }
    pub fn forget_execution(&self, id: u64) -> Outcome<()> {
        let Some(e) = self.execution(id) else {
            return Ok(Err(Problem::Missing));
        };
        if matches!(e.status, SharedStatus::Running) {
            return Ok(Err(Problem::Pending));
        }
        self.forget_inner(id);
        self.changed();
        Ok(Ok(()))
    }
    fn forget_inner(&self, id: u64) {
        let mut s = self.state.borrow_mut();
        let Some(e) = s.executions.get(&id) else {
            return;
        };
        if matches!(e.status, SharedStatus::Running) {
            return;
        }
        if let Some(k) = e.expiry {
            s.wakes.remove(&k);
        }
        s.executions.remove(&id);
        s.results.remove(&id);
    }
}
