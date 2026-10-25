//! Complete reducer-owned first representation, with no external owning handles.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, NyxusData, SharedSlice};
use cdk_rsx_store::{Detached, ModuleRef, Scope};
#[repr(C)]
#[derive(NyxusData)]
pub struct History {
    pub(in crate::chat) next: u64,
    pub(in crate::chat) messages: Map<u64, Message>,
    pub(in crate::chat) receipts: Map<ReceiptKey, u64>,
}
impl History {
    pub(in crate::chat) fn new() -> Self {
        Self {
            next: 1,
            messages: Map::new(),
            receipts: Map::new(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub struct ReceiptKey {
    pub(in crate::chat) sender: u128,
    pub(in crate::chat) nonce: u128,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct User {
    pub(in crate::chat) principal: Principal,
    pub(in crate::chat) history: History,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Channel {
    pub(in crate::chat) members: Map<u128, Principal>,
    pub(in crate::chat) readers: Map<Principal, bool>,
    pub(in crate::chat) history: History,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Message {
    pub(in crate::chat) sequence: u64,
    pub(in crate::chat) sender: u128,
    pub(in crate::chat) target: u128,
    pub(in crate::chat) nonce: u128,
    pub(in crate::chat) body: SharedSlice<u8>,
    pub(in crate::chat) timestamp: u64,
    pub(in crate::chat) committed_at: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Default, NyxusData)]
pub struct Counts {
    pub(in crate::chat) users: u64,
    pub(in crate::chat) channels: u64,
    pub(in crate::chat) memberships: u64,
    pub(in crate::chat) channel_messages: u64,
    pub(in crate::chat) direct_messages: u64,
    pub(in crate::chat) direct_copies: u64,
    pub(in crate::chat) retained_messages: u64,
    pub(in crate::chat) evicted: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Default, NyxusData)]
pub struct Latency {
    pub(in crate::chat) count: u64,
    pub(in crate::chat) sum_nanos: u128,
    pub(in crate::chat) max_nanos: u64,
    pub(in crate::chat) buckets: [u64; 10],
}
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::chat) owner: Principal,
    pub(in crate::chat) canister: Principal,
    pub(in crate::chat) users: Map<u128, User>,
    pub(in crate::chat) channels: Map<u128, Channel>,
    pub(in crate::chat) counts: Counts,
    pub(in crate::chat) latency: Latency,
}
#[cdk_rsx_store::memory(owner = crate::chat, data = State)]
pub struct Memory;
pub fn new<'s>(
    scope: &Scope<'s>,
    owner: Principal,
    canister: Principal,
) -> cdk_rsx_store::Result<Detached<'s, Memory>> {
    scope.create(
        &KEY,
        State {
            owner,
            canister,
            users: Map::new(),
            channels: Map::new(),
            counts: Counts::default(),
            latency: Latency::default(),
        },
    )
}
pub fn bind(reference: ModuleRef<Memory>) -> cdk_rsx_store::binding::Memory<Memory> {
    cdk_rsx_store::binding::Memory::bind(reference, &KEY)
}
