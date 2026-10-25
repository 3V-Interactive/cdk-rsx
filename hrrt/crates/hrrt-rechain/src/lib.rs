//! Heap-only Rechain: typed synchronous reducers and canonical chained blocks.
//! Ordinary Rust allocation; intentionally no upgrade persistence.
pub mod block;
pub mod certification;
pub mod cleanup;
pub mod ic;
pub mod idempotency;
pub mod reducer;
pub mod settings;
pub mod wire;

use hrrt_common::{Error, Result};
pub use reducer::{Commit, CommitToken, Prepare};
pub use settings::{ChainConfig, Limits, Retention};
use std::{cell::RefCell, rc::Rc};
pub type BlockId = u64;
pub type ChainId = u8;
/// A statically bound action stream. Cleanup uses a distinct marker/action type.
pub trait Chain {
    const ID: u8;
    type Action: serde::Serialize;
}
impl<'a> ChainConfig<'a> {
    pub fn of<C: Chain>(name: &'a str, description: &'a str, limits: Limits) -> Self {
        Self {
            id: C::ID,
            name,
            description,
            limits,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum LibraryError {
    UnknownChain(u8),
    StorageFull,
    TransactionTooLarge { actual_bytes: u64, max_bytes: u64 },
    PayloadEncodingFailed(String),
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum DispatchError<E> {
    App(E),
    Rechain(LibraryError),
}
pub type DispatchResult<E> = core::result::Result<BlockId, DispatchError<E>>;
#[derive(Clone, Copy, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct TransactionRange {
    pub start: u64,
    pub length: u64,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct GetBlocksResult {
    pub chain: u8,
    pub log_length: u64,
    pub blocks: Vec<block::ServiceBlock>,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Stats {
    pub chain: u8,
    pub first_index: u64,
    pub next_index: u64,
    pub local_records: u64,
    pub local_bytes: u64,
    pub phash: Option<block::Hash>,
    pub recorded: bool,
}

struct StoredBlock {
    payload: Vec<u8>,
    phash: Option<block::Hash>,
}
struct ChainState {
    history: Vec<StoredBlock>,
    next: u64,
    phash: Option<block::Hash>,
    local_bytes: u64,
}
struct Registered {
    name: String,
    description: String,
    limits: Limits,
    state: RefCell<ChainState>,
}
pub struct Runtime {
    chains: [Option<Registered>; 256],
}
impl Runtime {
    pub fn new(configs: &[ChainConfig<'_>]) -> Result<Rc<Self>> {
        let mut chains: [Option<Registered>; 256] = std::array::from_fn(|_| None);
        let mut names = std::collections::BTreeSet::new();
        for c in configs {
            if chains[c.id as usize].is_some()
                || !names.insert(c.name)
                || c.name.is_empty()
                || c.name.len() > 128
                || c.description.len() > 2048
                || (c.limits.record
                    && (c.limits.max_payload_bytes == 0
                        || c.limits.max_payload_bytes > 1_000_000
                        || c.limits.max_local_records == 0
                        || c.limits.max_local_bytes == 0))
            {
                return Err(Error::InvalidInput(
                    "invalid or duplicate Rechain configuration",
                ));
            }
            // This first matched workload has no archive fleet. Reject it rather
            // than silently accepting a policy this experiment has not ported.
            if c.limits.archive.is_some() {
                return Err(Error::InvalidInput("HRRT archive fleet not ported"));
            }
            chains[c.id as usize] = Some(Registered {
                name: c.name.into(),
                description: c.description.into(),
                limits: c.limits,
                state: RefCell::new(ChainState {
                    history: Vec::new(),
                    next: 0,
                    phash: None,
                    local_bytes: 0,
                }),
            });
        }
        Ok(Rc::new(Self { chains }))
    }
    pub fn stats(&self, id: u8) -> Result<Option<Stats>> {
        Ok(self.chains[id as usize].as_ref().map(|c| {
            let state = c.state.borrow();
            Stats {
                chain: id,
                first_index: 0,
                next_index: state.next,
                local_records: state.history.len() as u64,
                local_bytes: state.local_bytes,
                phash: state.phash,
                recorded: c.limits.record,
            }
        }))
    }
    pub fn chain_ids(&self) -> Result<Vec<u8>> {
        Ok(self
            .chains
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.as_ref().map(|_| i as u8))
            .collect())
    }
    pub fn get_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
    ) -> Result<core::result::Result<GetBlocksResult, LibraryError>> {
        let Some(c) = &self.chains[id as usize] else {
            return Ok(Err(LibraryError::UnknownChain(id)));
        };
        let state = c.state.borrow();
        let next = if c.limits.record { state.next } else { 0 };
        let mut blocks = Vec::new();
        let mut bytes = 512u64;
        'requests: for request in requests {
            let end = request.start.saturating_add(request.length).min(next);
            for index in request.start..end {
                if blocks.len() == 1000 {
                    break 'requests;
                }
                let Some(saved) = state.history.get(index as usize) else {
                    break;
                };
                let cost = saved.payload.len() as u64
                    + 40
                    + leb_size(saved.payload.len() as u64)
                    + leb_size(index);
                if bytes + cost > 1_450_000 {
                    break 'requests;
                }
                blocks.push(block::ServiceBlock {
                    id: index,
                    block: block::Block {
                        payload: saved.payload.clone(),
                        phash: saved.phash,
                    },
                });
                bytes += cost;
            }
        }
        Ok(Ok(GetBlocksResult {
            chain: id,
            log_length: next,
            blocks,
        }))
    }
    pub fn dispatch<C: Chain, R: Commit<C::Action>>(
        &self,
        action: &C::Action,
        reducers: &R,
        timestamp: u64,
        listener: impl FnOnce(&C::Action, BlockId) -> Result<()>,
    ) -> Result<DispatchResult<R::Error>> {
        let id = C::ID;
        let Some(c) = &self.chains[id as usize] else {
            return Ok(Err(DispatchError::Rechain(LibraryError::UnknownChain(id))));
        };
        let plan = match reducers.prepare(action)? {
            Ok(plan) => plan,
            Err(error) => return Ok(Err(DispatchError::App(error))),
        };
        let (block_id, phash, local_records, local_bytes) = {
            let s = c.state.borrow();
            (s.next, s.phash, s.history.len() as u64, s.local_bytes)
        };
        let next = block_id.checked_add(1).ok_or(Error::Overflow)?;
        let payload = if c.limits.record {
            let payload = match block::encode(action) {
                Ok(bytes) => bytes,
                Err(reason) => {
                    return Ok(Err(DispatchError::Rechain(
                        LibraryError::PayloadEncodingFailed(reason),
                    )));
                }
            };
            if payload.len() > c.limits.max_payload_bytes as usize {
                return Ok(Err(DispatchError::Rechain(
                    LibraryError::TransactionTooLarge {
                        actual_bytes: payload.len() as u64,
                        max_bytes: c.limits.max_payload_bytes as u64,
                    },
                )));
            }
            if local_records >= c.limits.max_local_records
                || payload.len() as u64 > c.limits.max_local_bytes.saturating_sub(local_bytes)
            {
                return Ok(Err(DispatchError::Rechain(LibraryError::StorageFull)));
            }
            Some(payload)
        } else {
            None
        };
        // Rejections are complete. Subsequent invariant failures must trap so
        // IC rollback covers canonical history and every reducer together.
        let committed = (|| -> Result<()> {
            if let Some(payload) = payload {
                let block = block::Block { payload, phash };
                let hash = block.hash();
                let mut state = c.state.borrow_mut();
                state.local_bytes += block.payload.len() as u64;
                state.phash = Some(hash);
                state.history.push(StoredBlock {
                    payload: block.payload,
                    phash: block.phash,
                });
            }
            reducers.commit(plan, block_id, &CommitToken { chain: id })?;
            c.state.borrow_mut().next = next;
            if c.limits.record {
                ic::recorded(
                    id,
                    certification::Tip::Tip {
                        index: block_id,
                        hash: c.state.borrow().phash.expect("recorded hash"),
                    },
                    timestamp,
                );
            }
            listener(action, block_id)?;
            Ok(())
        })();
        abort_on_commit_error(committed);
        Ok(Ok(block_id))
    }
}
pub(crate) fn abort_on_commit_error<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| {
        cdk_rsx::trap(format!("Rechain committed mutation failed: {error:?}"))
    })
}
fn leb_size(mut n: u64) -> u64 {
    let mut b = 1;
    while n >= 128 {
        n >>= 7;
        b += 1;
    }
    b
}
#[cfg(test)]
mod tests;
