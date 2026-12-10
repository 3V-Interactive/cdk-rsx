#![feature(arbitrary_self_types_pointers)]
//! Scoped, owner-private chain histories with Nyxus data.
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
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

pub use block::{
    Disclosure, ReadBlock, ReadContext, ReadDecision, RecordContext, RecordHeader, RecordedPayload,
};
use cdk_rsx_reactor::{Error, Result};
use memory::v1::ParentHash;
pub use reducer::{Commit, CommitToken, Prepare};
pub use settings::{ChainConfig, ChainReadConfig, CommitmentMode, Limits, RecordContract};
use std::rc::Rc;
pub type BlockId = u64;
pub type ChainId = u8;
/// Maximum number of transaction ranges accepted by a single block query.
///
/// Requests containing more than this many ranges are rejected before range
/// conversion or scanning so callers can distinguish an oversized request from
/// an empty result: Wire queries (`View::wire_get_blocks`,
/// `archive::coordinator::View::get_blocks`, and `archive::View::get_blocks`)
/// return `Ok(Err(wire::ChainError::ReadRejected(_)))`, while direct
/// [`View::get_blocks`] calls return `Err(cdk_rsx_reactor::Error::InvalidInput(_))`.
pub const MAX_BLOCK_REQUEST_RANGES: usize = 1000;
/// Maximum number of blocks returned in a single block query or archive batch.
///
/// IC Wire caps encoded payloads at 1,048,576 nodes across its sizing and
/// writing passes, and each full [`block::ServiceBlock`] can carry up to seven
/// 32-byte hashes (`genesis`, `phash`, three contract IDs, `payload_commitment`,
/// and `opening`). Capping replies at 400 blocks keeps full pages — including
/// archived-range redirects — comfortably inside `LARGE_PAYLOAD_LIMITS` without
/// changing the V3 wire layout.
pub const MAX_BLOCKS_PER_REPLY: usize = 400;
/// A statically bound action stream. Cleanup uses a distinct marker/action type.
pub trait Chain {
    const ID: u8;
    type Action: serde::Serialize;
    const CONTRACT: RecordContract = RecordContract::IDENTITY;
    fn record(
        action: &Self::Action,
        _: &RecordContext,
        _: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        block::encode(action).map(RecordedPayload::new)
    }
    fn read(
        _: &RecordHeader,
        _: &[u8],
        _: &ReadContext,
    ) -> core::result::Result<ReadDecision, String> {
        Ok(ReadDecision::Original)
    }
}
impl<'a> ChainConfig<'a> {
    pub fn of<C: Chain>(name: &'a str, description: &'a str, limits: Limits) -> Self {
        Self {
            id: C::ID,
            name,
            description,
            limits,
            source: default_source(),
            genesis: [0; 32],
            contract: C::CONTRACT,
            hook_data: Vec::new(),
            read: C::read,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum LibraryError {
    UnknownChain(u8),
    StorageFull,
    TransactionTooLarge { actual_bytes: u64, max_bytes: u64 },
    PayloadEncodingFailed(String),
    RecordTransformFailed(String),
    ReadTransformFailed(String),
    BlindingKeyUnavailable,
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
pub(crate) struct OriginalBlocksResult {
    pub blocks: Vec<block::OriginalServiceBlock>,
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
    source: cdk_rsx::Principal,
    genesis: block::Hash,
    contract: RecordContract,
    hook_data: Vec<u8>,
    read: settings::ReadHook,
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
#[cdk_rsx::service_view(view = View<'a, A>)]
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
                            || !memory::same_contract(s, c)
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
                source: c.source,
                genesis: c.genesis,
                contract: c.contract,
                hook_data: c.hook_data.clone(),
                read: c.read,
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
            || c.hook_data.len() > settings::MAX_HOOK_DATA_BYTES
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
    /// Query locally retained blocks for `id`.
    ///
    /// Rejects requests containing more than [`MAX_BLOCK_REQUEST_RANGES`]
    /// ranges with `Err(Error::InvalidInput(_))` before scanning history.
    pub fn get_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
        context: &ReadContext,
    ) -> Result<core::result::Result<GetBlocksResult, LibraryError>> {
        if requests.len() > MAX_BLOCK_REQUEST_RANGES {
            return Err(Error::InvalidInput("too many block ranges requested"));
        }
        let Some(config) = self.runtime.chains[id as usize].as_ref() else {
            return Ok(Err(LibraryError::UnknownChain(id)));
        };
        let read = ChainReadConfig {
            id,
            contract: config.contract,
            read: config.read,
        };
        let saved = self.state.read()?;
        let state = saved
            .chains
            .get(&id)
            .ok_or(Error::Corrupt("missing Rechain chain"))?;
        let next = if config.limits.record { state.next } else { 0 };
        let mut blocks = Vec::new();
        let mut bytes = 512u64;
        let mut scanned = 512u64;
        'requests: for request in requests {
            let end = request.start.saturating_add(request.length).min(next);
            for index in request.start.max(state.first)..end {
                if blocks.len() == MAX_BLOCKS_PER_REPLY {
                    break 'requests;
                }
                let Some(record) = state.history.get((index - state.first) as usize) else {
                    break;
                };
                // A restricted response is small, but computing its original
                // commitment still reads/hashes the retained body. Bound both.
                let original_cost = memory::stored_bytes(record);
                if scanned + original_cost > 1_450_000 {
                    break 'requests;
                }
                scanned += original_cost;
                let header: RecordHeader = block::decode_header(record.header.as_slice())
                    .map_err(|_| Error::Corrupt("retained record header"))?;
                if header.context.source != config.source
                    || header.context.genesis != config.genesis
                    || header.context.index != index
                {
                    return Err(Error::Corrupt("retained record domain differs"));
                }
                let view = match read.read_parts(
                    &header,
                    record.payload.as_slice(),
                    &record.opening,
                    context,
                ) {
                    Ok(value) => value,
                    Err(error) => return Ok(Err(LibraryError::ReadTransformFailed(error))),
                };
                let cost = block::encode(&view)
                    .map_err(|_| Error::Corrupt("bounded record read encoding"))?
                    .len() as u64
                    + 16;
                if bytes + cost > 1_450_000 {
                    break 'requests;
                }
                bytes += cost;
                blocks.push(block::ServiceBlock {
                    id: index,
                    block: view,
                });
            }
        }
        Ok(Ok(GetBlocksResult {
            chain: id,
            log_length: next,
            blocks,
        }))
    }

    /// Internal original-record transfer. Never expose as a public query.
    pub(crate) fn original_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
    ) -> Result<core::result::Result<OriginalBlocksResult, LibraryError>> {
        if requests.len() > MAX_BLOCK_REQUEST_RANGES {
            return Err(Error::InvalidInput("too many block ranges requested"));
        }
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
                if blocks.len() == MAX_BLOCKS_PER_REPLY {
                    break 'requests;
                }
                let Some(saved) = state.history.get((index - state.first) as usize) else {
                    break;
                };
                let block = memory::load_block(saved)?;
                let cost = block::encode(&block)
                    .map_err(|_| Error::Corrupt("bounded retained record"))?
                    .len() as u64
                    + 16;
                if bytes + cost > 1_450_000 {
                    break 'requests;
                }
                blocks.push(block::OriginalServiceBlock { id: index, block });
                bytes += cost;
            }
        }
        Ok(Ok(OriginalBlocksResult { blocks }))
    }
}
impl View<'_, Scope<'_>> {
    /// Install an owner-private per-chain commitment key. No key is a record,
    /// configuration DTO, query response or Debug value. Installation is once-only.
    pub fn install_blinding_key(&self, chain: u8, epoch: u64, seed: [u8; 32]) -> Result<()> {
        if epoch == 0 || seed == [0; 32] {
            return Err(Error::InvalidInput("invalid record blinding key"));
        }
        let Some(config) = &self.runtime.chains[chain as usize] else {
            return Err(Error::InvalidInput("unknown blinding chain"));
        };
        if config.contract.commitment != CommitmentMode::Blinded {
            return Err(Error::InvalidInput("public chain has no blinding key"));
        }
        let mut saved = self.state.write()?;
        let state = saved
            .chains
            .get_mut(&chain)
            .ok_or(Error::Corrupt("missing blinding chain"))?;
        if state.blinding.ready {
            if state.blinding.epoch == epoch && state.blinding.seed == seed {
                return Ok(());
            }
            return Err(Error::InvalidInput("record blinding key already installed"));
        }
        state.blinding.seed = seed;
        state.blinding.epoch = epoch;
        state.blinding.ready = true;
        Ok(())
    }
    // Only the archive coordinator can release a retained prefix after a
    // source/chain/range/hash-bound acknowledgement. The business tip and next
    // counter are permanent and do not change when local storage is reclaimed.
    pub(crate) fn release_archived_prefix(
        &self,
        id: u8,
        start: u64,
        count: u64,
        hash: Option<block::Hash>,
    ) -> Result<()> {
        let mut saved = self.state.write()?;
        let state = saved
            .chains
            .get_mut(&id)
            .ok_or(Error::Corrupt("missing Rechain chain"))?;
        if state.first != start || count > state.history.len() as u64 {
            return Err(Error::Corrupt("archive prefix changed during transfer"));
        }
        if count > 0 {
            let tail = state
                .history
                .get(count as usize - 1)
                .expect("checked archive prefix");
            let block = memory::load_block(tail)?;
            if hash != Some(block.hash()) {
                return Err(Error::Corrupt("archive prefix hash differs"));
            }
        }
        for _ in 0..count {
            let block = state.history.pop_front().expect("checked archive prefix");
            state.local_bytes -= memory::stored_bytes(&block);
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
        let (block_id, phash, local_records, local_bytes, blinding_ready, blinding_epoch_saved) = {
            let saved = self.state.read()?;
            let s = saved
                .chains
                .get(&id)
                .ok_or(Error::Corrupt("missing Rechain chain"))?;
            (
                s.next,
                s.phash.get(),
                s.history.len() as u64,
                s.local_bytes,
                s.blinding.ready,
                s.blinding.epoch,
            )
        };
        let next = block_id.checked_add(1).ok_or(Error::Overflow)?;
        if c.contract != C::CONTRACT {
            return Err(Error::InvalidInput(
                "dispatch record contract differs from registered chain",
            ));
        }
        let committed_at_ns = record_time(timestamp);
        let prepared_record = if c.limits.record {
            let blinding_epoch = match c.contract.commitment {
                CommitmentMode::Public => 0,
                CommitmentMode::Blinded if blinding_ready => blinding_epoch_saved,
                CommitmentMode::Blinded => {
                    return Ok(Err(DispatchError::Rechain(
                        LibraryError::BlindingKeyUnavailable,
                    )));
                }
            };
            let context = RecordContext {
                source: c.source,
                genesis: c.genesis,
                chain: id,
                index: block_id,
                phash,
                committed_at_ns,
                contract: c.contract,
                blinding_epoch,
            };
            let record = match C::record(action, &context, &c.hook_data) {
                Ok(value) => value,
                Err(error) => {
                    return Ok(Err(DispatchError::Rechain(
                        LibraryError::RecordTransformFailed(error),
                    )));
                }
            };
            if record.bytes.len() > c.limits.max_payload_bytes as usize {
                return Ok(Err(DispatchError::Rechain(
                    LibraryError::TransactionTooLarge {
                        actual_bytes: record.bytes.len() as u64,
                        max_bytes: c.limits.max_payload_bytes as u64,
                    },
                )));
            }
            if record.read_policy.len() > settings::MAX_READ_POLICY_BYTES {
                return Ok(Err(DispatchError::Rechain(
                    LibraryError::TransactionTooLarge {
                        actual_bytes: record.read_policy.len() as u64,
                        max_bytes: settings::MAX_READ_POLICY_BYTES as u64,
                    },
                )));
            }
            let header = RecordHeader {
                format: block::RECORD_FORMAT,
                context,
                read_policy: record.read_policy,
            };
            let opening = match c.contract.commitment {
                CommitmentMode::Public => [0; 32],
                CommitmentMode::Blinded => {
                    let saved = self.state.read()?;
                    let state = saved
                        .chains
                        .get(&id)
                        .ok_or(Error::Corrupt("missing chain"))?;
                    let mut h = blake3::Hasher::new_keyed(&state.blinding.seed);
                    h.update(b"rechain/private-opening/v3\0");
                    let encoded = block::encode_header(&header)
                        .map_err(|_| Error::Corrupt("bounded record header"))?;
                    h.update(&(encoded.len() as u64).to_le_bytes());
                    h.update(&encoded);
                    h.update(blake3::hash(&record.bytes).as_bytes());
                    *h.finalize().as_bytes()
                }
            };
            let block = block::Block {
                header,
                payload: record.bytes,
                opening,
            };
            if let Err(error) = block.validate() {
                return Ok(Err(DispatchError::Rechain(
                    LibraryError::RecordTransformFailed(error),
                )));
            }
            let size = (block::encode_header(&block.header)
                .map_err(|_| Error::Corrupt("record header"))?
                .len()
                + block.payload.len()
                + 32) as u64;
            if local_records >= c.limits.max_local_records
                || size > c.limits.max_local_bytes.saturating_sub(local_bytes)
            {
                return Ok(Err(DispatchError::Rechain(LibraryError::StorageFull)));
            }
            Some((block, size))
        } else {
            None
        };
        // Rejections are complete. An invariant failure after this point traps
        // so IC rollback covers the history and every reducer synchronously.
        let committed = (|| -> Result<()> {
            let recorded_hash = if let Some((block, size)) = prepared_record {
                let hash = block.hash();
                let stored = memory::save_block(block)?;
                let mut saved = self.state.write()?;
                let state = saved
                    .chains
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("missing Rechain chain"))?;
                state.local_bytes += size;
                state.phash = ParentHash::from_option(Some(hash));
                state.history.push_back(stored);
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
                    committed_at_ns,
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
fn default_source() -> cdk_rsx::Principal {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::canister_self()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        cdk_rsx::Principal::anonymous()
    }
}
fn record_time(timestamp: u64) -> u64 {
    #[cfg(target_family = "wasm")]
    {
        let _ = timestamp;
        cdk_rsx::api::time()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        timestamp
    }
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
