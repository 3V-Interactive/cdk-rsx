//! Read-only, authenticated inspection. Profiles do not contain business-service
//! capabilities and may be constructed in query scopes.
mod wire;
use crate::{
    EngineView, Failure, NodeSnapshot, PayloadContract, Phase, Snapshot, Status as EngineStatus,
};
use cdk_rsx::Principal;
use cdk_rsx::wire::{Int, Nat};
use cdk_rsx_common::{PayloadSize, Result};
use cdk_rsx_store::Access;
pub use wire::*;

pub trait Profile<D, E> {
    const ID: &'static str;
    const VERSION: u32;
    /// Exact executable identity, emitted with the generated graph. Handwritten
    /// local KEEP profiles can return their namespace-bound identity instead.
    const SIGNATURE: Option<[u8; 32]> = None;
    fn definition_signature(&self, _namespace: u64) -> Option<[u8; 32]> {
        Self::SIGNATURE
    }
    type Status: serde::Serialize;
    fn authorize(&self, caller: Principal, saved: &Snapshot<D, E>) -> bool;
    fn details(&self, data: &D) -> Vec<Field>;
    fn error(&self, error: &E) -> String;
    fn status(&self, saved: &Snapshot<D, E>) -> Self::Status;
    fn graph(&self) -> Option<GraphView>;
    fn authorize_archive(&self, _caller: Principal, _id: u64) -> Option<bool> {
        None
    }
    fn archive_access_current(&self) -> bool {
        false
    }
}
/// Bound UTF-8 text without splitting a character.
pub fn brief(mut text: String, max: usize) -> String {
    if text.len() > max {
        let mut boundary = max;
        while !text.is_char_boundary(boundary) {
            boundary -= 1;
        }
        text.truncate(boundary);
    }
    text
}
pub fn fields(values: Vec<Field>) -> Vec<Field> {
    values
        .into_iter()
        .take(16)
        .map(|field| Field {
            name: brief(field.name, 64),
            text: brief(field.text, 256),
        })
        .collect()
}
fn small(value: &Nat) -> Option<u64> {
    value.try_to_u64()
}
fn limit(value: &Nat, max: usize) -> usize {
    small(value).unwrap_or(max as u64).clamp(1, max as u64) as usize
}
fn key(k: crate::Key) -> Key {
    Key {
        namespace: k.namespace.into(),
        execution: k.execution.into(),
        node: k.node.into(),
        visit: k.visit.into(),
        version: k.version.into(),
    }
}
fn reason(r: crate::BlockReason) -> BlockReason {
    match r {
        crate::BlockReason::Unknown => BlockReason::Unknown,
        crate::BlockReason::Timeout => BlockReason::Timeout,
        crate::BlockReason::RetryExhausted => BlockReason::RetryExhausted,
        crate::BlockReason::StorageLimit => BlockReason::StorageLimit,
    }
}
fn failure<D, E, P: Profile<D, E>>(profile: &P, f: &Failure<E>) -> ErrorSummary {
    match f {
        Failure::App(e) => ErrorSummary {
            category: Category::App,
            text: brief(profile.error(e), 256),
        },
        Failure::Unknown => ErrorSummary {
            category: Category::Unknown,
            text: "Outcome unknown".into(),
        },
        Failure::Timeout => ErrorSummary {
            category: Category::Timeout,
            text: "Reply deadline passed".into(),
        },
        Failure::Capacity => ErrorSummary {
            category: Category::Capacity,
            text: "Workflow storage limit exceeded".into(),
        },
    }
}
fn status<D, E>(saved: &Snapshot<D, E>) -> Status {
    match saved.status {
        EngineStatus::Running
            if saved
                .nodes
                .iter()
                .any(|n| matches!(n.phase, Phase::Blocked(_))) =>
        {
            Status::Blocked
        }
        EngineStatus::Running => Status::Running,
        EngineStatus::DefinitionChanged => Status::DefinitionChanged,
        EngineStatus::Succeeded(_) => Status::Succeeded,
        EngineStatus::Failed(_) => Status::Failed,
    }
}
fn current<D, E, P: Profile<D, E>>(n: &NodeSnapshot<D, E>, profile: &P) -> Current {
    let certainty = if n.uncertain {
        Certainty::Unknown
    } else if n.confirmed_success {
        Certainty::ConfirmedSuccess
    } else if matches!(n.failure, Some(Failure::App(_))) {
        Certainty::ReportedFailure
    } else if matches!(n.failure, Some(Failure::Unknown | Failure::Timeout)) {
        Certainty::Unknown
    } else if n.attempt == 0 {
        Certainty::NotStarted
    } else if n.phase == Phase::Calling {
        Certainty::Pending
    } else {
        Certainty::NotStarted
    };
    let state = match n.phase {
        Phase::Ready => VisitStatus::Ready,
        Phase::QueuedCall => VisitStatus::Queued,
        Phase::Calling => VisitStatus::Running,
        Phase::Received => VisitStatus::Received,
        Phase::RetryWait => VisitStatus::Retrying,
        Phase::Waiting | Phase::Awaiting => VisitStatus::Waiting,
        Phase::Joining => VisitStatus::Joining,
        Phase::Blocked(r) => VisitStatus::Blocked(reason(r)),
    };
    Current {
        key: key(n.key),
        nodeId: Some(n.step.into()),
        parent: n.parent.map(|(node, branch)| Parent {
            node: node.into(),
            branch: branch.into(),
        }),
        status: state,
        operationKey: n.operation_key.map(key),
        attemptCount: n.attempt.into(),
        retryAt: if n.phase == Phase::RetryWait {
            n.wake_at.map(Int::from)
        } else {
            None
        },
        wakeAt: n.wake_at.map(Int::from),
        error: if n.phase == Phase::Blocked(crate::BlockReason::StorageLimit) {
            Some(failure(profile, &Failure::Capacity))
        } else {
            n.failure.as_ref().map(|e| failure(profile, e))
        },
        certainty,
        branchProgress: if n.children.is_empty() {
            None
        } else {
            Some(BranchProgress {
                total: n.children.len().into(),
                completed: n.children.len().saturating_sub(n.remaining as usize).into(),
                children: n.children.iter().copied().map(Nat::from).collect(),
            })
        },
        details: fields(profile.details(&n.data)),
    }
}
fn summary<D, E>(saved: &Snapshot<D, E>, workflow: &str, updated: u64) -> Summary {
    Summary {
        id: saved.id.into(),
        workflowId: workflow.into(),
        version: saved.version.into(),
        status: status(saved),
        createdAt: saved.created_at.into(),
        updatedAt: updated.into(),
        finishedAt: saved.finished_at.map(Int::from),
    }
}

/// A visit is identified by its retained Entered event's stored sequence. A
/// per-node key.visit is not a global trace ID. Without that actual association
/// we export current state only, never invent an invocation or historical step.
fn visits<D, E, P: Profile<D, E>>(
    saved: &Snapshot<D, E>,
    events: &[crate::TraceEvent],
    profile: &P,
) -> (Vec<Visit>, Vec<Nat>, bool) {
    use std::collections::BTreeMap;
    let mut rows = Vec::<Visit>::new();
    let mut indices = BTreeMap::new();
    let mut known = Vec::new();
    for event in events {
        if event.kind == crate::EventKind::Entered {
            indices.insert(event.key, rows.len());
            rows.push(Visit {
                instructions: None,
                id: event.sequence.into(),
                key: key(event.key),
                operationKey: None,
                nodeId: None,
                parent: None,
                status: VisitStatus::Ready,
                enteredAt: event.at.into(),
                updatedAt: event.at.into(),
                finishedAt: None,
                attemptCount: event.attempt.into(),
                attempts: vec![],
                attemptsTruncated: false,
                retryAt: None,
                wakeAt: None,
                error: None,
                certainty: Certainty::NotStarted,
                branchProgress: None,
                details: vec![],
            });
            known.push(true);
        }
        let Some(&index) = indices.get(&event.key) else {
            continue;
        };
        let visit = &mut rows[index];
        visit.updatedAt = event.at.into();
        visit.attemptCount = event.attempt.into();
        match event.kind {
            crate::EventKind::AttemptStarted => {
                visit.status = VisitStatus::Running;
                visit.certainty = Certainty::Pending;
                visit.attempts.push(Attempt {
                    metrics: None,
                    attempt: event.attempt.into(),
                    startedAt: event.at.into(),
                    finishedAt: None,
                    certainty: Certainty::Pending,
                    error: None,
                });
                known[index] = true;
            }
            crate::EventKind::Received => {
                visit.status = VisitStatus::Received;
                // Compact events retain no response payload or outcome certainty.
                visit.certainty = Certainty::Unknown;
                if let Some(attempt) = visit
                    .attempts
                    .last_mut()
                    .filter(|a| small(&a.attempt) == Some(u64::from(event.attempt)))
                {
                    attempt.finishedAt = Some(event.at.into());
                    attempt.certainty = Certainty::Unknown;
                }
                known[index] = true;
            }
            crate::EventKind::Waiting => {
                visit.status = VisitStatus::Waiting;
                known[index] = true;
            }
            crate::EventKind::RetryScheduled => {
                visit.status = VisitStatus::Retrying;
                visit.certainty = Certainty::Unknown;
                known[index] = true;
            }
            crate::EventKind::Completed | crate::EventKind::Failed => {
                visit.status = if event.kind == crate::EventKind::Completed {
                    VisitStatus::Completed
                } else {
                    VisitStatus::Failed
                };
                visit.finishedAt = Some(event.at.into());
                if event.attempt != 0 {
                    visit.certainty = Certainty::Unknown;
                }
                known[index] = true;
            }
            // The saved event does not retain a block reason. Current nodes can
            // supply it; historical visits lacking that fact remain unavailable.
            crate::EventKind::Blocked => {
                known[index] = false;
            }
            _ => {}
        }
    }
    let mut active = Vec::new();
    for node in &saved.nodes {
        let Some(&index) = indices.get(&node.key) else {
            continue;
        };
        let current = current(node, profile);
        let parent = node.parent.and_then(|(parent, branch)| {
            saved
                .nodes
                .iter()
                .find(|candidate| candidate.key.node == parent)
                .and_then(|parent| indices.get(&parent.key))
                .map(|&parent| VisitParent {
                    visit: rows[parent].id.clone(),
                    branch: branch.into(),
                })
        });
        let visit = &mut rows[index];
        active.push(visit.id.clone());
        visit.nodeId = current.nodeId;
        visit.operationKey = current.operationKey;
        visit.status = current.status;
        visit.attemptCount = current.attemptCount;
        visit.retryAt = current.retryAt;
        visit.wakeAt = current.wakeAt;
        visit.error = current.error;
        visit.certainty = current.certainty;
        visit.branchProgress = current.branchProgress;
        visit.details = current.details;
        visit.parent = parent;
        known[index] = true;
    }
    let truncated = active.len() != saved.nodes.len() || known.iter().any(|known| !known);
    for visit in &mut rows {
        visit.attemptsTruncated =
            small(&visit.attemptCount).unwrap_or(u64::MAX) > visit.attempts.len() as u64;
    }
    (
        rows.into_iter()
            .zip(known)
            .filter_map(|(row, known)| known.then_some(row))
            .collect(),
        active,
        truncated,
    )
}
/// Query routing scans at most 127 records and returns at most 64 authorized
/// executions. Invalid oversized client cursors return an empty result.
pub fn route<
    A: Access,
    D: PayloadContract + PayloadSize + Clone,
    E: PayloadContract + PayloadSize + Clone,
    P: Profile<D, E>,
>(
    engine: &EngineView<'_, A, D, E>,
    profile: &P,
    caller: Principal,
    request: Request,
    now: u64,
) -> Result<Response<P::Status>> {
    let workflow = P::ID;
    match request {
        Request::Definition => Ok(Response::Definition(profile.graph())),
        Request::Executions(query) => {
            let size = limit(&query.limit, 64);
            let from = match query.from {
                Some(ref value) => match small(value) {
                    Some(v) => Some(v),
                    None => {
                        return Ok(Response::Executions(Page {
                            items: vec![],
                            nextFrom: None,
                            limit: size.into(),
                        }));
                    }
                },
                None => None,
            };
            let page = engine.execution_page(from, 127)?;
            let mut items = Vec::new();
            let mut next = page.next_from;
            let mut rows = page.entries.into_iter().peekable();
            while let Some(saved) = rows.next() {
                if saved.expires_at.is_some_and(|at| now >= at)
                    || !profile.authorize(caller, &saved)
                {
                    continue;
                }
                let metadata = engine.history_metadata(saved.id)?;
                items.push(summary(
                    &saved,
                    workflow,
                    saved
                        .finished_at
                        .or(metadata.last_at)
                        .unwrap_or(saved.created_at),
                ));
                if items.len() == size {
                    next = rows.peek().map(|s| s.id).or(next);
                    break;
                }
            }
            Ok(Response::Executions(Page {
                items,
                nextFrom: next.map(Nat::from),
                limit: size.into(),
            }))
        }
        Request::Status(id) => {
            let saved = match small(&id) {
                Some(id) => engine.status(id, now)?,
                None => None,
            };
            Ok(Response::Status(
                saved
                    .filter(|s| profile.authorize(caller, s))
                    .map(|s| profile.status(&s)),
            ))
        }
        Request::Snapshot(query) => {
            let Some(saved) = small(&query.id)
                .map(|id| engine.status(id, now))
                .transpose()?
                .flatten()
            else {
                return Ok(Response::Snapshot(None));
            };
            if query
                .version
                .as_ref()
                .is_some_and(|v| small(v) != Some(u64::from(saved.version)))
                || !profile.authorize(caller, &saved)
            {
                return Ok(Response::Snapshot(None));
            }
            let events = if let Some(page) = query.history.as_ref() {
                engine.history(saved.id, small(&page.from).unwrap_or(u64::MAX), 128)?
            } else {
                vec![]
            };
            let metadata = engine.history_metadata(saved.id)?;
            let trace = engine.tracing(saved.id)?.unwrap_or((false, 0));
            // A bounded, recent projection of existing records. Normal workflow
            // execution records exactly the same data with this inspector absent.
            let recent_from = metadata.next_sequence.saturating_sub(128);
            let (visits, active_visit_ids, visits_truncated) = if trace.0 {
                visits(
                    &saved,
                    &engine.history(saved.id, recent_from, 128)?,
                    profile,
                )
            } else {
                (vec![], vec![], false)
            };
            let expected_signature = profile.definition_signature(engine.namespace()?);
            let definition_differs = saved.version != P::VERSION
                || expected_signature.is_some_and(|expected| saved.signature != Some(expected));
            let first = metadata.first_sequence;
            let next = metadata.next_sequence;
            let history = query
                .history
                .as_ref()
                .map(|page| history_page(&events, metadata, trace, page));
            let execution = Execution {
                id: saved.id.into(),
                workflowId: workflow.into(),
                version: saved.version.into(),
                status: if definition_differs && matches!(saved.status, EngineStatus::Running) {
                    Status::DefinitionChanged
                } else {
                    status(&saved)
                },
                createdAt: saved.created_at.into(),
                updatedAt: saved
                    .finished_at
                    .or(metadata.last_at)
                    .unwrap_or(saved.created_at)
                    .into(),
                finishedAt: saved.finished_at.map(Int::from),
                current: saved.nodes.iter().map(|n| current(n, profile)).collect(),
                tracing: if trace.0 {
                    Tracing::On(Trace {
                        session: trace.1.into(),
                        since: metadata.first_at.unwrap_or(saved.created_at).into(),
                        partial: true,
                    })
                } else {
                    Tracing::Off
                },
                visits,
                activeVisitIds: active_visit_ids,
                progress: vec![],
                visitsTruncated: trace.0 && (visits_truncated || first != 0 || recent_from != 0),
                details: fields(profile.details(&saved.input)),
                error: match &saved.status {
                    EngineStatus::Failed(e) => Some(failure(profile, e)),
                    _ => None,
                },
                history: HistorySummary {
                    firstSequence: first.into(),
                    nextSequence: next.into(),
                    truncated: first != 0,
                    retained: metadata.retained.into(),
                    limit: metadata.capacity.into(),
                },
            };
            Ok(Response::Snapshot(Some(Bundle {
                snapshot: SnapshotView {
                    graph: if saved.version == P::VERSION
                        && expected_signature.is_some()
                        && expected_signature == saved.signature
                    {
                        profile.graph()
                    } else {
                        None
                    },
                    execution,
                },
                history,
                status: Some(profile.status(&saved)),
                boundary: None,
            })))
        }
        Request::History(query) => {
            let Some(saved) = small(&query.id)
                .map(|id| engine.status(id, now))
                .transpose()?
                .flatten()
            else {
                return Ok(Response::History(None));
            };
            if small(&query.version) != Some(u64::from(saved.version))
                || !profile.authorize(caller, &saved)
            {
                return Ok(Response::History(None));
            }
            let events =
                engine.history(saved.id, small(&query.page.from).unwrap_or(u64::MAX), 128)?;
            Ok(Response::History(Some(history_page(
                &events,
                engine.history_metadata(saved.id)?,
                engine.tracing(saved.id)?.unwrap_or((false, 0)),
                &query.page,
            ))))
        }
        Request::Revisions(id) => {
            let saved = match small(&id) {
                Some(id) => engine.status(id, now)?,
                None => None,
            };
            Ok(Response::Revisions(
                saved
                    .filter(|s| profile.authorize(caller, s))
                    .map(|s| Revisions {
                        versions: vec![s.version.into()],
                        truncated: false,
                        activeVersion: Some(s.version.into()),
                    }),
            ))
        }
        Request::Archives(query) => Ok(Response::Archives(ArchivePage {
            items: vec![],
            nextFrom: None,
            limit: limit(&query.limit, 64).into(),
        })),
    }
}
// Compact engine events do not contain historical payloads, deadlines or
// instruction scopes. This projection reports only recorded facts. Snapshot
// tracing explicitly marks its incomplete historical visit view as partial.
fn history_page(
    events: &[crate::TraceEvent],
    metadata: crate::HistoryMetadata,
    trace: (bool, u64),
    page: &PageRequest,
) -> HistoryPage {
    let start = small(&page.from).unwrap_or(u64::MAX);
    let size = limit(&page.limit, 128);
    let first = metadata.first_sequence;
    let next = metadata.next_sequence;
    let mut retained = events
        .iter()
        .filter(|e| e.sequence >= start)
        .take(size + 1)
        .collect::<Vec<_>>();
    let next_from = if retained.len() > size {
        retained.pop().map(|e| Nat::from(e.sequence))
    } else {
        retained
            .last()
            .and_then(|e| (e.sequence.saturating_add(1) < next).then(|| Nat::from(e.sequence + 1)))
    };
    let projected = retained
        .into_iter()
        .map(|event| {
            use crate::EventKind as K;
            let kind = match event.kind {
                K::Entered => EventKind::Entered,
                K::AttemptStarted => EventKind::AttemptStarted(AttemptStarted {
                    attempt: event.attempt.into(),
                }),
                K::Completed => EventKind::Completed(Completed { ok: true }),
                K::Failed => EventKind::Completed(Completed { ok: false }),
                K::Restored => EventKind::Restored,
                _ => EventKind::Observed,
            };
            Event {
                sequence: event.sequence.into(),
                at: event.at.into(),
                visit: events
                    .iter()
                    .find(|entered| {
                        entered.key == event.key && entered.kind == crate::EventKind::Entered
                    })
                    .map(|entered| entered.sequence.into()),
                key: Some(key(event.key)),
                operationKey: None,
                nodeId: None,
                kind,
                error: None,
                context: None,
            }
        })
        .collect();
    HistoryPage {
        session: trace.0.then(|| trace.1.into()),
        events: projected,
        firstSequence: first.into(),
        nextSequence: next.into(),
        nextFrom: next_from,
        truncated: first != 0,
        limit: size.into(),
    }
}
