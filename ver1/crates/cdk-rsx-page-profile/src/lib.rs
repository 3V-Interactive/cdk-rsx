//! Source scopes for an opt-in final-Wasm page-touch diagnostic.
//!
//! The artifact instrumenter supplies counters. Source markers alone measure
//! nothing. Without `markers`, [`scope`] calls the closure directly and emits
//! neither marker functions nor label metadata.
#![no_std]

/// Maximum number of labels, including the implicit unscoped label at zero.
pub const LABEL_COUNT: u32 = 64;
/// Diagnostic-only scratch bytes. The SDK owns the actual excluded reservation.
pub const SCRATCH_LEN: usize = 2 * 1024 * 1024 + 65_536;
/// Required alignment of the diagnostic reservation, in bytes.
pub const SCRATCH_ALIGN: usize = 65_536;

/// A statically declared diagnostic label. Zero is reserved for unscoped work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Label(u32);

impl Label {
    /// Construct a label. Prefer [`declare_scope!`] to also emit its static name.
    pub const fn new(id: u32) -> Self {
        assert!(
            id > 0 && id < LABEL_COUNT,
            "page-profile label must be 1..64"
        );
        Self(id)
    }

    /// Stable numeric identifier consumed by the artifact instrumenter.
    pub const fn id(self) -> u32 {
        self.0
    }
}

/// Declare a label and, only with markers enabled, its artifact metadata.
///
/// ```
/// cdk_rsx_page_profile::declare_scope!(pub const ADMISSION = 32, "app.admission");
/// assert_eq!(ADMISSION.id(), 32);
/// ```
#[cfg(feature = "markers")]
#[macro_export]
macro_rules! declare_scope {
    ($visibility:vis const $name:ident = $id:literal, $label:literal) => {
        $visibility const $name: $crate::Label = $crate::Label::new($id);
        const _: () = {
            #[cfg(target_family = "wasm")]
            #[used]
            #[unsafe(link_section = "cdk-rsx:page-scopes")]
            static RECORD: [u8; concat!(stringify!($id), "\t", $label, "\n").len()] =
                $crate::__record(concat!(stringify!($id), "\t", $label, "\n"));
        };
    };
}

#[cfg(feature = "markers")]
#[doc(hidden)]
pub const fn __record<const N: usize>(text: &str) -> [u8; N] {
    let bytes = text.as_bytes();
    assert!(bytes.len() == N);
    let mut result = [0; N];
    let mut index = 0;
    while index < N {
        result[index] = bytes[index];
        index += 1;
    }
    result
}

/// Declare a label; ordinary builds omit its artifact metadata.
#[cfg(not(feature = "markers"))]
#[macro_export]
macro_rules! declare_scope {
    ($visibility:vis const $name:ident = $id:literal, $label:literal) => {
        $visibility const $name: $crate::Label = $crate::Label::new($id);
    };
}

/// Label one synchronous call, preserving its result and cleanup behavior.
///
/// Scopes may nest and re-use labels. The tool owns nesting and attribution.
/// Returning a future labels only its construction; the scope ends before the
/// future is polled. No source scope is carried across an await or IC message.
#[inline(always)]
pub fn scope<R>(label: Label, f: impl FnOnce() -> R) -> R {
    #[cfg(feature = "markers")]
    {
        let guard = __enter(label);
        let result = f();
        drop(guard);
        result
    }
    #[cfg(not(feature = "markers"))]
    {
        let _ = label;
        f()
    }
}

// Internal hooks use a block instead of adding another closure. This preserves
// outer control flow and disabled generic code's specialization opportunities.
#[cfg(feature = "markers")]
#[doc(hidden)]
#[macro_export]
macro_rules! scope_block {
    ($label:expr, $body:expr) => {{
        let _cdk_rsx_page_scope = $crate::__enter($label);
        $body
    }};
}

#[cfg(not(feature = "markers"))]
#[doc(hidden)]
#[macro_export]
macro_rules! scope_block {
    ($label:expr, $body:expr) => {
        $body
    };
}

#[cfg(feature = "markers")]
#[cfg_attr(
    target_family = "wasm",
    must_not_suspend = "page scopes cannot cross await"
)]
#[doc(hidden)]
pub struct __ScopeGuard {
    token: u32,
    _not_send: core::marker::PhantomData<*mut ()>,
}

#[cfg(feature = "markers")]
impl Drop for __ScopeGuard {
    #[inline(always)]
    fn drop(&mut self) {
        __cdk_rsx_page_profile_exit(self.token);
    }
}

/// Macro infrastructure; use [`scope`] for ordinary synchronous closures.
#[cfg(feature = "markers")]
#[doc(hidden)]
#[inline(always)]
pub fn __enter(label: Label) -> __ScopeGuard {
    __ScopeGuard {
        token: __cdk_rsx_page_profile_enter(label.0),
        _not_send: core::marker::PhantomData,
    }
}

// These bodies intentionally do no accounting. black_box keeps the call as an
// opaque side effect through LTO; the final tool verifies both signatures and
// replaces the bodies. Keeping function indices avoids rewriting Rust calls.
#[cfg(feature = "markers")]
#[doc(hidden)]
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_enter(label: u32) -> u32 {
    core::hint::black_box(label)
}

#[cfg(feature = "markers")]
#[doc(hidden)]
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_exit(token: u32) {
    core::hint::black_box(token);
}

/// Shared SDK labels. Application labels use IDs 32–63.
pub mod labels {
    crate::declare_scope!(pub const WIRE_ENCODE = 1, "sdk.wire.encode");
    crate::declare_scope!(pub const WIRE_DECODE = 2, "sdk.wire.decode");
    crate::declare_scope!(pub const CANDID_ENCODE = 3, "sdk.candid.encode");
    crate::declare_scope!(pub const CANDID_DECODE = 4, "sdk.candid.decode");
    crate::declare_scope!(pub const STORE_READ = 5, "store.read");
    crate::declare_scope!(pub const STORE_WRITE = 6, "store.write");
    crate::declare_scope!(pub const RECEIVE = 7, "reactor.receive");
    crate::declare_scope!(pub const PROCESS = 8, "reactor.process");
    crate::declare_scope!(pub const FANOUT = 9, "reactor.fanout");
    crate::declare_scope!(pub const PREPARE = 10, "reactor.prepare");
    crate::declare_scope!(pub const FINISH = 11, "reactor.finish");
    crate::declare_scope!(pub const WORKFLOW_STEP = 12, "takt.step");
    crate::declare_scope!(pub const WORKFLOW_COMPLETION = 13, "takt.completion");
    crate::declare_scope!(pub const WORKFLOW_NATIVE_REPLY = 14, "takt.native_reply");
    crate::declare_scope!(pub const WORKFLOW_READINESS = 15, "takt.readiness");
    crate::declare_scope!(pub const ROUTER = 16, "reactor.router");
    crate::declare_scope!(pub const PREFIX_STORAGE = 17, "reactor.prefix_storage");
    crate::declare_scope!(pub const FRAME_READ = 18, "reactor.frame_read");
    crate::declare_scope!(pub const ACK_REMOVAL = 19, "reactor.ack_removal");
    crate::declare_scope!(pub const WORKFLOW_COMMAND = 20, "takt.command");
    crate::declare_scope!(pub const SCHEDULER_RECONCILE = 21, "reactor.reconcile");
    crate::declare_scope!(pub const CONTROLLER_TURN = 22, "reactor.turn");
    crate::declare_scope!(pub const PEER_ENCODE = 23, "reactor.peer_encode");
    crate::declare_scope!(pub const PEER_DECODE = 24, "reactor.peer_decode");
    crate::declare_scope!(pub const STORE_ALLOCATE = 25, "store.allocate");
    crate::declare_scope!(pub const STORE_RECLAIM = 26, "store.reclaim");
    crate::declare_scope!(pub const MODULE_PROJECTION = 27, "store.project");
    crate::declare_scope!(pub const HEAP_ALLOCATE = 28, "sdk.heap.allocate");
    crate::declare_scope!(pub const HEAP_RELEASE = 29, "sdk.heap.release");
    crate::declare_scope!(pub const STORE_OWNERSHIP = 30, "store.ownership");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchronous_scopes_preserve_nested_results_and_mutations() {
        let mut total = 1;
        let result = scope(labels::RECEIVE, || {
            total += 2;
            scope(labels::WIRE_DECODE, || Err::<(), _>("rejected"))
        });
        assert_eq!(result, Err("rejected"));
        assert_eq!(total, 3);
        assert_eq!(SCRATCH_LEN, 2_162_688);
        assert_eq!(SCRATCH_LEN % SCRATCH_ALIGN, 0);
    }

    #[test]
    #[should_panic(expected = "page-profile label must be 1..64")]
    fn unscoped_id_is_not_a_source_scope() {
        Label::new(0);
    }

    #[test]
    fn internal_blocks_preserve_outer_return_question_mark_and_break() {
        fn early_return() -> u32 {
            crate::scope_block!(labels::STORE_WRITE, return 17);
        }
        fn question_mark() -> core::result::Result<(), &'static str> {
            crate::scope_block!(labels::STORE_WRITE, {
                Err::<(), _>("rejected")?;
            });
            panic!("question mark must return from its enclosing function");
        }
        assert_eq!(early_return(), 17);
        assert_eq!(question_mark(), Err("rejected"));
        let result = loop {
            crate::scope_block!(labels::STORE_READ, break 23);
        };
        assert_eq!(result, 23);
    }

    #[cfg(not(feature = "markers"))]
    #[test]
    fn disabled_internal_block_does_not_expand_or_evaluate_its_label() {
        let result =
            crate::scope_block!(compile_error!("disabled labels are not expanded"), { 29 });
        assert_eq!(result, 29);
    }
}
