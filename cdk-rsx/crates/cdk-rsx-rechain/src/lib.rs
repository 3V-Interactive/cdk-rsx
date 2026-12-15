#![feature(arbitrary_self_types_pointers)]
//! Scoped chain histories with retained or directly stable block storage.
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
mod read_limits;
pub mod reader;
pub mod reducer;
pub mod settings;
pub mod stable;
pub mod wire;

pub use block::{
    Disclosure, ReadBlock, ReadContext, ReadDecision, RecordContext, RecordHeader, RecordedPayload,
};
use cdk_rsx_reactor::{Error, Result};
use memory::v1::ParentHash;
pub use read_limits::{DEFAULT_MAX_BLOCK_REQUEST_RANGES, ReadLimits};
pub use reducer::{Commit, CommitToken, Prepare};
pub use settings::{ChainConfig, ChainReadConfig, CommitmentMode, Limits, RecordContract};
use std::rc::Rc;
pub type BlockId = u64;
pub type ChainId = u8;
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
    stable: Option<stable::History>,
    read_limits: ReadLimits,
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
        Self::bind_with_read_limits(access, state, configs, ReadLimits::default())
    }
    /// Bind existing history with an application-selected public read limit.
    /// The limit is not saved and can change on rebind without a migration.
    pub fn bind_with_read_limits(
        access: &impl Access,
        state: ModuleRef<memory::Memory>,
        configs: &[ChainConfig<'_>],
        read_limits: ReadLimits,
    ) -> Result<Rc<Self>> {
        Self::bind_history(access, state, configs, read_limits, None)
    }

    /// Bind an owner created with [stable::new]. All recorded blocks
    /// go straight to stable memory, with the same limits and read policy.
    pub fn bind_stable(
        access: &impl Access,
        state: ModuleRef<stable::Memory>,
        configs: &[ChainConfig<'_>],
    ) -> Result<Rc<Self>> {
        Self::bind_stable_with_read_limits(access, state, configs, ReadLimits::default())
    }

    /// Bind directly stable history with a process-local query limit.
    pub fn bind_stable_with_read_limits(
        access: &impl Access,
        state: ModuleRef<stable::Memory>,
        configs: &[ChainConfig<'_>],
        read_limits: ReadLimits,
    ) -> Result<Rc<Self>> {
        Self::bind_history(
            access,
            stable::metadata(access, state)?,
            configs,
            read_limits,
            Some(stable::History::bind(state)),
        )
    }

    fn bind_history(
        access: &impl Access,
        state: ModuleRef<memory::Memory>,
        configs: &[ChainConfig<'_>],
        read_limits: ReadLimits,
        stable: Option<stable::History>,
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
            if let Some(history) = &stable {
                for config in configs {
                    let chain = &saved.chains[&config.id];
                    if !chain.history.is_empty()
                        || memory::retained_count(chain)? != history.count(access, config.id)?
                    {
                        return Err(Error::Corrupt("stable Rechain range differs"));
                    }
                }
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
        Ok(Rc::new(Self {
            chains,
            state,
            stable,
            read_limits,
        }))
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
    /// Advertise the limits used by this view and by a coordinator reading it.
    pub fn read_limits(&self) -> ReadLimits {
        self.runtime.read_limits
    }
    fn count(&self, id: u8, state: &memory::v1::ChainState) -> Result<u64> {
        match &self.runtime.stable {
            Some(history) => history.count(self.state.access(), id),
            None => Ok(state.history.len() as u64),
        }
    }

    fn record<'s>(
        &self,
        state: &'s memory::v1::ChainState,
        id: u8,
        index: u64,
        budget: u64,
    ) -> Result<Option<memory::Record<'s>>> {
        if let Some(history) = &self.runtime.stable {
            return history.load(self.state.access(), id, index, budget);
        }
        let offset = usize::try_from(index - state.first).map_err(|_| Error::Overflow)?;
        let stored = state
            .history
            .get(offset)
            .ok_or(Error::Corrupt("missing retained Rechain index"))?;
        memory::load(stored, budget)
    }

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
            local_records: self.count(id, state)?,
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
    /// Rejects requests over [`Self::read_limits`] with
    /// `Err(Error::InvalidInput(_))` before scanning history.
    pub fn get_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
        context: &ReadContext,
    ) -> Result<core::result::Result<GetBlocksResult, LibraryError>> {
        if !self.read_limits().allows_ranges(requests.len()) {
            return Err(Error::InvalidInput("too many block ranges requested"));
        }
        self.get_blocks_within_range_limit(id, requests, context)
    }

    fn get_blocks_within_range_limit(
        &self,
        id: u8,
        requests: &[TransactionRange],
        context: &ReadContext,
    ) -> Result<core::result::Result<GetBlocksResult, LibraryError>> {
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
                // Bound original scan work even for tiny restricted replies.
                let Some(record) = self.record(state, id, index, 1_450_000 - scanned)? else {
                    break 'requests;
                };
                scanned += record.size;
                let header = record.header;
                if header.context.source != config.source
                    || header.context.genesis != config.genesis
                    || header.context.index != index
                {
                    return Err(Error::Corrupt("retained record domain differs"));
                }
                let view = match read.read_parts(&header, &record.payload, &record.opening, context)
                {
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

    /// Internal transfers bypass the submitted range count and still obey the page cap.
    /// The coordinator constructs its own range. Never expose as a public query.
    pub(crate) fn original_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
    ) -> Result<core::result::Result<OriginalBlocksResult, LibraryError>> {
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
                let Some(saved) = self.record(state, id, index, 1_450_000 - bytes)? else {
                    break 'requests;
                };
                let block = saved.into_block();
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
        if state.first != start || count > self.count(id, state)? {
            return Err(Error::Corrupt("archive prefix changed during transfer"));
        }
        if count == 0 {
            return Ok(());
        }
        let end = start.checked_add(count).ok_or(Error::Overflow)?;
        let tail = self
            .record(state, id, end - 1, u64::MAX)?
            .ok_or(Error::Corrupt("missing archive prefix tail"))?
            .into_block();
        if hash != Some(tail.hash()) {
            return Err(Error::Corrupt("archive prefix hash differs"));
        }
        if let Some(history) = &self.runtime.stable {
            let bytes = abort_on_commit_error(history.release(self.state.access(), id, start..end));
            state.local_bytes = state
                .local_bytes
                .checked_sub(bytes)
                .expect("checked stable prefix");
        } else {
            for _ in 0..count {
                let block = state.history.pop_front().expect("checked archive prefix");
                state.local_bytes -= memory::stored_bytes(&block);
            }
        }
        state.first = end;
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
                self.count(id, s)?,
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
            let header =
                block::encode_header(&block.header).map_err(|_| Error::Corrupt("record header"))?;
            let size = (header.len() + block.payload.len() + 32) as u64;
            if local_records >= c.limits.max_local_records
                || size > c.limits.max_local_bytes.saturating_sub(local_bytes)
            {
                return Ok(Err(DispatchError::Rechain(LibraryError::StorageFull)));
            }
            Some((block, header, size))
        } else {
            None
        };
        // Rejections are complete. An invariant failure after this point traps
        // so IC rollback covers the history and every reducer synchronously.
        let committed = (|| -> Result<()> {
            let recorded_hash = if let Some((block, header, size)) = prepared_record {
                let hash = block.hash();
                let mut saved = self.state.write()?;
                let state = saved
                    .chains
                    .get_mut(&id)
                    .ok_or(Error::Corrupt("missing Rechain chain"))?;
                state.local_bytes += size;
                state.phash = ParentHash::from_option(Some(hash));
                if let Some(history) = &self.runtime.stable {
                    history.append(
                        self.state.access(),
                        id,
                        block_id,
                        &header,
                        &block.payload,
                        block.opening,
                    )?;
                } else {
                    state.history.push_back(memory::save_block(header, block));
                }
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
