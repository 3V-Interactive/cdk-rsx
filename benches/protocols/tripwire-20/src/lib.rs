//! Matched twenty-endpoint protocol benchmark, never application state.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

#[cfg(any(
    all(feature = "wire", feature = "tripwire"),
    all(feature = "wire", feature = "candid"),
    all(feature = "tripwire", feature = "candid"),
))]
compile_error!("Select exactly one codec feature, or none for the empty control");

mod root;
pub mod model;
#[cfg(feature = "wire")]
pub mod wire;
#[cfg(feature = "candid")]
#[path = "candid.rs"]
pub mod candid_endpoints;
#[cfg(feature = "tripwire")]
pub mod tripwire;
#[cfg(feature = "tripwire")]
pub mod tripwire_types;
