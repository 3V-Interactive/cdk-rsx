//! Source-compatible business counters and actual library diagnostics.
//! Motoko RTS/GC counters have no Rust equivalent and are deliberately absent.
use crate::chat::selectors::{Counts, Latency};
use cdk_rsx::wire::Nat;

/// Snapshots are read-only and must all come from the same root read scope.
pub struct Snapshot {
    pub admitted: u64,
    pub rejected: u64,
    pub runtime: cdk_rsx_takt::runtime::Stats,
    pub workflow: cdk_rsx_takt::runtime::WorkflowMetrics,
    pub transport: cdk_rsx_reactor::Stats,
    pub metrics: cdk_rsx_reactor::Metrics,
    pub scheduler: cdk_rsx_reactor::scheduler::Stats,
    /// Actual immediate timer/controller state; never inferred from ready count.
    pub immediate_armed: u64,
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Stats {
    pub users: Nat,
    pub channels: Nat,
    pub memberships: Nat,
    #[serde(rename = "channelMessages")]
    pub channel_messages: Nat,
    #[serde(rename = "directMessages")]
    pub direct_messages: Nat,
    #[serde(rename = "directCopies")]
    pub direct_copies: Nat,
    #[serde(rename = "retainedMessages")]
    pub retained_messages: Nat,
    pub evicted: Nat,
    pub admitted: Nat,
    pub rejected: Nat,
    pub pending: Nat,
    pub completed: Nat,
    pub failed: Nat,
    pub latency: Latency,
    pub workflow: Workflow,
    pub transport: Transport,
    pub metrics: TransportMetrics,
    pub scheduler: Scheduler,
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Workflow {
    pub entered: Nat,
    pub completed: Nat,
    pub failed: Nat,
    pub attempts: Nat,
    pub admitted: Nat,
    pub succeeded: Nat,
    #[serde(rename = "failedExecutions")]
    pub failed_executions: Nat,
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Transport {
    pub outgoing: Nat,
    pub incoming: Nat,
    pub completions: Nat,
    #[serde(rename = "activeCalls")]
    pub active_calls: Nat,
    #[serde(rename = "peakActiveCalls")]
    pub peak_active_calls: Nat,
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct TransportMetrics {
    #[serde(rename = "sentBatches")]
    pub sent_batches: Nat,
    #[serde(rename = "receivedBatches")]
    pub received_batches: Nat,
    pub acknowledgements: Nat,
    #[serde(rename = "callFailures")]
    pub call_failures: Nat,
    #[serde(rename = "sentRequests")]
    pub sent_requests: Nat,
    #[serde(rename = "sentResults")]
    pub sent_results: Nat,
    #[serde(rename = "sentNotifications")]
    pub sent_notifications: Nat,
    #[serde(rename = "sentEvents")]
    pub sent_events: Nat,
    #[serde(rename = "acceptedFrames")]
    pub accepted_frames: Nat,
    #[serde(rename = "duplicateFrames")]
    pub duplicate_frames: Nat,
    #[serde(rename = "processedRequests")]
    pub processed_requests: Nat,
    #[serde(rename = "processedNotifications")]
    pub processed_notifications: Nat,
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Scheduler {
    pub drivers: Nat,
    pub ready: Nat,
    #[serde(rename = "callbackUnits")]
    pub callback_units: Nat,
    pub permits: Nat,
    #[serde(rename = "immediateArmed")]
    pub immediate_armed: Nat,
    pub turns: Nat,
    pub steps: Nat,
    #[serde(rename = "instructionYields")]
    pub instruction_yields: Nat,
}

impl Stats {
    pub fn from_snapshot(counts: Counts, latency: Latency, snapshot: Snapshot) -> Self {
        let Snapshot {
            admitted,
            rejected,
            runtime,
            workflow,
            transport,
            metrics,
            scheduler,
            immediate_armed,
        } = snapshot;
        Self {
            users: counts.users,
            channels: counts.channels,
            memberships: counts.memberships,
            channel_messages: counts.channel_messages,
            direct_messages: counts.direct_messages,
            direct_copies: counts.direct_copies,
            retained_messages: counts.retained_messages,
            evicted: counts.evicted,
            admitted: admitted.into(),
            rejected: rejected.into(),
            pending: runtime.pending.into(),
            completed: workflow.succeeded.into(),
            failed: workflow.failed_executions.into(),
            latency,
            workflow: Workflow {
                entered: workflow.entered.into(),
                completed: workflow.completed.into(),
                failed: workflow.failed.into(),
                attempts: workflow.attempts.into(),
                admitted: workflow.admitted.into(),
                succeeded: workflow.succeeded.into(),
                failed_executions: workflow.failed_executions.into(),
            },
            transport: Transport {
                outgoing: transport.outgoing.into(),
                incoming: transport.incoming.into(),
                completions: transport.completions.into(),
                active_calls: transport.active_calls.into(),
                peak_active_calls: transport.peak_active_calls.into(),
            },
            metrics: TransportMetrics {
                sent_batches: metrics.sent_batches.into(),
                received_batches: metrics.received_batches.into(),
                acknowledgements: metrics.acknowledgements.into(),
                call_failures: metrics.call_failures.into(),
                sent_requests: metrics.sent_requests.into(),
                sent_results: metrics.sent_results.into(),
                sent_notifications: metrics.sent_notifications.into(),
                sent_events: metrics.sent_events.into(),
                accepted_frames: metrics.accepted_frames.into(),
                duplicate_frames: metrics.duplicate_frames.into(),
                processed_requests: metrics.processed_requests.into(),
                processed_notifications: metrics.processed_notifications.into(),
            },
            scheduler: Scheduler {
                drivers: (scheduler.drivers as u64).into(),
                ready: scheduler.ready.into(),
                callback_units: scheduler.callback_units.into(),
                permits: scheduler.permits.into(),
                immediate_armed: immediate_armed.into(),
                turns: scheduler.turns.into(),
                steps: scheduler.steps.into(),
                instruction_yields: scheduler.instruction_yields.into(),
            },
        }
    }
}
