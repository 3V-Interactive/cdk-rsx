//! Opt-in instruction attribution. All probes compile away in ordinary builds.
//! Nested phase counters are subsets of enclosing bodies, not additive totals.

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
            Operation::Receive => cdk_rsx::page_profile::labels::RECEIVE,
            Operation::Process => cdk_rsx::page_profile::labels::PROCESS,
            Operation::Fanout => cdk_rsx::page_profile::labels::FANOUT,
            Operation::Prepare => cdk_rsx::page_profile::labels::PREPARE,
            Operation::Finish => cdk_rsx::page_profile::labels::FINISH,
            Operation::WorkflowStep => cdk_rsx::page_profile::labels::WORKFLOW_STEP,
            Operation::WorkflowCompletion => cdk_rsx::page_profile::labels::WORKFLOW_COMPLETION,
            Operation::WorkflowNativeReply => cdk_rsx::page_profile::labels::WORKFLOW_NATIVE_REPLY,
            Operation::WorkflowReadiness => cdk_rsx::page_profile::labels::WORKFLOW_READINESS,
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
            Phase::Router => cdk_rsx::page_profile::labels::ROUTER,
            Phase::PrefixStorage => cdk_rsx::page_profile::labels::PREFIX_STORAGE,
            Phase::FrameRead => cdk_rsx::page_profile::labels::FRAME_READ,
            Phase::AcknowledgementRemoval => cdk_rsx::page_profile::labels::ACK_REMOVAL,
            Phase::WorkflowCommand => cdk_rsx::page_profile::labels::WORKFLOW_COMMAND,
            Phase::SchedulerReconcile => cdk_rsx::page_profile::labels::SCHEDULER_RECONCILE,
            Phase::ControllerTurn => cdk_rsx::page_profile::labels::CONTROLLER_TURN,
            Phase::WireEncode => cdk_rsx::page_profile::labels::PEER_ENCODE,
            Phase::WireDecode => cdk_rsx::page_profile::labels::PEER_DECODE,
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
