//! Heap-only SDK transport for the HRRT experiment. No persistence or Store.
#![warn(
    elided_lifetimes_in_paths,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks,
    clippy::missing_safety_doc
)]

#[cfg(target_feature = "atomics")]
compile_error!("This version of the CDK does not support multithreading.");

#[cfg(all(
    feature = "codec-locality",
    any(target_family = "wasm", test, feature = "codec-diagnostics")
))]
mod codec_heap;
#[cfg(feature = "codec-diagnostics")]
pub use codec_heap::{Profile as CodecHeapProfile, profile as codec_heap_profile};

pub mod api;
pub mod call;
pub mod futures;
pub mod guards;
#[cfg(not(target_family = "wasm"))]
pub mod interface;
pub mod wire;

mod memory;
#[cfg(target_family = "wasm")]
mod wasm;
pub use cdk_rsx_macros::WireType;
pub use cdk_rsx_page_profile as page_profile;
pub use ic_principal::Principal;
#[cfg(all(feature = "page-profile", target_family = "wasm"))]
mod page_reservation;
pub use memory::*;

#[doc(inline)]
pub use api::trap;

#[doc(inline)]
pub use cdk_rsx_macros::{heartbeat, inspect_message, on_low_wasm_memory, query, update};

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

/// Ordinary installation for a heap-only canister. State is rebuilt on install;
/// there are deliberately no persistence or upgrade hooks.
#[macro_export]
macro_rules! heap_canister {
    (init = $init:path, arguments = $args:ty) => {
        #[cfg(target_family = "wasm")]
        #[unsafe(export_name = "canister_init")]
        pub extern "C" fn __hrrt_init() {
            $crate::futures::internals::in_executor_context(|| {
                let args: $args = $crate::argument();
                $init(args).unwrap_or_else(|error| {
                    $crate::trap(format!("HRRT initialization: {error:?}"))
                });
            });
        }
        #[cfg(not(target_family = "wasm"))]
        pub fn wire_interface() -> ::std::result::Result<String, String> {
            $crate::interface::export::<$args>(concat!(
                env!("CARGO_PKG_NAME"),
                "@",
                env!("CARGO_PKG_VERSION"),
                ":",
                env!("CARGO_MANIFEST_DIR")
            ))
        }
    };
}
