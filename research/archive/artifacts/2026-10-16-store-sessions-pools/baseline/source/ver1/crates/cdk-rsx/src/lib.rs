#![doc = include_str!("../README.md")]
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
pub mod futures;
pub mod guards;
#[cfg(not(target_arch = "wasm64"))]
pub mod interface;

#[cfg(any(target_arch = "wasm64", test))]
mod lease;
mod memory;
#[cfg(target_arch = "wasm64")]
mod wasm;
pub use candid;
pub use cdk_rsx_store::{self as store, Store};
pub use memory::*;

#[doc(inline)]
pub use api::trap;

#[doc(inline)]
pub use cdk_rsx_macros::{heartbeat, inspect_message, on_low_wasm_memory, query, root, update};

/// Format and then print the formatted message
#[cfg(target_arch = "wasm64")]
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
#[cfg(target_arch = "wasm64")]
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

#[cfg(all(target_family = "wasm", not(target_arch = "wasm64")))]
compile_error!("cdk-rsx supports only wasm64-unknown-unknown canisters");
