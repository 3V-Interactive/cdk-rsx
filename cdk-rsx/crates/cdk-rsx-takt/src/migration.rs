//! Typed, cold definition transitions. No handler, clock or participant runs.
//!
//! This boundary supports unattempted work, timed waits and parallel joins.
//! Attempted tasks and event addresses stay on their original definition.
//! `memory::check_migration` previews the whole batch; `memory::evolve` delegates
//! installation to the owning SDK conversion. Ordinary KEEP gates are separate.
use crate::PayloadSize;
use crate::{Definition, Phase, Port, Settings, memory::current as Mem};
use cdk_rsx_collections::nyxus::{Map, Rc, SharedSlice};
use cdk_rsx_store::Access;
use std::{
    collections::{BTreeMap, BTreeSet},
    marker::PhantomData,
};

pub type Conversion<T> = Result<T, &'static str>;

/// Function-free metadata emitted from the same document as executable wiring.
/// Parallel scopes include nested branches, and exclude the parent/successor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Plain,
    Local,
    Remote,
    Await,
    Wait {
        next: Option<u32>,
    },
    Parallel {
        branches: &'static [u32],
        scopes: &'static [&'static [u32]],
        next: Option<u32>,
    },
}

/// A stage port tied to one compiled definition and node.
pub struct Node<F: Definition, I> {
    id: u32,
    port: Port<F::Data, I>,
    shape: Shape,
    results: &'static [fn(&F::Data) -> bool],
    definition: PhantomData<fn() -> F>,
}
impl<F: Definition, I> Copy for Node<F, I> {}
impl<F: Definition, I> Clone for Node<F, I> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<F: Definition, I> Node<F, I> {
    pub const fn id(&self) -> u32 {
        self.id
    }
    pub const fn shape(&self) -> Shape {
        self.shape
    }
    pub fn port(&self) -> Port<F::Data, I> {
        self.port
    }
    /// # Safety
    /// Each predicate must be the actual compiled parallel branch Result port,
    /// in source branch order. Generated Parallel references supply these.
    pub const unsafe fn with_parallel_results(
        mut self,
        results: &'static [fn(&F::Data) -> bool],
    ) -> Self {
        self.results = results;
        self
    }
    /// # Safety
    /// `id`, `port` and complete `shape` must describe this exact compiled F.
    /// Use generated named nodes. Handwritten definitions must pin and review
    /// these declarations together with their executable graph and signature.
    pub const unsafe fn from_compiled(id: u32, port: Port<F::Data, I>, shape: Shape) -> Self {
        Self {
            id,
            port,
            shape,
            results: &[],
            definition: PhantomData,
        }
    }
}

type Change<D, T> = Box<dyn Fn(&D) -> Conversion<T>>;
type ResultChange<D, T> = Box<dyn Fn(&D) -> Option<Conversion<T>>>;

/// Construct with `Planner::branch`; starts retain the parent's concrete input.
pub struct Branch<F: Definition, T: Definition, I, J> {
    from: u32,
    to: u32,
    result: Change<F::Data, T::Data>,
    inputs: PhantomData<fn(I) -> J>,
}
struct Parallel<D: 'static, T: 'static> {
    permutation: Vec<usize>,
    results: Vec<Change<D, T>>,
    source_scopes: &'static [&'static [u32]],
    target_scopes: &'static [&'static [u32]],
    source_results: &'static [fn(&D) -> bool],
    target_results: &'static [fn(&T) -> bool],
}
struct Rule<D: 'static, T: 'static> {
    target: u32,
    source_shape: Shape,
    target_shape: Shape,
    data: Change<D, T>,
    parallel: Option<Parallel<D, T>>,
}

#[derive(Debug)]
pub enum Issue {
    Storage(cdk_rsx_store::Error),
    Definition(&'static str),
    Plan(&'static str),
    PhysicalCalls,
    PendingTask {
        execution: u64,
        node: u32,
    },
    PendingAddress {
        execution: u64,
        node: u32,
    },
    Node {
        execution: u64,
        node: u32,
        message: &'static str,
    },
    Payload {
        execution: u64,
        node: Option<u32>,
        message: &'static str,
    },
    Capacity(&'static str),
    Corrupt(&'static str),
}
impl From<cdk_rsx_store::Error> for Issue {
    fn from(error: cdk_rsx_store::Error) -> Self {
        Self::Storage(error)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub running: u32,
    pub results: u32,
    pub nodes: u32,
}

/// One immediately previous definition to one target. Concrete errors remain
/// unchanged. All callbacks must be pure, deterministic, and free of services.
pub struct Planner<F: Definition, T: Definition<Error = F::Error>> {
    namespace: u64,
    settings: Settings,
    input: Change<F::Data, T::Data>,
    results: Vec<ResultChange<F::Data, T::Data>>,
    rules: BTreeMap<u32, Rule<F::Data, T::Data>>,
}

fn change<D: 'static, T: 'static, I: 'static, J: 'static>(
    old: Port<D, I>,
    next: Port<T, J>,
    convert: impl Fn(&I) -> Conversion<J> + 'static,
) -> Change<D, T> {
    Box::new(move |data| {
        let value = (old.get)(data).ok_or("saved data does not match its source stage")?;
        Ok((next.put)(convert(value)?))
    })
}

/// Same identity used by Engine binding, including local KEEP's namespace pin.
/// This is cold and can also identify a handwritten inspection profile.
pub fn signature<F: Definition>(namespace: u64) -> Option<[u8; 32]> {
    let (signature, identity) = const { crate::types::definition_signature::<F>() };
    if F::LOCAL_UPGRADE_SOURCE.is_none() {
        return signature;
    }
    let mut namespace_bytes = [0; 32];
    namespace_bytes[..8].copy_from_slice(&namespace.to_le_bytes());
    Some(cdk_rsx_memory_abi::semantic_contract(
        "takt/namespace-bound-local-definition/v1",
        &[],
        &[identity, namespace_bytes],
    ))
}

impl<F: Definition, T: Definition<Error = F::Error>> Planner<F, T> {
    pub fn new<I: 'static, J: 'static>(
        namespace: u64,
        settings: Settings,
        old_input: Port<F::Data, I>,
        next_input: Port<T::Data, J>,
        convert: impl Fn(&I) -> Conversion<J> + 'static,
    ) -> Result<Self, Issue> {
        if F::ID != T::ID
            || T::VERSION <= F::VERSION
            || F::SIGNATURE.is_none()
            || T::SIGNATURE.is_none()
        {
            return Err(Issue::Definition(
                "transition requires signed successive definitions of one workflow",
            ));
        }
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
            return Err(Issue::Capacity("invalid target bounds"));
        }
        Ok(Self {
            namespace,
            settings,
            input: change(old_input, next_input, convert),
            results: Vec::new(),
            rules: BTreeMap::new(),
        })
    }
    pub fn move_step<I: 'static, J: 'static>(
        &mut self,
        old: Node<F, I>,
        next: Node<T, J>,
        convert: impl Fn(&I) -> Conversion<J> + 'static,
    ) -> Result<(), Issue> {
        self.insert(
            old.id,
            Rule {
                target: next.id,
                source_shape: old.shape,
                target_shape: next.shape,
                data: change(old.port, next.port, convert),
                parallel: None,
            },
        )
    }
    fn insert(&mut self, node: u32, rule: Rule<F::Data, T::Data>) -> Result<(), Issue> {
        if self.rules.contains_key(&node) {
            return Err(Issue::Plan("source node mapped twice"));
        }
        self.rules.insert(node, rule);
        Ok(())
    }
    /// Exactly one result port must match each retained successful result.
    pub fn result<I: 'static, J: 'static>(
        &mut self,
        old: Port<F::Data, I>,
        next: Port<T::Data, J>,
        convert: impl Fn(&I) -> Conversion<J> + 'static,
    ) {
        self.results.push(Box::new(move |data| {
            (old.get)(data).map(|value| convert(value).map(next.put))
        }));
    }
    pub fn branch<I, J, O: 'static, N: 'static>(
        old_start: Node<F, I>,
        next_start: Node<T, J>,
        old_result: Port<F::Data, O>,
        next_result: Port<T::Data, N>,
        convert: impl Fn(&O) -> Conversion<N> + 'static,
    ) -> Branch<F, T, I, J> {
        Branch {
            from: old_start.id,
            to: next_start.id,
            result: change(old_result, next_result, convert),
            inputs: PhantomData,
        }
    }
    /// Branches are ordered by the source. Target starts define a bijection;
    /// saved child links and completed values move together when reordered.
    pub fn parallel_step<I: 'static, J: 'static>(
        &mut self,
        old: Node<F, I>,
        next: Node<T, J>,
        convert: impl Fn(&I) -> Conversion<J> + 'static,
        branches: Vec<Branch<F, T, I, J>>,
    ) -> Result<(), Issue> {
        let Shape::Parallel {
            branches: before,
            scopes: source_scopes,
            ..
        } = old.shape
        else {
            return Err(Issue::Plan("source node is not parallel"));
        };
        let Shape::Parallel {
            branches: after,
            scopes: target_scopes,
            ..
        } = next.shape
        else {
            return Err(Issue::Plan("target node is not parallel"));
        };
        if before.is_empty()
            || before.len() != after.len()
            || branches.len() != before.len()
            || source_scopes.len() != before.len()
            || target_scopes.len() != after.len()
            || old.results.len() != before.len()
            || next.results.len() != after.len()
        {
            return Err(Issue::Plan(
                "every parallel branch needs a mapping, scope and compiled result port",
            ));
        }
        let mut claimed = BTreeSet::new();
        let mut permutation = Vec::new();
        let mut results = Vec::new();
        for (index, branch) in branches.into_iter().enumerate() {
            let Some(destination) = after.iter().position(|id| *id == branch.to) else {
                return Err(Issue::Plan("target start is outside the target parallel"));
            };
            if branch.from != before[index] || !claimed.insert(destination) {
                return Err(Issue::Plan("parallel branch mapping is not a bijection"));
            }
            permutation.push(destination);
            results.push(branch.result);
        }
        self.insert(
            old.id,
            Rule {
                target: next.id,
                source_shape: old.shape,
                target_shape: next.shape,
                data: change(old.port, next.port, convert),
                parallel: Some(Parallel {
                    permutation,
                    results,
                    source_scopes,
                    target_scopes,
                    source_results: old.results,
                    target_results: next.results,
                }),
            },
        )
    }
    fn data(
        &self,
        value: T::Data,
        execution: u64,
        node: Option<u32>,
    ) -> Result<Rc<T::Data>, Issue> {
        let size = T::DATA_BYTES.map_or_else(|| value.payload_bytes(), |size| size(&value));
        if size > self.settings.max_data_bytes as usize {
            return Err(Issue::Payload {
                execution,
                node,
                message: "converted data exceeds target limit",
            });
        }
        Ok(Rc::new(value))
    }
    fn error(
        &self,
        error: &Mem::Failure<Rc<F::Error>>,
        execution: u64,
        node: Option<u32>,
    ) -> Result<(), Issue> {
        if let Mem::Failure::App(error) = error {
            let size = T::ERROR_BYTES.map_or_else(|| error.payload_bytes(), |size| size(error));
            if size > self.settings.max_error_bytes as usize {
                return Err(Issue::Payload {
                    execution,
                    node,
                    message: "carried error exceeds target limit",
                });
            }
        }
        Ok(())
    }
    fn mapped(
        &self,
        rule: &Rule<F::Data, T::Data>,
        data: &F::Data,
        execution: u64,
        node: u32,
    ) -> Result<Rc<T::Data>, Issue> {
        let value = (rule.data)(data).map_err(|message| Issue::Node {
            execution,
            node,
            message,
        })?;
        self.data(value, execution, Some(node))
    }
    pub(crate) fn prepare(
        &self,
        access: &impl Access,
        old: &Mem::State<F::Data, F::Error>,
    ) -> Result<(Mem::State<T::Data, F::Error>, Report), Issue> {
        if old.active_calls != 0 || old.logical_calls != 0 || !old.physical.is_empty() {
            return Err(Issue::PhysicalCalls);
        }
        if old.pending > self.settings.max_pending
            || old.results.len() > self.settings.max_results as usize
        {
            return Err(Issue::Capacity(
                "target bounds cannot discard existing executions",
            ));
        }
        let mut target = Mem::State::default();
        target.next_id = old.next_id;
        target.next_wake = old.next_wake;
        target.prefer_coordinated = old.prefer_coordinated;
        let mut report = Report {
            running: 0,
            results: 0,
            nodes: 0,
        };
        for (&id, saved) in old.executions.iter() {
            let running = matches!(saved.status, Mem::SharedStatus::Running);
            if running
                && (saved.version != F::VERSION
                    || saved.signature.into_option() != signature::<F>(self.namespace))
            {
                return Err(Issue::Definition(
                    "saved running definition differs from source",
                ));
            }
            let input = (self.input)(&saved.input).map_err(|message| Issue::Payload {
                execution: id,
                node: None,
                message,
            })?;
            let mut execution = Mem::Execution {
                id,
                version: if running { T::VERSION } else { saved.version },
                signature: if running {
                    signature::<T>(self.namespace).into()
                } else {
                    saved.signature
                },
                input: self.data(input, id, None)?,
                created_at: saved.created_at,
                nodes: Rc::new(Mem::Cell::new(Mem::NodeTable::new())),
                status: Mem::SharedStatus::Running,
                finished_at: saved.finished_at,
                expiry: saved.expiry,
                next_node: saved.next_node,
                // Compact event records are carrier-independent. Keep exact keys,
                // sequences and session; old events never acquire a target node ID.
                history: saved.history.clone(),
                history_capacity: saved.history_capacity,
                trace_sequence: saved.trace_sequence,
                trace_generation: saved.trace_generation,
            };
            let nodes = saved
                .nodes
                .read(access)?
                .values()
                .cloned()
                .collect::<Vec<_>>();
            if nodes.len() > self.settings.max_nodes as usize {
                return Err(Issue::Capacity(
                    "target node limit is below live node count",
                ));
            }
            if !running {
                if !nodes.is_empty() || !old.results.contains(&id) {
                    return Err(Issue::Corrupt("terminal execution index or live nodes"));
                }
                execution.status = match &saved.status {
                    Mem::SharedStatus::Succeeded(data) => {
                        let mut matches = self.results.iter().filter_map(|map| map(data));
                        let value = matches
                            .next()
                            .ok_or(Issue::Plan("terminal success has no result mapping"))?
                            .map_err(|message| Issue::Payload {
                                execution: id,
                                node: None,
                                message,
                            })?;
                        if matches.next().is_some() {
                            return Err(Issue::Plan(
                                "terminal success matches multiple result mappings",
                            ));
                        }
                        Mem::SharedStatus::Succeeded(self.data(value, id, None)?)
                    }
                    Mem::SharedStatus::Failed(error) => {
                        self.error(error, id, None)?;
                        Mem::SharedStatus::Failed(error.clone())
                    }
                    _ => unreachable!(),
                };
                let expiry = saved
                    .expiry
                    .as_ref()
                    .ok_or(Issue::Corrupt("terminal result has no expiry"))?;
                target.wakes.insert(*expiry, Mem::Wake::Expire(id));
                target.results.insert(id);
                report.results += 1;
                target.executions.insert(id, execution);
                continue;
            }
            if saved.finished_at.is_some() || saved.expiry.is_some() {
                return Err(Issue::Corrupt("running execution has terminal timestamps"));
            }
            if old.results.contains(&id) {
                return Err(Issue::Corrupt("running execution is indexed as a result"));
            }
            let mut roots = 0;
            let mut table = Mem::NodeTable::new();
            for node in &nodes {
                let fail = |message| Issue::Node {
                    execution: id,
                    node: node.id,
                    message,
                };
                if node.task.is_some() {
                    return Err(Issue::PendingTask {
                        execution: id,
                        node: node.id,
                    });
                }
                let rule = self
                    .rules
                    .get(&node.step)
                    .ok_or_else(|| fail("live node has no mapping"))?;
                // Ready waits may already have an address stored in another owner.
                if node.producer.is_some()
                    || matches!(rule.source_shape, Shape::Await)
                    || node.phase == Phase::Awaiting
                {
                    return Err(Issue::PendingAddress {
                        execution: id,
                        node: node.id,
                    });
                }
                let mut parent = node.parent;
                if let Some(link) = parent.as_mut() {
                    let old_parent = nodes
                        .iter()
                        .find(|parent| parent.id == link.node)
                        .ok_or_else(|| fail("missing parallel parent"))?;
                    let parent_rule = self
                        .rules
                        .get(&old_parent.step)
                        .ok_or_else(|| fail("missing parallel parent rule"))?;
                    let parallel = parent_rule
                        .parallel
                        .as_ref()
                        .ok_or_else(|| fail("parallel parent needs explicit branches"))?;
                    let index = link.branch as usize;
                    let destination = *parallel
                        .permutation
                        .get(index)
                        .ok_or_else(|| fail("parent branch is out of range"))?;
                    if old_parent.phase != Phase::Joining
                        || old_parent
                            .children
                            .as_ref()
                            .and_then(|children| children.get(index))
                            != Some(&node.id)
                    {
                        return Err(fail("live child does not match its parent's branch slot"));
                    }
                    if !parallel.source_scopes[index].contains(&node.step)
                        || !parallel.target_scopes[destination].contains(&rule.target)
                    {
                        return Err(fail("live child escapes its mapped branch"));
                    }
                    link.branch = destination as u32;
                } else {
                    roots += 1;
                }
                let mut next = Mem::Node {
                    id: node.id,
                    parent,
                    step: rule.target,
                    data: self.mapped(rule, &node.data, id, node.id)?,
                    visit: node.visit,
                    visit_finished: node.visit_finished,
                    phase: node.phase,
                    task: None.into(),
                    wake: node.wake,
                    queued: false,
                    continuation: None.into(),
                    producer: None.into(),
                    children: None.into(),
                    results: None.into(),
                    remaining: node.remaining,
                };
                match node.phase {
                    Phase::Ready => {
                        if node.wake.is_some()
                            || node.children.is_some()
                            || node.results.is_some()
                            || node.continuation.is_some()
                            || node.remaining != 0
                        {
                            return Err(fail("ready node contains entered wait/join state"));
                        }
                        next.queued = true;
                    }
                    Phase::Waiting => {
                        let (Shape::Wait { next: before }, Shape::Wait { next: after }) =
                            (rule.source_shape, rule.target_shape)
                        else {
                            return Err(fail("entered timed wait must remain a timed wait"));
                        };
                        // A fired deadline leaves the Wait queued until its next turn.
                        if node.continuation.into_option() != before
                            || node.queued != node.wake.is_none()
                        {
                            return Err(fail("saved wait differs from source definition"));
                        }
                        if node.children.is_some() || node.results.is_some() || node.remaining != 0
                        {
                            return Err(fail("timed wait contains parallel state"));
                        }
                        next.continuation = after.into();
                        next.queued = node.queued;
                    }
                    Phase::Joining => {
                        self.join(access, id, node, rule, &nodes, &mut next)?;
                        next.queued = next.remaining == 0;
                    }
                    _ => {
                        return Err(fail(
                            "invocation is not at an unattempted migration boundary",
                        ));
                    }
                }
                let work = Mem::Work {
                    execution: id,
                    node: node.id,
                    visit: node.visit,
                };
                if next.queued {
                    target.ready.push_back(work);
                }
                if let Some(wake) = next.wake.as_ref() {
                    target.wakes.insert(*wake, Mem::Wake::Node(work));
                }
                table.insert(next);
                report.nodes = report
                    .nodes
                    .checked_add(1)
                    .ok_or(Issue::Capacity("node count overflow"))?;
            }
            if roots != 1 {
                return Err(Issue::Corrupt("execution must have one root"));
            }
            // Follow persisted parents, independently of node ID ordering.
            for node in &nodes {
                let mut seen = BTreeSet::new();
                let mut at = node;
                while let Some(parent) = at.parent.as_ref() {
                    if !seen.insert(at.id) {
                        return Err(Issue::Corrupt("parallel parent cycle"));
                    }
                    at = nodes
                        .iter()
                        .find(|candidate| candidate.id == parent.node)
                        .ok_or(Issue::Corrupt("missing parallel parent"))?;
                }
            }
            execution.nodes = Rc::new(Mem::Cell::new(table));
            target.executions.insert(id, execution);
            report.running += 1;
        }
        if report.running != old.pending || report.results as usize != old.results.len() {
            return Err(Issue::Corrupt("source execution accounting"));
        }
        target.pending = report.running;
        Ok((target, report))
    }
    fn join(
        &self,
        access: &impl Access,
        execution: u64,
        node: &Mem::Node<F::Data, F::Error>,
        rule: &Rule<F::Data, T::Data>,
        nodes: &[Mem::Node<F::Data, F::Error>],
        next: &mut Mem::Node<T::Data, F::Error>,
    ) -> Result<(), Issue> {
        let fail = |message| Issue::Node {
            execution,
            node: node.id,
            message,
        };
        let parallel = rule
            .parallel
            .as_ref()
            .ok_or_else(|| fail("joining node needs explicit branch mappings"))?;
        let (Shape::Parallel { next: before, .. }, Shape::Parallel { next: after, .. }) =
            (rule.source_shape, rule.target_shape)
        else {
            return Err(fail("joining node must remain parallel"));
        };
        if node.continuation.into_option() != before || node.wake.is_some() {
            return Err(fail("saved join differs from source definition"));
        }
        let children = node
            .children
            .as_ref()
            .ok_or_else(|| fail("join has no child identities"))?;
        let results = node
            .results
            .as_ref()
            .ok_or_else(|| fail("join has no result slots"))?
            .read(access)?;
        if children.len() != parallel.permutation.len() {
            return Err(fail("parallel topology changed"));
        }
        let mut unique = BTreeSet::new();
        let mut remaining = 0;
        let mut child_ids = vec![0; children.len()];
        let mut values = Map::new();
        for (index, &child_id) in children.iter().enumerate() {
            if !unique.insert(child_id) {
                return Err(fail("duplicate parallel child"));
            }
            let destination = parallel.permutation[index];
            child_ids[destination] = child_id;
            if let Some(result) = results.get(&(index as u32)) {
                if nodes.iter().any(|child| child.id == child_id) {
                    return Err(fail("completed parallel child remains live"));
                }
                let result = match result {
                    Mem::SharedOutcome::Ok(value) => {
                        if !(parallel.source_results[index])(value) {
                            return Err(fail(
                                "saved branch result differs from its compiled source port",
                            ));
                        }
                        let value = (parallel.results[index])(value).map_err(fail)?;
                        if !(parallel.target_results[destination])(&value) {
                            return Err(fail(
                                "converted branch result differs from its compiled target port",
                            ));
                        }
                        Mem::SharedOutcome::Ok(self.data(value, execution, Some(node.id))?)
                    }
                    Mem::SharedOutcome::Err(error) => {
                        self.error(error, execution, Some(node.id))?;
                        Mem::SharedOutcome::Err(error.clone())
                    }
                };
                values.insert(destination as u32, result);
            } else {
                remaining += 1;
                let child = nodes
                    .iter()
                    .find(|child| child.id == child_id)
                    .ok_or_else(|| fail("unfinished parallel child is missing"))?;
                if child
                    .parent
                    .as_ref()
                    .map(|parent| (parent.node, parent.branch))
                    != Some((node.id, index as u32))
                {
                    return Err(fail("parallel child parent link differs"));
                }
            }
        }
        if remaining != node.remaining || results.len() + remaining as usize != children.len() {
            return Err(fail("parallel result accounting differs"));
        }
        next.continuation = after.into();
        next.children = Some(SharedSlice::copy_from_slice(&child_ids)).into();
        next.results = Some(Rc::new(Mem::Cell::new(values))).into();
        Ok(())
    }
}
