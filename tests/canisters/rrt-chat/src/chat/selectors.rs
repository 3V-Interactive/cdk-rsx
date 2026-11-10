//! Selectors expose values and DTOs; they never expose reducer memory.
use super::Mem;
use crate::api;
use cdk_rsx::{
    Principal,
    wire::{Int, Nat},
};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{
    Access, ModuleRef,
    binding::{Memory as Binding, MemoryView},
};
use std::ops::Bound;
pub struct Selectors {
    memory: Binding<Mem::Memory>,
}
impl Selectors {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Mem::bind(reference),
        }
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> SelectorsView<'a, A> {
        SelectorsView {
            memory: self.memory.view(access),
        }
    }
}
pub struct SelectorsView<'a, A: Access> {
    memory: MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> Copy for SelectorsView<'_, A> {}
impl<A: Access> Clone for SelectorsView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Counts {
    pub users: Nat,
    pub channels: Nat,
    pub memberships: Nat,
    #[serde(rename = "channelMessages")]
    pub channel_messages: Nat,
    #[serde(rename = "directMessages")]
    pub direct_messages: Nat,
    #[serde(rename = "directCopies")]
    pub direct_copies: Nat,
    #[serde(rename = "retainedMessages")]
    pub retained_messages: Nat,
    pub evicted: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Latency {
    pub count: Nat,
    #[serde(rename = "sumNanos")]
    pub sum_nanos: Nat,
    #[serde(rename = "maxNanos")]
    pub max_nanos: Nat,
    pub buckets: Vec<Nat>,
}

fn window(state: &Mem::State, target: u128) -> Option<&Mem::History> {
    state
        .channels
        .get(&target)
        .map(|c| &c.history)
        .or_else(|| state.users.get(&target).map(|u| &u.history))
}
impl<A: Access> SelectorsView<'_, A> {
    pub fn owner(&self) -> Result<Principal> {
        Ok(self.memory.read()?.owner)
    }
    pub fn principal(&self, id: u128) -> Result<Option<Principal>> {
        Ok(self.memory.read()?.users.get(&id).map(|u| u.principal))
    }
    pub fn counts(&self) -> Result<Counts> {
        let c = self.memory.read()?.counts;
        Ok(Counts {
            users: c.users.into(),
            channels: c.channels.into(),
            memberships: c.memberships.into(),
            channel_messages: c.channel_messages.into(),
            direct_messages: c.direct_messages.into(),
            direct_copies: c.direct_copies.into(),
            retained_messages: c.retained_messages.into(),
            evicted: c.evicted.into(),
        })
    }
    pub fn latency(&self) -> Result<Latency> {
        let l = self.memory.read()?.latency;
        Ok(Latency {
            count: l.count.into(),
            sum_nanos: l.sum_nanos.into(),
            max_nanos: l.max_nanos.into(),
            buckets: l.buckets.into_iter().map(Nat::from).collect(),
        })
    }
    pub fn membership(&self, user: u128, channel: u128) -> Result<bool> {
        Ok(self
            .memory
            .read()?
            .channels
            .get(&channel)
            .is_some_and(|c| c.members.contains_key(&user)))
    }
    pub fn readable(&self, caller: Principal, target: u128) -> Result<bool> {
        let state = self.memory.read()?;
        if caller == state.owner {
            return Ok(true);
        }
        if let Some(channel) = state.channels.get(&target) {
            return Ok(channel.readers.get(&caller) == Some(&true));
        }
        Ok(state
            .users
            .get(&target)
            .is_some_and(|u| u.principal == caller))
    }
    pub fn receipt(&self, target: u128, sender: u128, nonce: u128) -> Result<Option<u64>> {
        let state = self.memory.read()?;
        Ok(window(&state, target)
            .and_then(|h| h.receipts.get(&Mem::ReceiptKey { sender, nonce }).copied()))
    }
    pub fn history(&self, target: u128, since: u64, limit: usize) -> Result<Vec<api::Message>> {
        let state = self.memory.read()?;
        let Some(h) = window(&state, target) else {
            return Ok(vec![]);
        };
        Ok(h.messages
            .range((Bound::Excluded(since), Bound::Unbounded))
            .take(limit.min(100))
            .map(|(_, m)| api::Message {
                sequence: m.sequence.into(),
                sender: m.sender.into(),
                target: m.target.into(),
                nonce: m.nonce.into(),
                body: m.body.to_vec(),
                timestamp: Int::from(m.timestamp),
                committed_at: Int::from(m.committed_at),
            })
            .collect())
    }
    pub fn window_info(&self, target: u128) -> Result<api::WindowInfo> {
        let state = self.memory.read()?;
        let (next, retained) = window(&state, target)
            .map(|h| (h.next, h.messages.len()))
            .unwrap_or((1, 0));
        let members = state.channels.get(&target).map_or(0, |c| c.members.len());
        Ok(api::WindowInfo {
            next: next.into(),
            retained: retained.into(),
            members: members.into(),
        })
    }
}
