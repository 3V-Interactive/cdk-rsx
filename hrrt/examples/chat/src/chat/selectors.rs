//! Read-only selectors bound once to the owning heap Chat reducer.
use super::{Chat, History, State};
use crate::api;
use cdk_rsx::{
    Principal,
    wire::{Int, Nat},
};
use hrrt_common::Result;
use std::rc::Rc;
pub struct Selectors {
    chat: Rc<Chat>,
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
impl Selectors {
    pub fn new(chat: Rc<Chat>) -> Rc<Self> {
        Rc::new(Self { chat })
    }
    pub fn owner(&self) -> Result<Principal> {
        Ok(self.chat.owner)
    }
    pub fn principal(&self, id: u128) -> Result<Option<Principal>> {
        Ok(self.chat.state.borrow().users.get(&id).map(|u| u.principal))
    }
    pub fn counts(&self) -> Result<Counts> {
        let c = self.chat.state.borrow().counts;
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
        let l = self.chat.state.borrow().latency;
        Ok(Latency {
            count: l.count.into(),
            sum_nanos: l.sum_nanos.into(),
            max_nanos: l.max_nanos.into(),
            buckets: l.buckets.into_iter().map(Nat::from).collect(),
        })
    }
    pub fn membership(&self, user: u128, channel: u128) -> Result<bool> {
        Ok(self
            .chat
            .state
            .borrow()
            .channels
            .get(&channel)
            .is_some_and(|c| c.members.contains_key(&user)))
    }
    pub fn readable(&self, caller: Principal, target: u128) -> Result<bool> {
        if caller == self.chat.owner {
            return Ok(true);
        }
        let s = self.chat.state.borrow();
        if let Some(channel) = s.channels.get(&target) {
            return Ok(channel.readers.contains(&caller));
        }
        Ok(s.users.get(&target).is_some_and(|u| u.principal == caller))
    }
    fn window(s: &State, target: u128) -> Option<&History> {
        if let Some(c) = s.channels.get(&target) {
            Some(&c.history)
        } else {
            s.users.get(&target).and_then(|u| u.history.as_ref())
        }
    }
    pub fn receipt(&self, target: u128, sender: u128, nonce: u128) -> Result<Option<u64>> {
        Ok(Self::window(&self.chat.state.borrow(), target)
            .and_then(|h| h.receipts.get(&(sender, nonce)).copied()))
    }
    pub fn history(&self, target: u128, since: u64, limit: usize) -> Result<Vec<api::Message>> {
        let s = self.chat.state.borrow();
        let Some(h) = Self::window(&s, target) else {
            return Ok(vec![]);
        };
        let offset = h.messages.front().map_or(0, |m| {
            since
                .checked_sub(m.sequence)
                .map_or(0, |n| n.saturating_add(1))
        });
        let offset = usize::try_from(offset).unwrap_or(usize::MAX);
        Ok(h.messages
            .iter()
            .skip(offset)
            .take(limit.min(100))
            .map(|m| api::Message {
                sequence: m.sequence.into(),
                sender: m.sender.into(),
                target: m.target.into(),
                nonce: m.nonce.into(),
                body: (*m.body).clone(),
                timestamp: Int::from(m.timestamp),
                committed_at: Int::from(m.committed_at),
            })
            .collect())
    }
    pub fn window_info(&self, target: u128) -> Result<api::WindowInfo> {
        let s = self.chat.state.borrow();
        let (next, retained) =
            Self::window(&s, target).map_or((1, 0), |h| (h.next, h.messages.len()));
        let members = s.channels.get(&target).map_or(0, |c| c.members.len());
        Ok(api::WindowInfo {
            next: next.into(),
            retained: retained.into(),
            members: members.into(),
        })
    }
}
