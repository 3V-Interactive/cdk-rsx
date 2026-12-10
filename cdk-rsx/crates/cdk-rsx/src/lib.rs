//! IC memory32/memory64 transport with scoped typed persistent module roots.
#![warn(
    elided_lifetimes_in_paths,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks,
    clippy::missing_safety_doc
)]

#[cfg(target_feature = "atomics")]
compile_error!("This version of the CDK does not support multithreading.");

pub mod api;
pub mod call;
pub mod dispatch;
pub mod futures;
pub mod guards;
#[cfg(not(target_family = "wasm"))]
pub mod interface;
pub mod transient;
pub mod wire;

/// Compact fixed-area messages with scoped request handles and explicit field reads.
pub mod tripwire {
    pub use cdk_rsx_tripwire::message_sdk as message;
    pub use cdk_rsx_tripwire::*;

    /// Generated endpoint rejection path, shared across Tripwire methods.
    #[doc(hidden)]
    #[cold]
    #[inline(never)]
    pub fn __reject_request(error: Error) -> ! {
        crate::api::trap(format!("Tripwire request rejected: {error:?}"))
    }
}

mod memory;
#[cfg(target_family = "wasm")]
mod wasm;
pub use cdk_rsx_macros::WireType;
pub use cdk_rsx_page_profile as page_profile;
pub use cdk_rsx_platform::{WritePriority, with_allocation_priority};
pub use ic_principal::Principal;
pub use memory::*;
pub use serde;

#[doc(inline)]
pub use api::trap;

#[doc(inline)]
pub use cdk_rsx_macros::{
    dto, heartbeat, inspect_message, on_low_wasm_memory, query, root, service, service_view, update,
};

/// Format and then print the formatted message
#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! println {
    ($fmt:expr) => ($crate::api::debug_print(format!($fmt)));
    ($fmt:expr, $($arg:tt)*) => ($crate::api::debug_print(format!($fmt, $($arg)*)));
}

/// Format and then print the formatted message
#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! println {
    ($fmt:expr) => (std::println!($fmt));
    ($fmt:expr, $($arg:tt)*) => (std::println!($fmt, $($arg)*));
}

/// Format and then print the formatted message
#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! eprintln {
    ($fmt:expr) => ($crate::api::debug_print(format!($fmt)));
    ($fmt:expr, $($arg:tt)*) => ($crate::api::debug_print(format!($fmt, $($arg)*)));
}

/// Format and then print the formatted message
#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! eprintln {
    ($fmt:expr) => (std::eprintln!($fmt));
    ($fmt:expr, $($arg:tt)*) => (std::eprintln!($fmt, $($arg)*));
}

/// Generated lifecycle for a typed persistent root. Ordinary applications use
/// `#[cdk_rsx::root(...)]` on their root memory module.
/// Constructor limits are checked while compiling both native and Wasm builds.
///
/// ```compile_fail
/// # fn install(_: ()) -> Result<(), ()> { Ok(()) }
/// # fn ready() -> Result<(), ()> { Ok(()) }
/// #[cdk_rsx::root(
///     init = install, restore = ready, check = ready, shutdown = ready,
///     arguments = (),
///     request_limits = cdk_rsx::wire::Limits {
///         bytes: 0, ..cdk_rsx::wire::DEFAULT_LIMITS
///     }
/// )]
/// pub mod memory {}
/// ```
#[doc(hidden)]
#[macro_export]
#[rustfmt::skip]
macro_rules! static_canister {
    (init = $init:path, restore = $restore:path, check = $check:path, shutdown = $shutdown:path, arguments = $args:ty, request_limits = $request_limits:expr) => {
        const __CDK_RSX_INIT_LIMITS: $crate::wire::Limits =
            $crate::wire::assert_limits($request_limits);

        const _: () = {
            #[::cdk_rsx::update(
                name = "set_dispatch_paused",
                guard = ::cdk_rsx::guards::controller,
                request_limits = ::cdk_rsx::dispatch::__LIMITS,
                response_limits = ::cdk_rsx::dispatch::__LIMITS
            )]
            #[allow(dead_code)]
            fn dispatch_control(paused: bool) -> $crate::dispatch::DispatchStatus {
                $crate::dispatch::__set_paused(paused)
            }
        };

        #[doc(hidden)]
        #[cfg(target_family = "wasm")]
        #[unsafe(export_name = "canister_init")]
        pub extern "C" fn __cdk_rsx_init() {
            $crate::transient::mark_running();
            $crate::dispatch::__start();
            $crate::futures::internals::in_executor_context(|| {
                let args: $args = $crate::argument_with_limits(__CDK_RSX_INIT_LIMITS);
                $init(args).unwrap_or_else(|error| {
                    $crate::trap(format!("root initialization: {error:?}"))
                });
            });
        }
        #[doc(hidden)]
        #[cfg(target_family = "wasm")]
        #[unsafe(export_name = "canister_pre_upgrade")]
        pub extern "C" fn __cdk_rsx_pre_upgrade() {
            $crate::assert_upgrade_ready();
            $check().unwrap_or_else(|error| $crate::trap(format!("root drain gate: {error:?}")));
            $shutdown().unwrap_or_else(|error| $crate::trap(format!("root shutdown: {error:?}")));
            $crate::transient::shutdown_sdk();
            $crate::transient::finish_shutdown();
        }
        #[doc(hidden)]
        #[cfg(target_family = "wasm")]
        #[unsafe(export_name = "canister_post_upgrade")]
        pub extern "C" fn __cdk_rsx_post_upgrade() {
            $crate::transient::mark_running();
            $crate::dispatch::__start();
            $crate::futures::internals::in_executor_context(|| {
                $restore().unwrap_or_else(|error| $crate::trap(format!("root rebind: {error:?}")));
            });
        }
        #[cfg(not(target_family = "wasm"))]
        #[unsafe(export_name = "__cdk_rsx_wire_interface")]
        pub fn wire_interface()
        -> ::std::result::Result<::std::string::String, ::std::string::String> {
            $crate::interface::export::<$args>(
                concat!(
                    env!("CARGO_PKG_NAME"),
                    "@",
                    env!("CARGO_PKG_VERSION"),
                    ":",
                    env!("CARGO_MANIFEST_DIR")
                ),
                __CDK_RSX_INIT_LIMITS,
            )
        }
    };
}

/// Invoked outside executor context by the generated pre-upgrade hook.
#[doc(hidden)]
#[cfg(target_family = "wasm")]
pub fn assert_upgrade_ready() {
    if call::pending_callbacks() != 0
        || cdk_rsx_timers::pending_callbacks() != 0
        || !cdk_rsx_executor::is_idle()
    {
        trap("typed-root KEEP requires drained callbacks and executor tasks");
    }
}
