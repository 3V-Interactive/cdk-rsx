//! Complete test-observer memory. Fault controls are fixture-only.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, NyxusData, Vec};

#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(crate) peer: Principal,
    pub(crate) reject_receive: bool,
    pub(crate) reply_mode: u8,
    pub(crate) hold_native: bool,
    pub(crate) fault_exchange: bool,
    pub(crate) fault_native: bool,
    pub(crate) sentinel: u64,
    pub(crate) exchange_cleanups: u64,
    pub(crate) handler_cleanups: u64,
    pub(crate) rejected_exchanges: u64,
    pub(crate) reply_received: u64,
    pub(crate) definite_rejects: u64,
    pub(crate) unknown_or_abandoned: u64,
    pub(crate) not_dispatched: u64,
    pub(crate) decoded_acks: u64,
    pub(crate) prepared: u64,
    pub(crate) packet: Vec<u8>,
    pub(crate) deliveries: u64,
    pub(crate) delivered: Vec<u8>,
    pub(crate) native_calls: Map<u64, u64>,
}
#[cdk_rsx_store::memory(owner = crate, data = State)]
pub struct Memory;

impl State {
    pub(crate) fn new() -> Self {
        Self {
            peer: Principal::anonymous(),
            reject_receive: false,
            reply_mode: 0,
            hold_native: false,
            fault_exchange: false,
            fault_native: false,
            sentinel: 0,
            exchange_cleanups: 0,
            handler_cleanups: 0,
            rejected_exchanges: 0,
            reply_received: 0,
            definite_rejects: 0,
            unknown_or_abandoned: 0,
            not_dispatched: 0,
            decoded_acks: 0,
            prepared: 0,
            packet: Vec::new(),
            deliveries: 0,
            delivered: Vec::new(),
            native_calls: Map::new(),
        }
    }
}
