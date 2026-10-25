//! Business state changes only through Rechain commit authority. Selectors bind
//! once to this reducer and expose read-only values rather than mutable records.
pub mod selectors;
mod state;
use cdk_rsx::Principal;
use hrrt_common::{Error, Result};
use hrrt_rechain::{Commit, CommitToken, Prepare};
use serde::Serialize;
use state::{Channel, Counts, History, Latency, Message, State, User};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};
fn serialize_body<S: serde::Serializer>(
    body: &Rc<Vec<u8>>,
    serializer: S,
) -> core::result::Result<S::Ok, S::Error> {
    serializer.serialize_bytes(body.as_slice())
}
pub struct Chat {
    owner: Principal,
    canister: Principal,
    state: RefCell<State>,
}
impl Chat {
    pub fn new(owner: Principal, canister: Principal) -> Rc<Self> {
        Rc::new(Self {
            owner,
            canister,
            state: RefCell::new(State::default()),
        })
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Command {
    pub sender: u128,
    pub target: u128,
    pub nonce: u128,
    #[serde(serialize_with = "serialize_body")]
    pub body: Rc<Vec<u8>>,
    pub timestamp: u64,
}
#[derive(Clone, Debug, Serialize)]
pub enum Operation {
    Users(Vec<(u128, Principal)>),
    Channels(Vec<u128>),
    Members(Vec<(u128, u128, Principal)>),
    Deliver(Command),
    CopyDirect(Command),
}
#[derive(Clone, Debug, Serialize)]
pub struct Action {
    pub caller: Principal,
    pub now: u64,
    pub operation: Operation,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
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
    let (home, object) = cdk_rsx_dcid::decode_with_id(&id.into()).ok()?;
    Some((home, identity(&object)?))
}
impl Chat {
    fn owned(&self, id: u128, odd: u128) -> bool {
        decode(id).is_some_and(|(home, object)| home == self.canister && object % 2 == odd)
    }
    fn duplicate(history: &History, command: &Command) -> Option<Rejection> {
        let sequence = *history.receipts.get(&(command.sender, command.nonce))?;
        let previous = history
            .messages
            .front()
            .and_then(|front| sequence.checked_sub(front.sequence))
            .and_then(|offset| usize::try_from(offset).ok())
            .and_then(|offset| history.messages.get(offset));
        let Some(previous) = previous else {
            return Some(Rejection::NonceConflict);
        };
        Some(
            if previous.target == command.target
                && previous.body.as_slice() == command.body.as_slice()
            {
                Rejection::Duplicate(sequence)
            } else {
                Rejection::NonceConflict
            },
        )
    }
}
impl Prepare<Action> for Chat {
    type Error = Rejection;
    type Plan = Plan;
    fn prepare(&self, action: &Action) -> Result<core::result::Result<Plan, Rejection>> {
        use Rejection::*;
        let state = self.state.borrow();
        let mut target = Target::None;
        let rejection = match &action.operation {
            Operation::Users(users) => {
                if action.caller != self.owner {
                    Some(Unauthorized)
                } else if users.len() > 2000 {
                    Some(BatchTooLarge)
                } else if users.iter().any(|(id, _)| !self.owned(*id, 0)) {
                    Some(InvalidId)
                } else {
                    None
                }
            }
            Operation::Channels(channels) => {
                if action.caller != self.owner {
                    Some(Unauthorized)
                } else if channels.len() > 2000 {
                    Some(BatchTooLarge)
                } else if channels.iter().any(|id| !self.owned(*id, 1)) {
                    Some(InvalidId)
                } else {
                    None
                }
            }
            Operation::Members(members) => {
                if action.caller != self.owner {
                    Some(Unauthorized)
                } else if members.len() > 5000 {
                    Some(BatchTooLarge)
                } else {
                    members.iter().find_map(|(user, channel, _)| {
                        if !decode(*user).is_some_and(|(_, object)| object % 2 == 0) {
                            Some(InvalidId)
                        } else if !state.channels.contains_key(channel) {
                            Some(MissingChannel)
                        } else {
                            None
                        }
                    })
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
                    user.history
                        .as_ref()
                        .and_then(|h| Self::duplicate(h, command))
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
                    if home != self.canister {
                        Some(WrongOwner)
                    } else if object % 2 == 1 {
                        let Some(channel) = state.channels.get(&command.target) else {
                            return Ok(Err(MissingChannel));
                        };
                        if channel.members.get(&command.sender) != Some(&action.caller) {
                            Some(NotMember)
                        } else {
                            target = Target::Channel(command.target);
                            Self::duplicate(&channel.history, command)
                        }
                    } else {
                        let Some(user) = state.users.get(&command.target) else {
                            return Ok(Err(MissingUser));
                        };
                        target = Target::User(command.target);
                        user.history
                            .as_ref()
                            .and_then(|h| Self::duplicate(h, command))
                    }
                }
            }
        };
        Ok(match rejection {
            Some(e) => Err(e),
            None => Ok(Plan {
                action: action.clone(),
                target,
            }),
        })
    }
}
fn append(
    history: &mut History,
    command: &Command,
    now: u64,
    limit: u64,
    counts: &mut Counts,
) -> Result<()> {
    let sequence = history.next;
    history.next = sequence.checked_add(1).ok_or(Error::Overflow)?;
    history.messages.push_back(Message {
        sequence,
        sender: command.sender,
        target: command.target,
        nonce: command.nonce,
        body: command.body.clone(),
        timestamp: command.timestamp,
        committed_at: now,
    });
    history
        .receipts
        .insert((command.sender, command.nonce), sequence);
    if sequence > limit {
        if let Some(old) = history.messages.pop_front() {
            assert_eq!(
                old.sequence,
                sequence - limit,
                "contiguous bounded chat history"
            );
            history.receipts.remove(&(old.sender, old.nonce));
            counts.evicted += 1;
        }
    } else {
        counts.retained_messages += 1;
    }
    Ok(())
}
fn latency(l: &mut Latency, timestamp: u64, now: u64) {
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
    l.buckets[index] += 1;
}
impl Commit<Action> for Chat {
    fn commit(
        &self,
        Plan { action, target }: Plan,
        _block: u64,
        _authority: &CommitToken,
    ) -> Result<()> {
        let mut state = self.state.borrow_mut();
        match action.operation {
            Operation::Users(users) => {
                for (id, principal) in users {
                    if let std::collections::hash_map::Entry::Vacant(entry) = state.users.entry(id)
                    {
                        entry.insert(User {
                            principal,
                            history: None,
                        });
                        state.counts.users += 1;
                    }
                }
            }
            Operation::Channels(channels) => {
                for id in channels {
                    if let std::collections::hash_map::Entry::Vacant(entry) =
                        state.channels.entry(id)
                    {
                        entry.insert(Channel {
                            members: HashMap::new(),
                            readers: HashSet::new(),
                            history: History::new(),
                        });
                        state.counts.channels += 1;
                    }
                }
            }
            Operation::Members(members) => {
                for (user, channel, principal) in members {
                    let channel = state
                        .channels
                        .get_mut(&channel)
                        .ok_or(Error::Corrupt("prepared chat membership channel"))?;
                    let added = channel.members.insert(user, principal).is_none();
                    channel.readers.insert(principal);
                    if added {
                        state.counts.memberships += 1;
                    }
                }
            }
            Operation::CopyDirect(command) => {
                let State { users, counts, .. } = &mut *state;
                let Target::User(id) = target else {
                    return Err(Error::Corrupt("prepared chat copy target"));
                };
                let user = users
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("prepared chat copy user"))?;
                append(
                    user.history.get_or_insert_with(History::new),
                    &command,
                    action.now,
                    300,
                    counts,
                )?;
                counts.direct_copies += 1;
            }
            Operation::Deliver(command) => {
                let State {
                    users,
                    channels,
                    counts,
                    latency: l,
                } = &mut *state;
                if let Target::Channel(id) = target {
                    let channel = channels
                        .get_mut(&id)
                        .ok_or(Error::Corrupt("prepared chat delivery channel"))?;
                    append(&mut channel.history, &command, action.now, 3000, counts)?;
                    counts.channel_messages += 1;
                } else {
                    let Target::User(id) = target else {
                        return Err(Error::Corrupt("prepared chat delivery target"));
                    };
                    let user = users
                        .get_mut(&id)
                        .ok_or(Error::Corrupt("prepared chat delivery user"))?;
                    append(
                        user.history.get_or_insert_with(History::new),
                        &command,
                        action.now,
                        300,
                        counts,
                    )?;
                    counts.direct_messages += 1;
                }
                latency(l, command.timestamp, action.now);
            }
        }
        Ok(())
    }
}
