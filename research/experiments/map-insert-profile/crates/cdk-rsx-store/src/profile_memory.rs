//! Diagnostic ordered backend trace for the isolated insertion experiment.
//!
//! This collector is deliberately outside the production crates. The static
//! buffer and its prewarming exist in control and instrumented builds alike;
//! only recording is feature gated. No event allocates or formats text.
use core::cell::UnsafeCell;

pub const RETAINED_READ: u64 = 1;
pub const RETAINED_WRITE: u64 = 2;
pub const RETAINED_LEND: u64 = 3;
pub const RETAINED_GROW: u64 = 4;
pub const STABLE_READ: u64 = 5;
pub const STABLE_WRITE: u64 = 6;
pub const STABLE_GROW: u64 = 7;
pub const CAPACITY: usize = 4096;

/// A backend invocation, in invocation order. Nested lending callbacks mean
/// these elapsed counters are inclusive and must not simply be summed.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct MemoryEvent {
    pub kind: u64,
    pub phase: u64,
    pub offset: u64,
    pub len: u64,
    /// Actual Wasm source/destination for retained operations; stable offset
    /// for stable operations. The kind distinguishes the address spaces.
    pub native_address: u64,
    /// Copied read destination / copied write source. Zero for lent ranges.
    pub other_address: u64,
    pub start_instructions: u64,
    pub instructions: u64,
}

const EMPTY_EVENT: MemoryEvent = MemoryEvent {
    kind: 0,
    phase: 0,
    offset: 0,
    len: 0,
    native_address: 0,
    other_address: 0,
    start_instructions: 0,
    instructions: 0,
};

#[repr(C, align(65536))]
struct Events([MemoryEvent; CAPACITY]);

struct State {
    events: Events,
    count: usize,
    dropped: u64,
    enabled: bool,
}
struct Collector(UnsafeCell<State>);
// SAFETY: this experiment runs in one IC Wasm thread and does not invoke
// external or reentrant code while the collector is borrowed.
unsafe impl Sync for Collector {}
static COLLECTOR: Collector = Collector(UnsafeCell::new(State {
    events: Events([EMPTY_EVENT; CAPACITY]),
    count: 0,
    dropped: 0,
    enabled: false,
}));

#[derive(Debug)]
pub struct TraceReport {
    pub events: Vec<MemoryEvent>,
    pub dropped: u64,
    pub buffer_address: u64,
    pub buffer_bytes: u64,
}

/// Call before either measured interval, identically in paired controls.
/// Volatile stores touch every OS page; doing this in a prior message would
/// not prewarm the tracker for the execution being measured.
pub fn prepare() {
    // SAFETY: single-threaded diagnostic initialization, before recording.
    unsafe {
        let state = &mut *COLLECTOR.0.get();
        state.enabled = false;
        state.count = 0;
        state.dropped = 0;
        let bytes = state.events.0.as_mut_ptr().cast::<u8>();
        let size = core::mem::size_of::<Events>();
        for offset in (0..size).step_by(4096) {
            bytes.add(offset).write_volatile(0);
        }
        bytes.add(size - 1).write_volatile(0);
    }
}

pub fn start() {
    // SAFETY: one thread, no operation currently holds this state.
    unsafe { (*COLLECTOR.0.get()).enabled = cfg!(feature = "profile-memory") };
}

pub fn stop() {
    // SAFETY: one thread, no operation currently holds this state.
    unsafe { (*COLLECTOR.0.get()).enabled = false };
}

/// Allocates only after recording has stopped; call outside all body timers.
pub fn snapshot() -> TraceReport {
    // SAFETY: caller is outside the measured operation and stop prevents writes.
    unsafe {
        let state = &*COLLECTOR.0.get();
        assert!(!state.enabled, "stop memory tracing before extracting it");
        TraceReport {
            events: state.events.0[..state.count].to_vec(),
            dropped: state.dropped,
            buffer_address: state.events.0.as_ptr() as u64,
            buffer_bytes: core::mem::size_of::<Events>() as u64,
        }
    }
}

pub struct EventGuard {
    index: Option<usize>,
}

#[inline]
pub fn event(
    kind: u64,
    offset: u64,
    len: u64,
    native_address: u64,
    other_address: u64,
) -> EventGuard {
    #[cfg(feature = "profile-memory")]
    {
        // SAFETY: the collector borrow ends before the backend operation runs.
        unsafe {
            let state = &mut *COLLECTOR.0.get();
            if !state.enabled {
                return EventGuard { index: None };
            }
            if state.count == CAPACITY {
                state.dropped += 1;
                return EventGuard { index: None };
            }
            let index = state.count;
            state.count += 1;
            state.events.0[index] = MemoryEvent {
                kind,
                phase: crate::profile::current_phase() as u64,
                offset,
                len,
                native_address,
                other_address,
                start_instructions: counter(),
                instructions: 0,
            };
            EventGuard { index: Some(index) }
        }
    }
    #[cfg(not(feature = "profile-memory"))]
    {
        let _ = (kind, offset, len, native_address, other_address);
        EventGuard { index: None }
    }
}

impl Drop for EventGuard {
    #[inline]
    fn drop(&mut self) {
        #[cfg(feature = "profile-memory")]
        if let Some(index) = self.index {
            let now = counter();
            // SAFETY: this unique event slot exists before its guard is created.
            unsafe {
                let state = &mut *COLLECTOR.0.get();
                let event = &mut state.events.0[index];
                event.instructions = now.saturating_sub(event.start_instructions);
            }
        }
        #[cfg(not(feature = "profile-memory"))]
        let _ = self.index;
    }
}

#[cfg(all(feature = "profile-memory", target_arch = "wasm64"))]
fn counter() -> u64 {
    #[link(wasm_import_module = "ic0")]
    unsafe extern "C" {
        fn performance_counter(kind: i32) -> i64;
    }
    // SAFETY: ordinary IC diagnostic counter, no memory access or callbacks.
    unsafe { performance_counter(0) as u64 }
}

#[cfg(all(feature = "profile-memory", not(target_arch = "wasm64")))]
fn counter() -> u64 {
    0
}
