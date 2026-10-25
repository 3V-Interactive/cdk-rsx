//! Experiment-only instruction attribution. Never part of the production Store.
//!
//! Spans report gross instrumented intervals, not overhead-corrected estimates.
//! Inclusive children are removed exactly once from their immediate parent.
//! Call `prepare` before timing in BOTH profiled and unprofiled artifacts.
use std::cell::UnsafeCell;

macro_rules! phases {
    ($($phase:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u16)]
        pub enum Phase { $($phase),+ }
        pub const PHASES: &[Phase] = &[$(Phase::$phase),+];
        impl Phase {
            pub const fn name(self) -> &'static str {
                match self { $(Self::$phase => stringify!($phase)),+ }
            }
        }
    }
}
phases! {
    EndpointBody, ModuleAccess, Operation, Warmup, Calibration,
    MapPut, MapEntryCodec, MapDescend, MapLoad, MapNodeDecode, MapCompare,
    MapSave, MapRepack, MapPayloadRead, MapNodeAllocate, MapReferences, MapLeafSplit, MapBranchSplit,
    BindingAccess, BindingField, ActorAdmission,
    StoreWriteScope, StoreFinalize, StoreDescriptor, StoreDescriptorLoad,
    StoreDirectory, StoreObjectAdmission, StoreBlockAdmission, StoreBlockDecode,
    StorePrivateRead, StoreCheckedRead, StorePublish, StoreDescriptorWrite,
    StorePrivateAllocate, StorePoolLookup, StorePoolSlab, StoreGroupAllocate,
    StoreGroupAdmission, StoreAllocate, StoreBuddyAllocate, StoreInitialize,
    StoreFree, StoreReferences, StoreRetirement, StoreHeaderRead,
    StoreWriteBlocks, StoreObjectWrite,
    RuntimeAllocate,
    RuntimeFree,
    RuntimeResize,
    MemoryRead, MemoryWrite, MemoryLend, MemoryGrow, MemorySize,
}
const COUNT: usize = PHASES.len();
const DEPTH: usize = 64;
#[derive(Clone, Copy, Default)]
struct Counts {
    calls: u64,
    inclusive: u64,
    exclusive: u64,
}
#[derive(Clone, Copy, Default)]
struct Frame {
    phase: u16,
    in_operation: bool,
    start: u64,
    children: u64,
}
struct State {
    active: bool,
    overflow: bool,
    depth: usize,
    max_depth: usize,
    spans: u64,
    start: u64,
    counts: [Counts; COUNT],
    operation_counts: [Counts; COUNT],
    stack: [Frame; DEPTH],
}
impl State {
    const fn new() -> Self {
        Self {
            active: false,
            overflow: false,
            depth: 0,
            max_depth: 0,
            spans: 0,
            start: 0,
            counts: [Counts {
                calls: 0,
                inclusive: 0,
                exclusive: 0,
            }; COUNT],
            operation_counts: [Counts {
                calls: 0,
                inclusive: 0,
                exclusive: 0,
            }; COUNT],
            stack: [Frame {
                phase: 0,
                in_operation: false,
                start: 0,
                children: 0,
            }; DEPTH],
        }
    }
}
#[repr(align(65536))]
struct SingleThread(UnsafeCell<State>);
// The IC executes one Wasm thread. Diagnostic native callers must serialize use.
unsafe impl Sync for SingleThread {}
static STATE: SingleThread = SingleThread(UnsafeCell::new(State::new()));

#[cfg(target_arch = "wasm64")]
#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn performance_counter(counter: i32) -> i64;
}
#[inline(always)]
fn counter() -> u64 {
    #[cfg(target_arch = "wasm64")]
    {
        unsafe { performance_counter(0) as u64 }
    }
    #[cfg(not(target_arch = "wasm64"))]
    {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::Relaxed)
    }
}
/// Touch the same entire fixed buffer in both artifacts before the measured call.
/// Volatile byte writes prevent disabled-profile LTO from removing the buffer.
pub fn prepare() {
    unsafe {
        let ptr = STATE.0.get().cast::<u8>();
        for i in 0..std::mem::size_of::<State>() {
            ptr.add(i).write_volatile(0);
        }
    }
}
pub fn buffer_address() -> u64 {
    STATE.0.get() as usize as u64
}
pub const fn buffer_bytes() -> usize {
    std::mem::size_of::<State>()
}
/// Reset counters, then enable attribution. Existing inactive guards stay inert.
pub fn start() {
    prepare();
    unsafe {
        (*STATE.0.get()).start = counter();
        (*STATE.0.get()).active = cfg!(feature = "profile");
    }
}
#[derive(Debug)]
pub struct PhaseRecord {
    pub name: &'static str,
    pub calls: u64,
    pub inclusive: u64,
    pub exclusive: u64,
}
#[derive(Debug)]
pub struct Snapshot {
    pub phases: Vec<PhaseRecord>,
    /// Spans contained by the Operation root, including that root itself.
    /// With exactly one Operation root, exclusive totals sum to its inclusive interval.
    pub operation_phases: Vec<PhaseRecord>,
    pub spans: u64,
    pub max_depth: u32,
    pub overflow: bool,
    pub unfinished_depth: u32,
    pub total: u64,
    pub buffer_address: u64,
    pub buffer_bytes: u64,
}
/// Stops attribution BEFORE allocating the result vector. Nonzero unfinished
/// depth or overflow invalidates attribution and must be rejected by the runner.
pub fn finish() -> Snapshot {
    let end = counter();
    unsafe {
        let s = &mut *STATE.0.get();
        s.active = false;
        Snapshot {
            phases: PHASES
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let c = s.counts[i];
                    (c.calls != 0).then_some(PhaseRecord {
                        name: p.name(),
                        calls: c.calls,
                        inclusive: c.inclusive,
                        exclusive: c.exclusive,
                    })
                })
                .collect(),
            operation_phases: PHASES
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let c = s.operation_counts[i];
                    (c.calls != 0).then_some(PhaseRecord {
                        name: p.name(),
                        calls: c.calls,
                        inclusive: c.inclusive,
                        exclusive: c.exclusive,
                    })
                })
                .collect(),
            spans: s.spans,
            max_depth: s.max_depth as u32,
            overflow: s.overflow,
            unfinished_depth: s.depth as u32,
            total: end.saturating_sub(s.start),
            buffer_address: buffer_address(),
            buffer_bytes: buffer_bytes() as u64,
        }
    }
}
#[inline(always)]
pub fn current_phase() -> u16 {
    if !cfg!(feature = "profile") {
        return u16::MAX;
    }
    unsafe {
        let s = &*STATE.0.get();
        if s.active && s.depth != 0 {
            s.stack[s.depth - 1].phase
        } else {
            u16::MAX
        }
    }
}
#[must_use]
pub struct Span {
    depth: usize,
}
impl Span {
    #[inline(always)]
    pub fn enter(phase: Phase) -> Self {
        if !cfg!(feature = "profile") {
            return Self { depth: usize::MAX };
        }
        unsafe {
            let s = &mut *STATE.0.get();
            if !s.active {
                return Self { depth: usize::MAX };
            }
            if s.depth == DEPTH {
                s.overflow = true;
                return Self { depth: usize::MAX };
            }
            let depth = s.depth;
            s.stack[depth] = Frame {
                phase: phase as u16,
                in_operation: phase == Phase::Operation
                    || (depth != 0 && s.stack[depth - 1].in_operation),
                start: counter(),
                children: 0,
            };
            s.depth += 1;
            s.max_depth = s.max_depth.max(s.depth);
            s.spans += 1;
            Self { depth }
        }
    }
}
impl Drop for Span {
    #[inline(always)]
    fn drop(&mut self) {
        if !cfg!(feature = "profile") || self.depth == usize::MAX {
            return;
        }
        let end = counter();
        unsafe {
            let s = &mut *STATE.0.get();
            if !s.active {
                return;
            }
            if s.depth != self.depth + 1 {
                s.overflow = true;
                return;
            }
            let frame = s.stack[self.depth];
            let elapsed = end.saturating_sub(frame.start);
            if elapsed < frame.children {
                s.overflow = true;
            }
            s.depth = self.depth;
            let c = &mut s.counts[frame.phase as usize];
            c.calls += 1;
            c.inclusive += elapsed;
            c.exclusive += elapsed.saturating_sub(frame.children);
            if frame.in_operation {
                let c = &mut s.operation_counts[frame.phase as usize];
                c.calls += 1;
                c.inclusive += elapsed;
                c.exclusive += elapsed.saturating_sub(frame.children);
            }
            if self.depth != 0 {
                s.stack[self.depth - 1].children += elapsed;
            }
        }
    }
}
