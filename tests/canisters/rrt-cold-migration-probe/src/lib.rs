//! Qualification fixture for cold conversion and side-by-side workflow definitions.
#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]
mod configuration;
#[cfg(all(feature = "revision2", not(feature = "side-by-side")))]
mod evolution;
mod flows;
pub mod root;
use cdk_rsx::{Principal, query, update};
use serde::{Deserialize, Serialize};
pub(crate) fn self_id() -> Principal {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::canister_self()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Principal::from_slice(&[1])
    }
}
#[derive(Debug, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Contracts {
    pub root: Vec<u8>,
    pub previous_root: Vec<u8>,
    pub definition: Vec<u8>,
    pub previous_definition: Vec<u8>,
    pub catalog: Vec<u8>,
    pub previous_catalog: Vec<u8>,
}
#[query]
fn contracts() -> Contracts {
    root::read(|view| Ok(view.contracts()))
}
#[derive(Debug, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct State {
    pub revision: u32,
    pub carrier_bits: u32,
    pub pending: u32,
    pub logical: u32,
    pub physical: u32,
    pub callback_units: u32,
    pub permits: u32,
}
#[derive(Debug, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct WorkflowState {
    pub id: u64,
    pub version: u32,
    pub signature: Vec<u8>,
    pub input: String,
    pub result: Option<String>,
    pub status: String,
    pub created: u64,
    pub finished: Option<u64>,
    pub expires: Option<u64>,
    pub phase: String,
    pub step: Option<u32>,
    pub wake: Option<u64>,
    pub key: Vec<u64>,
    pub attempt: u32,
    pub uncertain: bool,
    pub retained_events: u64,
}
#[query]
fn now() -> u64 {
    cdk_rsx::api::time()
}
#[query]
fn state() -> State {
    root::read(|view| view.state())
}
#[query]
fn workflow(id: u64) -> Option<WorkflowState> {
    root::read(|view| view.workflow(id))
}
#[update]
fn launch(absolute_deadline: u64) -> u64 {
    root::with(|view| view.launch(absolute_deadline))
}
#[cfg(feature = "side-by-side")]
#[query]
fn workflow_v2(id: u64) -> Option<WorkflowState> {
    root::read(|view| view.workflow_v2(id))
}
#[cfg(feature = "side-by-side")]
#[update]
fn launch_v2(absolute_deadline: u64) -> u64 {
    root::with(|view| view.launch_v2(absolute_deadline))
}
#[update(raw, max_arg_bytes = 2_000_000)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[update(raw, max_arg_bytes = 64, guard = self_only)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::turn_wire(&bytes)
}
fn self_only() -> Result<(), String> {
    if cdk_rsx::api::msg_caller() == self_id() {
        Ok(())
    } else {
        Err("private continuation".into())
    }
}
