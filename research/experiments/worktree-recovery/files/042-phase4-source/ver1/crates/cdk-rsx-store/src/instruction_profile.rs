//! Experimental synchronous instruction attribution; isolated benchmark only.
//! Inclusive spans nest. Exclusive counters subtract measured child spans, so
//! their sum does not double-count nested work. Probe bookkeeping remains in
//! the enclosing category; these are instrumented costs, not corrected costs.
#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub enum Phase {
    EmptyProbe,
    WorkflowAdmission,
    WorkflowSelection,
    WorkflowLocal,
    WorkflowLaunch,
    WorkflowReply,
    WorkflowConsume,
    WorkflowDeadline,
    WorkflowRetention,
    WorkflowTrace,
    WorkflowPayloadBound,
    ExecutionRead,
    NodeRead,
    ExecutionSave,
    NodeSave,
    ModuleGet,
    ModuleProjection,
    ModuleEdit,
    NativeCellNew,
    NativeCellGet,
    NativeCellSet,
    NativeLower,
    NativeLift,
    NativeDynamicCreate,
    NativeDynamicRead,
    ReferenceCollect,
    ReferenceApply,
    NativeMapRead,
    NativeMapWrite,
    NativeQueueRead,
    NativeQueueWrite,
    NativeVectorRead,
    NativeVectorWrite,
    ResourceCreate,
    MetadataRead,
    MetadataWrite,
    Allocation,
    OwnershipRetain,
    OwnershipRelease,
    Reclamation,
    DisposalFinalize,
    SdkArgumentCopy,
    SdkArgumentDecode,
    SdkReplyEncode,
    SdkReplySend,
    SdkCallEncode,
    SdkCallDecode,
    SdkCallDispatch,
    SdkCallbackCopy,
    RootAcquire,
    RootRelease,
    TransportWireConvert,
    TransportWireEncode,
    TransportWireDecode,
    SchedulerRun,
    SchedulerReconcile,
    TimerDispatch,
    ExecutorPoll,
}
pub const COUNT: usize = Phase::ExecutorPoll as usize + 1;
const NAMES: [&str; COUNT] = [
    "empty_probe", "workflow_admission", "workflow_selection", "workflow_local",
    "workflow_launch", "workflow_reply", "workflow_consume", "workflow_deadline",
    "workflow_retention", "workflow_trace", "workflow_payload_bound", "execution_read",
    "node_read", "execution_save", "node_save", "module_get", "module_projection",
    "module_edit", "native_cell_new", "native_cell_get", "native_cell_set",
    "native_lower", "native_lift", "native_dynamic_create", "native_dynamic_read",
    "reference_collect", "reference_apply", "native_map_read_session",
    "native_map_write_session", "native_queue_read_session", "native_queue_write_session",
    "native_vector_read_session", "native_vector_write_session", "resource_create",
    "metadata_read", "metadata_write", "allocation", "ownership_retain",
    "ownership_release", "reclamation", "disposal_finalize",
    "sdk_argument_copy", "candid_cached_decode", "candid_cached_encode", "sdk_reply_send", "sdk_call_encode", "sdk_call_decode", "sdk_call_dispatch", "sdk_callback_copy", "root_acquire", "root_release", "transport_wire_convert", "transport_wire_encode", "transport_wire_decode", "scheduler_run", "scheduler_reconcile", "timer_dispatch", "executor_drain",
];
#[derive(Clone, Copy, Debug, Default)]
pub struct Counter {
    pub count: u64,
    pub inclusive: u64,
    pub exclusive: u64,
    pub maximum: u64,
    /// Optional workload units: physical slot bytes for Cell operations, actual
    /// copied elements/bytes for dynamic fields. Zero means not counted.
    pub units: u64,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub enabled: bool,
    pub depth: u32,
    pub active_mask: u64,
    pub overflows: u64,
    pub rows: Vec<(&'static str, Counter)>,
}
#[cfg(feature = "instruction-profile")]
mod enabled {
    use super::*;
    use std::cell::RefCell;
    const DEPTH: usize = 128;
    #[derive(Clone, Copy, Default)]
    struct Frame { start: u64, children: u64, phase: usize, units: u64 }
    struct State {
        frames: [Frame; DEPTH], counters: [Counter; COUNT], depth: usize, overflows: u64, active_mask: u64, pending_mask: Option<u64>, suspended: bool,
    }
    impl State {
        const fn new() -> Self {
            Self {
                frames: [Frame { start: 0, children: 0, phase: 0, units: 0 }; DEPTH],
                counters: [Counter { count: 0, inclusive: 0, exclusive: 0, maximum: 0, units: 0 }; COUNT],
                depth: 0, overflows: 0, active_mask: (1u64 << COUNT) - 1, pending_mask: None, suspended: false,
            }
        }
        fn enter(&mut self, phase: Phase, units: u64, now: u64) -> Option<usize> {
            if self.depth == DEPTH { self.overflows += 1; return None; }
            let depth = self.depth;
            self.frames[depth] = Frame { start: now, children: 0, phase: phase as usize, units };
            self.depth += 1;
            Some(depth)
        }
        fn exit(&mut self, depth: usize, now: u64) {
            assert_eq!(self.depth, depth + 1, "instruction spans must finish synchronously in LIFO order");
            let frame = self.frames[depth];
            let elapsed = now.checked_sub(frame.start).expect("instruction span crossed an IC message");
            let counter = &mut self.counters[frame.phase];
            counter.count += 1;
            counter.inclusive += elapsed;
            counter.exclusive += elapsed.checked_sub(frame.children).expect("nested span outside parent");
            counter.maximum = counter.maximum.max(elapsed);
            counter.units += frame.units;
            self.depth = depth;
            if depth > 0 { self.frames[depth - 1].children += elapsed; }
            else if let Some(mask)=self.pending_mask.take() { self.active_mask=mask; }
        }
    }
    thread_local! { static STATE: RefCell<State> = const { RefCell::new(State::new()) }; }
    #[inline]
    fn clock() -> u64 {
        #[cfg(target_family = "wasm")]
        { cdk_rsx_sys::performance_counter(0) }
        #[cfg(not(target_family = "wasm"))]
        { 0 }
    }
    pub(super) fn enter(phase: Phase, units: u64) -> Option<usize> {
        STATE.with_borrow_mut(|state| {
            if state.suspended || state.active_mask & (1u64 << phase as usize) == 0 { return None; }
            state.enter(phase, units, clock())
        })
    }
    pub(super) fn exit(depth: usize) {
        let end = clock();
        STATE.with_borrow_mut(|state| state.exit(depth, end));
    }
    pub(super) fn snapshot() -> Snapshot {
        STATE.with_borrow(|state| Snapshot {
            enabled: true, depth: state.depth as u32, overflows: state.overflows, active_mask: state.active_mask,
            rows: NAMES.into_iter().zip(state.counters).collect(),
        })
    }
    pub(super) fn suspend(value: bool) -> bool {
        STATE.with_borrow_mut(|state| core::mem::replace(&mut state.suspended, value))
    }
    pub(super) fn collecting() -> bool { STATE.with_borrow(|state| !state.suspended) }
    pub(super) fn set_mask(mask:u64) {
        STATE.with_borrow_mut(|state| { let mask=mask & ((1u64 << COUNT)-1); if state.depth==0 {state.active_mask=mask;} else {state.pending_mask=Some(mask);} });
    }
    pub(super) fn reset() {
        STATE.with_borrow_mut(|state| {
            assert_eq!(state.depth, 0, "cannot reset active instruction spans");
            *state = State::new();
        });
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn disjoint_self_times_sum_to_outer_span() {
            let mut state = State::new();
            let outer = state.enter(Phase::WorkflowAdmission, 0, 100).unwrap();
            let cell = state.enter(Phase::NativeCellNew, 32, 120).unwrap();
            let lower = state.enter(Phase::NativeLower, 0, 130).unwrap();
            state.exit(lower, 145);
            state.exit(cell, 170);
            state.exit(outer, 200);
            assert_eq!(state.counters[Phase::NativeLower as usize].exclusive, 15);
            assert_eq!(state.counters[Phase::NativeCellNew as usize].exclusive, 35);
            assert_eq!(state.counters[Phase::WorkflowAdmission as usize].exclusive, 50);
            assert_eq!(state.counters.iter().map(|c| c.exclusive).sum::<u64>(), 100);
            assert_eq!(state.counters[Phase::NativeCellNew as usize].units, 32);
        }
        #[test]
        fn recursive_same_phase_counts_instances_without_double_counting() {
            let mut state = State::new();
            let a = state.enter(Phase::ReferenceApply, 0, 10).unwrap();
            let b = state.enter(Phase::ReferenceApply, 0, 20).unwrap();
            state.exit(b, 40);
            state.exit(a, 50);
            let c = state.counters[Phase::ReferenceApply as usize];
            assert_eq!((c.count, c.inclusive, c.exclusive, c.maximum), (2, 60, 40, 40));
        }
        #[test]
        fn stack_overflow_is_explicit_and_does_not_corrupt_parent() {
            let mut state = State::new();
            for depth in 0..DEPTH { assert_eq!(state.enter(Phase::EmptyProbe, 0, 0), Some(depth)); }
            assert_eq!(state.enter(Phase::EmptyProbe, 0, 0), None);
            assert_eq!(state.overflows, 1);
            for depth in (0..DEPTH).rev() { state.exit(depth, 0); }
            assert_eq!(state.depth, 0);
        }
        #[test]
        #[should_panic(expected = "crossed an IC message")]
        fn counter_reset_cannot_silently_produce_a_measurement() {
            let mut state = State::new();
            state.enter(Phase::EmptyProbe, 0, 10);
            state.exit(0, 2);
        }
    }
}
#[must_use]
pub struct Span {
    #[cfg(feature = "instruction-profile")]
    depth: Option<usize>,
    // Scopes are synchronous; do not transfer them to another thread/future.
    marker: core::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for Span {
    #[inline]
    fn drop(&mut self) {
        #[cfg(feature = "instruction-profile")]
        if let Some(depth) = self.depth { enabled::exit(depth); }
    }
}
#[inline]
pub fn span(phase: Phase) -> Span { span_units(phase, 0) }
#[inline]
pub fn span_units(phase: Phase, units: u64) -> Span {
    #[cfg(not(feature = "instruction-profile"))]
    let _ = (phase, units);
    Span {
        #[cfg(feature = "instruction-profile")]
        depth: enabled::enter(phase, units),
        marker: core::marker::PhantomData,
    }
}
#[inline]
pub fn measure<R>(phase: Phase, f: impl FnOnce() -> R) -> R {
    let _span = span(phase);
    f()
}
pub fn snapshot() -> Snapshot {
    #[cfg(feature = "instruction-profile")]
    { enabled::snapshot() }
    #[cfg(not(feature = "instruction-profile"))]
    { Snapshot { enabled: false, depth: 0, overflows: 0, active_mask: 0, rows: Vec::new() } }
}
pub fn reset() {
    #[cfg(feature = "instruction-profile")]
    enabled::reset();
}

/// Diagnostic-only runtime mask; applies after any active outer span ends.
/// Disabled children stay in the enclosing exclusive cost.
pub fn set_mask(mask:u64) {
 #[cfg(feature="instruction-profile")] enabled::set_mask(mask);
 #[cfg(not(feature="instruction-profile"))] let _=mask;
}

/// Query execution must not add temporary prefix work to a saved-counter snapshot.
/// This guard also covers query callback contexts; ordinary message state is unchanged.
#[must_use]
pub struct Suspension {
    #[cfg(feature = "instruction-profile")]
    previous: bool,
    marker: core::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for Suspension {
    fn drop(&mut self) {
        #[cfg(feature = "instruction-profile")]
        enabled::suspend(self.previous);
    }
}
pub fn suspend() -> Suspension {
    Suspension {
        #[cfg(feature = "instruction-profile")]
        previous: enabled::suspend(true),
        marker: core::marker::PhantomData,
    }
}
pub fn collecting() -> bool {
    #[cfg(feature = "instruction-profile")]
    { enabled::collecting() }
    #[cfg(not(feature = "instruction-profile"))]
    { false }
}
#[cfg(all(test, feature = "instruction-profile"))]
mod query_tests {
    use super::*;
    #[test]
    fn query_prefix_and_nested_suppression_do_not_change_snapshot() {
        reset();
        { let _span = span(Phase::SdkArgumentCopy); }
        let before = snapshot();
        { let _query = suspend();
          { let _nested = suspend(); let _span = span(Phase::SdkArgumentDecode); }
          { let _span = span(Phase::SdkArgumentCopy); }
          let during = snapshot();
          assert_eq!(during.depth, 0);
          assert_eq!(during.rows[Phase::SdkArgumentCopy as usize].1.count, before.rows[Phase::SdkArgumentCopy as usize].1.count);
          assert_eq!(during.rows[Phase::SdkArgumentDecode as usize].1.count, 0);
          assert!(!collecting());
        }
        assert!(collecting());
        { let _span = span(Phase::SdkArgumentCopy); }
        assert_eq!(snapshot().rows[Phase::SdkArgumentCopy as usize].1.count, 2);
    }
}
