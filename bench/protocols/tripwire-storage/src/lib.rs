//! Bounded request ingestion into private Nyxus and Hylix owners.
#![feature(allocator_ext)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

#[cfg(all(feature = "wire", feature = "tripwire"))]
compile_error!("Select one upload codec per image");

mod api;
mod heap;
mod root;
mod stable;
#[cfg(feature = "tripwire")]
pub mod tripwire;
#[cfg(feature = "wire")]
mod wire;

use api::{ReadOut, ReadReq};

#[cdk_rsx::query]
fn read_nyxus(request: ReadReq) -> ReadOut {
    root::read(|app| app.heap().read(request))
}

#[cdk_rsx::query]
fn read_hylix(request: ReadReq) -> ReadOut {
    root::read(|app| app.stable().read(request))
}

#[cdk_rsx::update]
fn delete_nyxus(id: u64) -> bool {
    root::with(|app| app.heap().delete(id))
}

#[cdk_rsx::update]
fn delete_hylix(id: u64) -> bool {
    root::with(|app| app.stable().delete(id))
}
