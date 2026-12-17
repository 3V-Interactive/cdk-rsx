//! Reducer validation reads only its own memory; commits require Rechain authority.
pub mod memory;
pub mod selectors;
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, SharedSlice};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_rechain::{Commit, CommitToken, Prepare};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use memory::current as Mem;
use serde::{Deserialize, Serialize};
pub struct Chat {
    memory: Binding<Mem::Memory>,
}
impl Chat {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Mem::bind(reference),
        }
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> ChatView<'a, A> {
        ChatView {
            memory: self.memory.view(access),
        }
    }
}
pub struct ChatView<'a, A: Access> {
    memory: MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> Copy for ChatView<'_, A> {}
impl<A: Access> Clone for ChatView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Command {
    pub sender: u128,
    pub target: u128,
    pub nonce: u128,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub body: Vec<u8>,
    pub timestamp: u64,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Operation {
    Users(Vec<(u128, Principal)>),
    Channels(Vec<u128>),
    Members(Vec<(u128, u128, Principal)>),
    Deliver(Command),
    CopyDirect(Command),
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Action {
    pub caller: Principal,
    pub now: u64,
    pub operation: Operation,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Rejection {
    Unauthorized,
    InvalidId,
    WrongOwner,
    MissingUser,
    MissingChannel,
    NotMember,
    InvalidBody,
    BatchTooLarge,
    NonceConflict,
    Duplicate(u64),
    #[cfg(feature = "expiry-pilot")]
    TransactionExpired,
    #[cfg(feature = "expiry-pilot")]
    ReceiptCapacity,
}

pub struct Plan {
    action: Action,
    target: Target,
}
enum Target {
    None,
    User(u128),
    Channel(u128),
}
pub fn identity(n: &cdk_rsx::wire::Nat) -> Option<u128> {
    n.try_to_u128()
}
fn decode(id: u128) -> Option<(Principal, u128)> {
    let (home, object) = cdk_rsx_dcid::decode_with_id(&cdk_rsx::wire::Nat::from(id)).ok()?;
    Some((home, identity(&object)?))
}
const DIRECT_LIMIT: u64 = 300;
const CHANNEL_LIMIT: u64 = 3000;

// Both shards derive the exclusive deadline from the saved Wire timestamp.
// A missing or wrapped deadline must never mean unlimited retries.
#[cfg(feature = "expiry-pilot")]
pub(crate) const LIFETIME_NS: u64 = 60_000_000_000;
#[cfg(feature = "expiry-pilot")]
pub(crate) fn expires_at(timestamp: u64) -> Option<u64> {
    timestamp.checked_add(LIFETIME_NS)
}

fn admission(
    history: &Mem::History,
    command: &Command,
    _now: u64,
    _limit: u64,
) -> Option<Rejection> {
    #[cfg(feature = "expiry-pilot")]
    if command.timestamp > _now || expires_at(command.timestamp).is_none_or(|end| _now >= end) {
        return Some(Rejection::TransactionExpired);
    }
    if let Some(result) = duplicate(history, command) {
        return Some(result);
    }
    // A user history holds both deliveries and sender copies. Protect the
    // exact slot append would remove, even for out-of-order transactions.
    #[cfg(feature = "expiry-pilot")]
    if history.next > _limit {
        let deadline = history
            .messages
            .get(&(history.next - _limit))
            .and_then(|old| expires_at(old.timestamp));
        if deadline.is_none_or(|end| _now < end) {
            return Some(Rejection::ReceiptCapacity);
        }
    }
    None
}

fn duplicate(history: &Mem::History, command: &Command) -> Option<Rejection> {
    let sequence = *history.receipts.get(&Mem::ReceiptKey {
        sender: command.sender,
        nonce: command.nonce,
    })?;
    let Some(previous) = history.messages.get(&sequence) else {
        return Some(Rejection::NonceConflict);
    };
    Some(
        if previous.target == command.target
            && previous.body.as_slice() == command.body
            && (!cfg!(feature = "expiry-pilot") || previous.timestamp == command.timestamp)
        {
            Rejection::Duplicate(sequence)
        } else {
            Rejection::NonceConflict
        },
    )
}
impl<A: Access> Prepare<Action, CommitToken> for ChatView<'_, A> {
    type Error = Rejection;
    type Plan = Plan;
    fn prepare(&self, action: &Action) -> Result<core::result::Result<Plan, Rejection>> {
        use Rejection::*;
        let state = self.memory.read()?;
        let mut target = Target::None;
        let owned = |id: u128, odd: u128| {
            decode(id).is_some_and(|(home, object)| home == state.canister && object % 2 == odd)
        };
        let rejection = match &action.operation {
            Operation::Users(users) => {
                if action.caller != state.owner {
                    Some(Unauthorized)
                } else if users.len() > 2000 {
                    Some(BatchTooLarge)
                } else if users.iter().any(|(id, _)| !owned(*id, 0)) {
                    Some(InvalidId)
                } else {
                    None
                }
            }
            Operation::Channels(channels) => {
                if action.caller != state.owner {
                    Some(Unauthorized)
                } else if channels.len() > 2000 {
                    Some(BatchTooLarge)
                } else if channels.iter().any(|id| !owned(*id, 1)) {
                    Some(InvalidId)
                } else {
                    None
                }
            }
            Operation::Members(members) => {
                if action.caller != state.owner {
                    Some(Unauthorized)
                } else if members.len() > 5000 {
                    Some(BatchTooLarge)
                } else {
                    let mut problem = None;
                    for (user, channel, _) in members {
                        if !decode(*user).is_some_and(|(_, object)| object % 2 == 0) {
                            problem = Some(InvalidId);
                            break;
                        }
                        if !state.channels.contains_key(channel) {
                            problem = Some(MissingChannel);
                            break;
                        }
                    }
                    problem
                }
            }
            Operation::CopyDirect(command) => {
                let Some(user) = state.users.get(&command.sender) else {
                    return Ok(Err(MissingUser));
                };
                if user.principal != action.caller {
                    Some(Unauthorized)
                } else if command.body.is_empty() || command.body.len() > 4096 {
                    Some(InvalidBody)
                } else {
                    target = Target::User(command.sender);
                    admission(&user.history, command, action.now, DIRECT_LIMIT)
                }
            }
            Operation::Deliver(command) => {
                if !decode(command.sender).is_some_and(|(_, object)| object % 2 == 0) {
                    Some(InvalidId)
                } else if command.body.is_empty() || command.body.len() > 4096 {
                    Some(InvalidBody)
                } else {
                    let Some((home, object)) = decode(command.target) else {
                        return Ok(Err(InvalidId));
                    };
                    if home != state.canister {
                        Some(WrongOwner)
                    } else if object % 2 == 1 {
                        let Some(channel) = state.channels.get(&command.target) else {
                            return Ok(Err(MissingChannel));
                        };
                        if channel.members.get(&command.sender).copied() != Some(action.caller) {
                            Some(NotMember)
                        } else {
                            target = Target::Channel(command.target);
                            admission(&channel.history, command, action.now, CHANNEL_LIMIT)
                        }
                    } else {
                        let Some(user) = state.users.get(&command.target) else {
                            return Ok(Err(MissingUser));
                        };
                        target = Target::User(command.target);
                        admission(&user.history, command, action.now, DIRECT_LIMIT)
                    }
                }
            }
        };
        Ok(match rejection {
            Some(error) => Err(error),
            None => Ok(Plan {
                action: action.clone(),
                target,
            }),
        })
    }
}
fn append(
    history: &mut Mem::History,
    command: &Command,
    now: u64,
    limit: u64,
    counts: &mut Mem::Counts,
) -> Result<()> {
    let sequence = history.next;
    history.next = sequence.checked_add(1).ok_or(Error::Overflow)?;
    history.messages.insert(
        sequence,
        Mem::Message {
            sequence,
            sender: command.sender,
            target: command.target,
            nonce: command.nonce,
            body: SharedSlice::copy_from_slice(&command.body),
            timestamp: command.timestamp,
            committed_at: now,
        },
    );
    history.receipts.insert(
        Mem::ReceiptKey {
            sender: command.sender,
            nonce: command.nonce,
        },
        sequence,
    );
    if sequence > limit {
        if let Some(old) = history.messages.remove(&(sequence - limit)) {
            history.receipts.remove(&Mem::ReceiptKey {
                sender: old.sender,
                nonce: old.nonce,
            });
            counts.evicted += 1
        }
    } else {
        counts.retained_messages += 1
    }
    Ok(())
}
fn latency(l: &mut Mem::Latency, timestamp: u64, now: u64) {
    let elapsed = now.saturating_sub(timestamp);
    l.count += 1;
    l.sum_nanos += u128::from(elapsed);
    l.max_nanos = l.max_nanos.max(elapsed);
    let bounds = [
        0,
        600_000_000,
        1_200_000_000,
        2_400_000_000,
        4_800_000_000,
        9_600_000_000,
        19_200_000_000,
        38_400_000_000,
        76_800_000_000,
    ];
    let index = bounds
        .iter()
        .position(|bound| elapsed <= *bound)
        .unwrap_or(bounds.len());
    l.buckets[index] += 1
}
impl Commit<Action, CommitToken> for ChatView<'_, Scope<'_>> {
    fn commit(&self, Plan { action, target }: Plan, _: &CommitToken) -> Result<()> {
        let mut state = self.memory.write()?;
        match action.operation {
            Operation::Users(users) => {
                let mut added = 0;
                for (id, principal) in users {
                    if !state.users.contains_key(&id) {
                        state.users.insert(
                            id,
                            Mem::User {
                                principal,
                                history: Mem::History::new(),
                            },
                        );
                        added += 1
                    }
                }
                state.counts.users += added
            }
            Operation::Channels(channels) => {
                let mut added = 0;
                for id in channels {
                    if !state.channels.contains_key(&id) {
                        state.channels.insert(
                            id,
                            Mem::Channel {
                                members: Map::new(),
                                readers: Map::new(),
                                history: Mem::History::new(),
                            },
                        );
                        added += 1
                    }
                }
                state.counts.channels += added
            }
            Operation::Members(members) => {
                let mut added = 0;
                for (user, id, principal) in members {
                    let channel = state
                        .channels
                        .get_mut(&id)
                        .ok_or(Error::Corrupt("prepared channel"))?;
                    if !channel.members.contains_key(&user) {
                        added += 1
                    }
                    channel.members.insert(user, principal);
                    channel.readers.insert(principal, true);
                }
                state.counts.memberships += added
            }
            Operation::CopyDirect(command) => {
                let Target::User(id) = target else {
                    return Err(Error::Corrupt("prepared copy target"));
                };
                let mut counts = state.counts;
                let user = state
                    .users
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("prepared user"))?;
                append(
                    &mut user.history,
                    &command,
                    action.now,
                    DIRECT_LIMIT,
                    &mut counts,
                )?;
                counts.direct_copies += 1;
                state.counts = counts
            }
            Operation::Deliver(command) => {
                let mut counts = state.counts;
                match target {
                    Target::Channel(id) => {
                        let channel = state
                            .channels
                            .get_mut(&id)
                            .ok_or(Error::Corrupt("prepared channel"))?;
                        append(
                            &mut channel.history,
                            &command,
                            action.now,
                            CHANNEL_LIMIT,
                            &mut counts,
                        )?;
                        counts.channel_messages += 1
                    }
                    Target::User(id) => {
                        let user = state
                            .users
                            .get_mut(&id)
                            .ok_or(Error::Corrupt("prepared user"))?;
                        append(
                            &mut user.history,
                            &command,
                            action.now,
                            DIRECT_LIMIT,
                            &mut counts,
                        )?;
                        counts.direct_messages += 1
                    }
                    Target::None => return Err(Error::Corrupt("prepared delivery target")),
                }
                state.counts = counts;
                latency(&mut state.latency, command.timestamp, action.now)
            }
        }
        Ok(())
    }
}
