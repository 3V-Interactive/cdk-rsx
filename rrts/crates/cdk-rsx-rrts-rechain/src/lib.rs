#![feature(arbitrary_self_types_pointers)]
//! Scoped, owner-private chain histories with Hylix data.
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    hylix::binding::{Memory as Binding, MemoryView},
};
pub mod archive;
pub mod block;
pub mod certification;
pub mod cleanup;
pub mod ic;
pub mod idempotency;
pub mod memory;
pub mod reader;
pub mod reducer;
pub mod settings;
pub mod wire;

use memory::v1::{ParentHash, StoredBlock};
pub use reducer::{Commit, CommitToken, Prepare};
pub use settings::{ChainConfig, Limits};
use cdk_rsx_common::{Error, Result};
use std::rc::Rc;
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

struct Registered {
    name: String,
    description: String,
    limits: Limits,
}
/// Process-local configuration and a nonowning module binding. The actor root
/// owns persistent history; dropping this service changes no data lifetime.
pub struct Runtime {
    chains: [Option<Registered>; 256],
    state: Binding<memory::Memory>,
}
/// A borrowed service view in the caller's shared root frame. No method opens a
/// second frame, and no access guard can survive the caller's scope.
/// Query views cannot dispatch:
/// ```compile_fail
/// use cdk_rsx_rechain::{Runtime, Chain, Commit};
/// use cdk_rsx_store::ReadScope;
/// fn query<C: Chain, R: Commit<C::Action>>(runtime: &Runtime, scope: &ReadScope<'_>,
///     action: &C::Action, reducers: &R) {
///     let _ = runtime.view(scope).dispatch::<C, R>(action, reducers, 0, |_, _| Ok(()));
/// }
/// ```
pub struct View<'a, A: Access> {
    runtime: &'a Runtime,
    state: MemoryView<'a, A, memory::Memory>,
}
impl<A: Access> Copy for View<'_, A> {}
impl<A: Access> Clone for View<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Runtime {
    pub fn bind(
        access: &impl Access,
        state: ModuleRef<memory::Memory>,
        configs: &[ChainConfig<'_>],
    ) -> Result<Rc<Self>> {
        validate_configs(configs)?;
        let state = memory::bind(state);
        {
            let view = state.view(access);
            let saved = view.read()?;
            if saved.chains.len() != configs.len()
                || configs.iter().any(|c| {
                    saved.chains.get(&c.id).is_none_or(|s| {
                        s.name.as_str() != c.name
                            || s.description.as_str() != c.description
                            || s.limits != memory::limits(c.limits)
                    })
                })
            {
                return Err(Error::InvalidInput(
                    "Rechain configuration differs from saved contract",
                ));
            }
        }
        let mut chains = std::array::from_fn(|_| None);
        for c in configs {
            chains[c.id as usize] = Some(Registered {
                name: c.name.into(),
                description: c.description.into(),
                limits: c.limits,
            });
        }
        Ok(Rc::new(Self { chains, state }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            runtime: self,
            state: self.state.view(access),
        }
    }
}
pub(crate) fn validate_configs(configs: &[ChainConfig<'_>]) -> Result<()> {
    let mut ids = [false; 256];
    let mut names = std::collections::BTreeSet::new();
    for c in configs {
        if std::mem::replace(&mut ids[c.id as usize], true)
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
    }
    Ok(())
}
impl<A: Access> View<'_, A> {
    pub fn stats(&self, id: u8) -> Result<Option<Stats>> {
        let Some(c) = &self.runtime.chains[id as usize] else {
            return Ok(None);
        };
        let saved = self.state.read()?;
        let state = saved
            .chains
            .get(&id)
            .ok_or(Error::Corrupt("missing Rechain chain"))?;
        Ok(Some(Stats {
            chain: id,
            first_index: state.first,
            next_index: state.next,
            local_records: state.history.len() as u64,
            local_bytes: state.local_bytes,
            phash: state.phash.get(),
            recorded: c.limits.record,
        }))
    }
    pub fn chain_ids(&self) -> Result<Vec<u8>> {
        Ok(self
            .runtime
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
        let Some(c) = &self.runtime.chains[id as usize] else {
            return Ok(Err(LibraryError::UnknownChain(id)));
        };
        let saved = self.state.read()?;
        let state = saved
            .chains
            .get(&id)
            .ok_or(Error::Corrupt("missing Rechain chain"))?;
        let next = if c.limits.record { state.next } else { 0 };
        let mut blocks = Vec::new();
        let mut bytes = 512u64;
        'requests: for request in requests {
            let end = request.start.saturating_add(request.length).min(next);
            for index in request.start.max(state.first)..end {
                if blocks.len() == 1000 {
                    break 'requests;
                }
                let Some(saved) = state.history.get((index - state.first) as usize) else {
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
                        payload: saved.payload.as_slice().to_vec(),
                        phash: saved.phash.get(),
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
}
impl View<'_, Scope<'_>> {
    // Only the archive coordinator can release a retained prefix after a
    // source/chain/range/hash-bound acknowledgement. The business tip and next
    // counter are permanent and do not change when local storage is reclaimed.
    pub(crate) fn release_archived_prefix(&self, id: u8, start: u64, count: u64,
        hash: Option<block::Hash>) -> Result<()> {
        let mut saved = self.state.write()?;
        let mut state = saved.chains.get_mut(&id).ok_or(Error::Corrupt("missing Rechain chain"))?;
        if state.first != start || count > state.history.len() as u64 {
            return Err(Error::Corrupt("archive prefix changed during transfer"));
        }
        if count > 0 {
            let tail = state.history.get(count as usize - 1).expect("checked archive prefix");
            let block = block::Block { payload: tail.payload.as_slice().to_vec(), phash: tail.phash.get() };
            if hash != Some(block.hash()) { return Err(Error::Corrupt("archive prefix hash differs")); }
        }
        for _ in 0..count {
            let block = state.history.pop_front().expect("checked archive prefix");
            state.local_bytes -= block.payload.len() as u64;
            cdk_rsx_common::hylix::retire(block);
        }
        state.first += count;
        Ok(())
    }

    pub fn dispatch<C: Chain, R: Commit<C::Action>>(
        &self,
        action: &C::Action,
        reducers: &R,
        timestamp: u64,
        listener: impl FnOnce(&C::Action, BlockId) -> Result<()>,
    ) -> Result<DispatchResult<R::Error>> {
        let id = C::ID;
        let Some(c) = &self.runtime.chains[id as usize] else {
            return Ok(Err(DispatchError::Rechain(LibraryError::UnknownChain(id))));
        };
        let plan = match reducers.prepare(action)? {
            Ok(plan) => plan,
            Err(error) => return Ok(Err(DispatchError::App(error))),
        };
        let (block_id, phash, local_records, local_bytes) = {
            let saved = self.state.read()?;
            let s = saved
                .chains
                .get(&id)
                .ok_or(Error::Corrupt("missing Rechain chain"))?;
            (s.next, s.phash.get(), s.history.len() as u64, s.local_bytes)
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
        // Rejections are complete. An invariant failure after this point traps
        // so IC rollback covers the history and every reducer synchronously.
        let committed = (|| -> Result<()> {
            let recorded_hash = if let Some(payload) = payload {
                let block = block::Block { payload, phash };
                let hash = block.hash();
                let payload = cdk_rsx_common::hylix::SharedSlice::copy_from_slice(&block.payload);
                let mut saved = self.state.write()?;
                let mut state = saved
                    .chains
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("missing Rechain chain"))?;
                state.local_bytes += payload.len() as u64;
                state.phash = ParentHash::from_option(Some(hash));
                state.history.push_back(StoredBlock {
                    payload,
                    phash: ParentHash::from_option(block.phash),
                });
                Some(hash)
            } else {
                None
            };
            reducers.commit(plan, block_id, &CommitToken { chain: id })?;
            {
                let mut saved = self.state.write()?;
                saved
                    .chains
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("missing Rechain chain"))?
                    .next = next;
            }
            if let Some(hash) = recorded_hash {
                ic::recorded(
                    id,
                    certification::Tip::Tip {
                        index: block_id,
                        hash,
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
