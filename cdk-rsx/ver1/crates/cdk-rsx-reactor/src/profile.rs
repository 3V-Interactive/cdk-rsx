//! Opt-in instruction attribution. All probes compile away in ordinary builds.
//! Nested phase counters are subsets of enclosing bodies, not additive totals.

/// Page-touch labels for Reactor's shared orchestration profiling.
/// IDs and artifact names are coordinated with the SDK and application labels.
pub mod labels {
    cdk_rsx::page_profile::declare_scope!(pub const RECEIVE = 7, "reactor.receive");
    cdk_rsx::page_profile::declare_scope!(pub const PROCESS = 8, "reactor.process");
    cdk_rsx::page_profile::declare_scope!(pub const FANOUT = 9, "reactor.fanout");
    cdk_rsx::page_profile::declare_scope!(pub const PREPARE = 10, "reactor.prepare");
    cdk_rsx::page_profile::declare_scope!(pub const FINISH = 11, "reactor.finish");
    cdk_rsx::page_profile::declare_scope!(pub const WORKFLOW_STEP = 12, "takt.step");
    cdk_rsx::page_profile::declare_scope!(pub const WORKFLOW_COMPLETION = 13, "takt.completion");
    cdk_rsx::page_profile::declare_scope!(pub const WORKFLOW_NATIVE_REPLY = 14, "takt.native_reply");
    cdk_rsx::page_profile::declare_scope!(pub const WORKFLOW_READINESS = 15, "takt.readiness");
    cdk_rsx::page_profile::declare_scope!(pub const ROUTER = 16, "reactor.router");
    cdk_rsx::page_profile::declare_scope!(pub const PREFIX_STORAGE = 17, "reactor.prefix_storage");
    cdk_rsx::page_profile::declare_scope!(pub const FRAME_READ = 18, "reactor.frame_read");
    cdk_rsx::page_profile::declare_scope!(pub const ACK_REMOVAL = 19, "reactor.ack_removal");
    cdk_rsx::page_profile::declare_scope!(pub const WORKFLOW_COMMAND = 20, "takt.command");
    cdk_rsx::page_profile::declare_scope!(pub const SCHEDULER_RECONCILE = 21, "reactor.reconcile");
    cdk_rsx::page_profile::declare_scope!(pub const CONTROLLER_TURN = 22, "reactor.turn");
    cdk_rsx::page_profile::declare_scope!(pub const PEER_ENCODE = 23, "reactor.peer_encode");
    cdk_rsx::page_profile::declare_scope!(pub const PEER_DECODE = 24, "reactor.peer_decode");
}

#[derive(Clone, Copy, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
#[repr(usize)]
pub enum Operation {
    Receive,
    Process,
    Fanout,
    Prepare,
    Finish,
    WorkflowStep,
    WorkflowCompletion,
    WorkflowNativeReply,
    WorkflowReadiness,
}
impl Operation {
    #[cfg(feature = "instruction-profile")]
    const ALL: [Self; 9] = [
        Self::Receive,
        Self::Process,
        Self::Fanout,
        Self::Prepare,
        Self::Finish,
        Self::WorkflowStep,
        Self::WorkflowCompletion,
        Self::WorkflowNativeReply,
        Self::WorkflowReadiness,
    ];
}
#[derive(Clone, Copy, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
#[repr(usize)]
pub enum Phase {
    Router,
    PrefixStorage,
    FrameRead,
    AcknowledgementRemoval,
    WorkflowCommand,
    SchedulerReconcile,
    ControllerTurn,
    WireEncode,
    WireDecode,
}
impl Phase {
    #[cfg(feature = "instruction-profile")]
    const ALL: [Self; 9] = [
        Self::Router,
        Self::PrefixStorage,
        Self::FrameRead,
        Self::AcknowledgementRemoval,
        Self::WorkflowCommand,
        Self::SchedulerReconcile,
        Self::ControllerTurn,
        Self::WireEncode,
        Self::WireDecode,
    ];
}
#[derive(Clone, Copy, Debug, Default, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Counter {
    pub count: u64,
    pub instructions: u64,
    pub maximum: u64,
}
#[derive(Clone, Copy, Debug, Default, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Boundary {
    pub entry: Counter,
    pub body: Counter,
    pub exit: Counter,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Snapshot {
    pub enabled: bool,
    pub operations: Vec<(Operation, Boundary)>,
    pub phases: Vec<(Phase, Counter)>,
}

#[cfg(feature = "instruction-profile")]
mod enabled {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        pub(super) static COUNTERS: RefCell<([Boundary; 9], [Counter; 9])> =
            RefCell::new(([Boundary::default(); 9], [Counter::default(); 9]));
    }
    #[inline]
    pub(super) fn clock() -> u64 {
        #[cfg(target_family = "wasm")]
        {
            cdk_rsx::api::performance_counter(0)
        }
        #[cfg(not(target_family = "wasm"))]
        {
            0
        }
    }
    pub(super) fn add(counter: &mut Counter, instructions: u64) {
        counter.count += 1;
        counter.instructions += instructions;
        counter.maximum = counter.maximum.max(instructions);
    }
}

/// A single root scope. `body` must enclose exactly the root application closure.
pub struct Scope {
    #[cfg(feature = "instruction-profile")]
    operation: Operation,
    #[cfg(feature = "instruction-profile")]
    last: u64,
}
impl Scope {
    #[inline]
    pub fn body<T>(&mut self, f: impl FnOnce() -> T) -> T {
        #[cfg(feature = "instruction-profile")]
        {
            let entered = enabled::clock();
            enabled::COUNTERS.with_borrow_mut(|(ops, _)| {
                enabled::add(&mut ops[self.operation as usize].entry, entered - self.last)
            });
            let begin = enabled::clock();
            let result = f();
            let end = enabled::clock();
            enabled::COUNTERS.with_borrow_mut(|(ops, _)| {
                enabled::add(&mut ops[self.operation as usize].body, end - begin)
            });
            self.last = enabled::clock();
            result
        }
        #[cfg(not(feature = "instruction-profile"))]
        {
            f()
        }
    }
}
#[inline]
pub fn scoped<T>(operation: Operation, f: impl FnOnce(&mut Scope) -> T) -> T {
    cdk_rsx::page_profile::scope_block!(
        match operation {
            Operation::Receive => labels::RECEIVE,
            Operation::Process => labels::PROCESS,
            Operation::Fanout => labels::FANOUT,
            Operation::Prepare => labels::PREPARE,
            Operation::Finish => labels::FINISH,
            Operation::WorkflowStep => labels::WORKFLOW_STEP,
            Operation::WorkflowCompletion => labels::WORKFLOW_COMPLETION,
            Operation::WorkflowNativeReply => labels::WORKFLOW_NATIVE_REPLY,
            Operation::WorkflowReadiness => labels::WORKFLOW_READINESS,
        },
        {
            #[cfg(feature = "instruction-profile")]
            {
                let mut scope = Scope {
                    operation,
                    last: enabled::clock(),
                };
                let result = f(&mut scope);
                let end = enabled::clock();
                enabled::COUNTERS.with_borrow_mut(|(ops, _)| {
                    enabled::add(&mut ops[operation as usize].exit, end - scope.last)
                });
                result
            }
            #[cfg(not(feature = "instruction-profile"))]
            {
                let _ = operation;
                f(&mut Scope {})
            }
        }
    )
}
#[inline]
pub fn measure<T>(phase: Phase, f: impl FnOnce() -> T) -> T {
    cdk_rsx::page_profile::scope_block!(
        match phase {
            Phase::Router => labels::ROUTER,
            Phase::PrefixStorage => labels::PREFIX_STORAGE,
            Phase::FrameRead => labels::FRAME_READ,
            Phase::AcknowledgementRemoval => labels::ACK_REMOVAL,
            Phase::WorkflowCommand => labels::WORKFLOW_COMMAND,
            Phase::SchedulerReconcile => labels::SCHEDULER_RECONCILE,
            Phase::ControllerTurn => labels::CONTROLLER_TURN,
            Phase::WireEncode => labels::PEER_ENCODE,
            Phase::WireDecode => labels::PEER_DECODE,
        },
        {
            #[cfg(feature = "instruction-profile")]
            {
                let begin = enabled::clock();
                let result = f();
                let elapsed = enabled::clock() - begin;
                enabled::COUNTERS.with_borrow_mut(|(_, phases)| {
                    enabled::add(&mut phases[phase as usize], elapsed)
                });
                result
            }
            #[cfg(not(feature = "instruction-profile"))]
            {
                let _ = phase;
                f()
            }
        }
    )
}
/// Read-only query data; counters survive calls, reset at runtime startup/upgrade.
pub fn snapshot() -> Snapshot {
    #[cfg(feature = "instruction-profile")]
    {
        enabled::COUNTERS.with_borrow(|(ops, phases)| Snapshot {
            enabled: true,
            operations: Operation::ALL
                .into_iter()
                .map(|v| (v, ops[v as usize]))
                .collect(),
            phases: Phase::ALL
                .into_iter()
                .map(|v| (v, phases[v as usize]))
                .collect(),
        })
    }
    #[cfg(not(feature = "instruction-profile"))]
    {
        Snapshot {
            enabled: false,
            operations: vec![],
            phases: vec![],
        }
    }
}

#[cfg(all(test, feature = "instruction-profile"))]
mod tests {
    use super::*;
    #[test]
    fn boundaries_and_nested_phases_preserve_results() {
        let result = scoped(Operation::Process, |scope| {
            scope.body(|| measure(Phase::Router, || Err::<(), _>("rejected")))
        });
        assert_eq!(result, Err("rejected"));
        let snapshot = snapshot();
        assert!(snapshot.enabled);
        let (_, measured) = snapshot.operations[Operation::Process as usize];
        assert_eq!(measured.entry.count, 1);
        assert_eq!(measured.body.count, 1);
        assert_eq!(measured.exit.count, 1);
        assert_eq!(snapshot.phases[Phase::Router as usize].1.count, 1);
    }
}
