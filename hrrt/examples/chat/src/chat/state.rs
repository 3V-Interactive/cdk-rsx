//! Private ordinary heap representation owned by the Chat reducer.
use cdk_rsx::Principal;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
};
#[derive(Default)]
pub(super) struct History {
    pub next: u64,
    pub messages: VecDeque<Message>,
    pub receipts: HashMap<(u128, u128), u64>,
}
impl History {
    pub fn new() -> Self {
        Self {
            next: 1,
            ..Self::default()
        }
    }
}
pub(super) struct User {
    pub principal: Principal,
    pub history: Option<History>,
}
pub(super) struct Channel {
    pub members: HashMap<u128, Principal>,
    pub readers: HashSet<Principal>,
    pub history: History,
}
pub(super) struct Message {
    pub sequence: u64,
    pub sender: u128,
    pub target: u128,
    pub nonce: u128,
    pub body: Rc<Vec<u8>>,
    pub timestamp: u64,
    pub committed_at: u64,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Counts {
    pub users: u64,
    pub channels: u64,
    pub memberships: u64,
    pub channel_messages: u64,
    pub direct_messages: u64,
    pub direct_copies: u64,
    pub retained_messages: u64,
    pub evicted: u64,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Latency {
    pub count: u64,
    pub sum_nanos: u128,
    pub max_nanos: u64,
    pub buckets: [u64; 10],
}
pub(super) struct State {
    pub users: HashMap<u128, User>,
    pub channels: HashMap<u128, Channel>,
    pub counts: Counts,
    pub latency: Latency,
}
impl Default for State {
    fn default() -> Self {
        Self {
            users: HashMap::new(),
            channels: HashMap::new(),
            counts: Counts::default(),
            latency: Latency::default(),
        }
    }
}
