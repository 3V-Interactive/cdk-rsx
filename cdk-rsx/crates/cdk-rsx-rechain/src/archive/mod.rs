//! Optional archive storage and acknowledged transfer primitives.
//!
//! Hosts pass the actual IC caller/time to reads and authenticate append callers.
//! Archives retain original openings, independently bind native read hooks, and
//! never substitute a caller's redacted/restricted read view for stored history.
pub mod coordinator;
pub mod memory;
use crate::{
    ReadContext,
    block::{self, Block, Hash},
    settings::ChainReadConfig,
    wire,
};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error as StorageError, Result};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
pub use coordinator::{Coordinator, Retention, Transfer, TransferStatus};
use std::rc::Rc;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize,
)]
pub struct Limits {
    /// Original payload-byte capacity, independently of physical Store pages.
    pub max_records: u64,
    pub max_bytes: u64,
    pub max_payload_bytes: u32,
}
impl Limits {
    pub(crate) fn validate(self) -> Result<()> {
        if self.max_records == 0
            || self.max_bytes == 0
            || self.max_payload_bytes == 0
            || self.max_payload_bytes > 1_000_000
        {
            return Err(StorageError::InvalidInput("invalid archive capacity"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub enum Error {
    Unauthorized,
    UnknownChain(u8),
    InvalidRange,
    PayloadTooLarge,
    RequestTooLarge,
    InvalidRecord { id: u64, reason: String },
    ParentMismatch(u64),
    ConflictingRetry(u64),
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct AppendRequest {
    pub chain: u8,
    pub start: u64,
    pub blocks: Vec<Block>,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct Acknowledgement {
    pub source: Principal,
    pub chain: u8,
    pub start: u64,
    pub next: u64,
    pub accepted: u32,
    pub first_index: u64,
    pub chain_records: u64,
    pub total_records: u64,
    pub total_bytes: u64,
    pub last_hash: Option<block::Hash>,
    pub full: bool,
}
pub type AppendResponse = core::result::Result<Acknowledgement, Error>;
pub const ACK_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits::new(1024);
const TRANSFER_BYTES: u64 = 1_450_000;

pub(crate) fn validate_configs(configs: &[ChainReadConfig]) -> Result<Vec<(u8, Vec<u8>)>> {
    if configs.is_empty() || configs.len() > 256 {
        return Err(StorageError::InvalidInput(
            "archive requires explicit chain read contracts",
        ));
    }
    let mut contracts = Vec::new();
    for config in configs {
        if contracts.iter().any(|(id, _)| *id == config.id) {
            return Err(StorageError::InvalidInput(
                "duplicate archive chain read contract",
            ));
        }
        let encoded = block::encode(&config.contract)
            .map_err(|_| StorageError::InvalidInput("invalid archive read contract"))?;
        contracts.push((config.id, encoded));
    }
    Ok(contracts)
}

pub struct Store {
    state: Binding<memory::Memory>,
    reads: [Option<ChainReadConfig>; 256],
}
pub struct View<'a, A: Access> {
    owner: &'a Store,
    state: MemoryView<'a, A, memory::Memory>,
}
impl Store {
    pub fn bind(
        access: &impl Access,
        module: ModuleRef<memory::Memory>,
        source: Principal,
        genesis: Hash,
        limits: Limits,
        configs: &[ChainReadConfig],
    ) -> Result<Rc<Self>> {
        limits.validate()?;
        let contracts = validate_configs(configs)?;
        let state = memory::bind(module);
        {
            let view = state.view(access);
            let saved = view.read()?;
            if saved.source != source
                || saved.genesis != genesis
                || saved.max_records != limits.max_records
                || saved.max_bytes != limits.max_bytes
                || saved.max_payload_bytes != limits.max_payload_bytes
                || saved.contracts.len() != contracts.len()
                || contracts.iter().any(|(id, contract)| {
                    saved
                        .contracts
                        .get(id)
                        .is_none_or(|stored| stored.as_slice() != contract.as_slice())
                })
            {
                return Err(StorageError::InvalidInput(
                    "archive configuration differs from saved contract",
                ));
            }
        }
        let mut reads = std::array::from_fn(|_| None);
        for config in configs {
            reads[config.id as usize] = Some(ChainReadConfig {
                id: config.id,
                contract: config.contract,
                read: config.read,
            });
        }
        Ok(Rc::new(Self { state, reads }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            owner: self,
            state: self.state.view(access),
        }
    }
}
impl<A: Access> View<'_, A> {
    pub fn total_records(&self) -> Result<u64> {
        Ok(self.state.read()?.total_records)
    }
    pub fn total_bytes(&self) -> Result<u64> {
        Ok(self.state.read()?.total_bytes)
    }
    /// Query context is the real endpoint caller/time, never client Wire input.
    ///
    /// Rejects requests containing more than [`crate::MAX_BLOCK_REQUEST_RANGES`]
    /// ranges with `Ok(Err(wire::ChainError::ReadRejected(_)))` before scanning
    /// archived blocks.
    pub fn get_blocks(
        &self,
        requests: &[wire::TransactionRange],
        chain: u8,
        context: &ReadContext,
    ) -> Result<wire::GetBlocksResponse> {
        if let Err(error) = wire::check_range_limit(requests.len()) {
            return Ok(Err(error));
        }
        let Some(config) = &self.owner.reads[chain as usize] else {
            return Ok(Err(wire::ChainError::UnknownChain(chain)));
        };
        let saved = self.state.read()?;
        let Some(state) = saved.chains.get(&chain) else {
            return Ok(Err(wire::ChainError::UnknownChain(chain)));
        };
        let next = state.first + state.blocks.len() as u64;
        let mut blocks = Vec::new();
        let mut bytes = 512u64;
        let mut scanned = 512u64;
        'requests: for request in requests {
            let Some(start) = request.start.try_to_u64() else {
                continue;
            };
            let end = start
                .saturating_add(request.length.try_to_u64().unwrap_or(u64::MAX))
                .min(next);
            for id in start.max(state.first)..end {
                if blocks.len() == crate::MAX_BLOCKS_PER_REPLY {
                    break 'requests;
                }
                let stored = state
                    .blocks
                    .get((id - state.first) as usize)
                    .expect("archive range is contiguous");
                // Limit original bytes inspected as well as returned view bytes:
                // many tiny Restricted headers cannot trigger a gigabyte hash scan.
                let original_cost = stored.header.len() as u64 + stored.payload.len() as u64 + 64;
                if scanned + original_cost > TRANSFER_BYTES {
                    break 'requests;
                }
                scanned += original_cost;
                let header = memory::header(&stored)?;
                if header.context.source != saved.source
                    || header.context.genesis != saved.genesis
                    || header.context.chain != chain
                    || header.context.index != id
                    || header.context.contract != config.contract
                {
                    return Err(StorageError::Corrupt("archived read contract mismatch"));
                }
                let block = match config.read_parts(
                    &header,
                    stored.payload.as_slice(),
                    &stored.opening,
                    context,
                ) {
                    Ok(block) => block,
                    Err(reason) => return Ok(Err(wire::ChainError::ReadRejected(reason))),
                };
                let item = wire::ServiceBlock {
                    id: id.into(),
                    block,
                };
                let cost = cdk_rsx_wire::encoded_len(&item, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
                    .map_err(|_| {
                    StorageError::InvalidInput("archive read view exceeds Wire limits")
                })? as u64;
                if bytes + cost > TRANSFER_BYTES {
                    break 'requests;
                }
                blocks.push(item);
                bytes += cost;
            }
        }
        Ok(Ok(wire::GetBlocksResult {
            chain,
            log_length: next.into(),
            blocks,
            archived_blocks: vec![],
        }))
    }
}
impl View<'_, Scope<'_>> {
    pub fn append(&self, caller: Principal, request: AppendRequest) -> Result<AppendResponse> {
        // Authenticate and validate the entire original request before mutation.
        // All metadata/openings participate in exact retry equality.
        let (first, overlap, headers) = {
            let saved = self.state.read()?;
            if caller != saved.source {
                return Ok(Err(Error::Unauthorized));
            }
            let Some(config) = &self.owner.reads[request.chain as usize] else {
                return Ok(Err(Error::UnknownChain(request.chain)));
            };
            if request.blocks.is_empty() {
                return Ok(Err(Error::InvalidRange));
            }
            if request.blocks.len() > 1000 {
                return Ok(Err(Error::RequestTooLarge));
            }
            let size =
                cdk_rsx_wire::encoded_len(&(&request,), cdk_rsx_reactor::wire::PAYLOAD_LIMITS);
            if size.is_err() || size.unwrap() as u64 > TRANSFER_BYTES {
                return Ok(Err(Error::RequestTooLarge));
            }
            if request
                .start
                .checked_add(request.blocks.len() as u64)
                .is_none()
            {
                return Ok(Err(Error::InvalidRange));
            }
            let state = saved.chains.get(&request.chain);
            let first = state.as_ref().map_or(request.start, |state| state.first);
            let next = state.as_ref().map_or(request.start, |state| {
                state.first + state.blocks.len() as u64
            });
            if request.start < first || request.start > next {
                return Ok(Err(Error::InvalidRange));
            }
            let overlap = (next - request.start).min(request.blocks.len() as u64) as usize;
            let mut parent = if request.start > first {
                Some(
                    memory::load(
                        &state
                            .as_ref()
                            .unwrap()
                            .blocks
                            .get((request.start - first - 1) as usize)
                            .unwrap(),
                    )?
                    .hash(),
                )
            } else {
                None
            };
            let mut headers = Vec::with_capacity(request.blocks.len());
            for (offset, block) in request.blocks.iter().enumerate() {
                let id = request.start + offset as u64;
                if block.payload.len() > saved.max_payload_bytes as usize {
                    return Ok(Err(Error::PayloadTooLarge));
                }
                if let Err(reason) = block.validate() {
                    return Ok(Err(Error::InvalidRecord { id, reason }));
                }
                if block.header.context.source != saved.source
                    || block.header.context.genesis != saved.genesis
                    || block.header.context.chain != request.chain
                    || block.header.context.index != id
                    || block.header.context.contract != config.contract
                {
                    return Ok(Err(Error::InvalidRecord {
                        id,
                        reason: "archive source/genesis/chain/index/read contract mismatch".into(),
                    }));
                }
                let phash = block.header.context.phash;
                if (id == 0 && phash.is_some())
                    || (id > 0 && phash.is_none())
                    || parent.is_some_and(|hash| phash != Some(hash))
                {
                    return Ok(Err(Error::ParentMismatch(id)));
                }
                if offset < overlap {
                    let prior = state
                        .as_ref()
                        .unwrap()
                        .blocks
                        .get((id - first) as usize)
                        .unwrap();
                    if memory::load(&prior)? != *block {
                        return Ok(Err(Error::ConflictingRetry(id)));
                    }
                }
                headers.push(memory::encode_header(&block.header)?);
                parent = Some(block.hash());
            }
            (first, overlap, headers)
        };
        let mut saved = self.state.write()?;
        if saved.chains.get(&request.chain).is_none() {
            saved.chains.insert(
                request.chain,
                memory::current::ChainState {
                    first,
                    blocks: cdk_rsx_collections::nyxus::Vec::new(),
                },
            );
        }
        let mut accepted = overlap;
        for (block, header) in request.blocks.iter().zip(headers).skip(overlap) {
            if saved.total_records >= saved.max_records
                || block.payload.len() as u64 > saved.max_bytes - saved.total_bytes
            {
                break;
            }
            saved.total_records += 1;
            saved.total_bytes += block.payload.len() as u64;
            saved
                .chains
                .get_mut(&request.chain)
                .expect("created archive chain")
                .blocks
                .push(memory::save(block.clone(), header));
            accepted += 1;
        }
        let state = saved
            .chains
            .get(&request.chain)
            .expect("created archive chain");
        let full = accepted < request.blocks.len()
            || saved.total_records == saved.max_records
            || saved.total_bytes == saved.max_bytes;
        Ok(Ok(Acknowledgement {
            source: saved.source,
            chain: request.chain,
            start: request.start,
            next: request.start + accepted as u64,
            accepted: accepted as u32,
            first_index: first,
            chain_records: state.blocks.len() as u64,
            total_records: saved.total_records,
            total_bytes: saved.total_bytes,
            last_hash: accepted
                .checked_sub(1)
                .map(|index| request.blocks[index].hash()),
            full,
        }))
    }
}
#[cfg(test)]
mod tests;
