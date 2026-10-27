//! Optional archive storage and acknowledged transfer primitives.
//!
//! Hosts authenticate their normal append endpoint with the actual IC caller.
//! Only the bound source can append. There is no create/fund/upgrade loop here:
//! hosts provision destinations explicitly, then register their frozen capacity.
pub mod memory;
pub mod coordinator;
pub use coordinator::{Coordinator, Retention, Transfer, TransferStatus};
use crate::{block::{self, Block}, wire};
use cdk_rsx::Principal;
use cdk_rsx_common::{Error as StorageError, Result};
use cdk_rsx_store::{Access, ModuleRef, Scope, hylix::binding::{Memory as Binding, MemoryView}};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct Limits {
    /// Record count and exact payload-byte capacity; Store owns physical pages.
    pub max_records: u64, pub max_bytes: u64, pub max_payload_bytes: u32,
}
impl Limits {
    pub(crate) fn validate(self) -> Result<()> {
        if self.max_records == 0 || self.max_bytes == 0 || self.max_payload_bytes == 0
            || self.max_payload_bytes > 1_000_000 {
            return Err(StorageError::InvalidInput("invalid archive capacity"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub enum Error {
    Unauthorized, InvalidRange, PayloadTooLarge, RequestTooLarge,
    ParentMismatch(u64), ConflictingRetry(u64),
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct AppendRequest { pub chain: u8, pub start: u64, pub blocks: Vec<Block> }
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct Acknowledgement {
    pub source: Principal, pub chain: u8, pub start: u64, pub next: u64, pub accepted: u32,
    pub first_index: u64, pub chain_records: u64, pub total_records: u64, pub total_bytes: u64,
    pub last_hash: Option<block::Hash>, pub full: bool,
}
pub type AppendResponse = core::result::Result<Acknowledgement, Error>;
/// Archive acknowledgements include source/range/accounting and a 32-byte
/// accepted-prefix hash. Their budget belongs to this contract, independently
/// of Reactor's smaller delivery acknowledgement.
pub const ACK_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 1024, allocation: 32_768, nodes: 512, depth: 16,
};

pub struct Store { state: Binding<memory::Memory> }
pub struct View<'a, A: Access> { state: MemoryView<'a, A, memory::Memory> }
impl Store {
    pub fn bind(access: &impl Access, module: ModuleRef<memory::Memory>, source: Principal, limits: Limits)
        -> Result<Rc<Self>> {
        limits.validate()?;
        let state = memory::bind(module);
        {
            let view = state.view(access);
            let saved = view.read()?;
            if saved.source != source || saved.max_records != limits.max_records
                || saved.max_bytes != limits.max_bytes || saved.max_payload_bytes != limits.max_payload_bytes {
                return Err(StorageError::InvalidInput("archive configuration differs from saved contract"));
            }
        }
        Ok(Rc::new(Self { state }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View { state: self.state.view(access) }
    }
}
impl<A: Access> View<'_, A> {
    pub fn total_records(&self) -> Result<u64> { Ok(self.state.read()?.total_records) }
    pub fn total_bytes(&self) -> Result<u64> { Ok(self.state.read()?.total_bytes) }
    pub fn get_blocks(&self, requests: &[wire::TransactionRange], chain: u8) -> Result<wire::GetBlocksResponse> {
        let saved = self.state.read()?;
        let Some(state) = saved.chains.get(&chain) else { return Ok(Err(wire::ChainError::UnknownChain(chain))); };
        let next = state.first + state.blocks.len() as u64;
        let mut blocks = Vec::new();
        let mut bytes = 512;
        'requests: for request in requests {
            let Some(start) = request.start.try_to_u64() else { continue };
            let end = start.saturating_add(request.length.try_to_u64().unwrap_or(u64::MAX)).min(next);
            for id in start.max(state.first)..end {
                let block = state.blocks.get((id - state.first) as usize).expect("archive range is contiguous");
                let cost = block.payload.len() as u64 + 40 + crate::leb_size(block.payload.len() as u64) + crate::leb_size(id);
                if blocks.len() == 1000 || bytes + cost > 1_450_000 { break 'requests; }
                blocks.push(wire::ServiceBlock { id: id.into(), block: memory::load(&block) });
                bytes += cost;
            }
        }
        Ok(Ok(wire::GetBlocksResult { chain, log_length: next.into(), blocks, archived_blocks: vec![] }))
    }
}
impl View<'_, Scope<'_>> {
    pub fn append(&self, caller: Principal, request: AppendRequest) -> Result<AppendResponse> {
        // Validate the complete request, including any unaccepted suffix, before
        // storing anything. A retry must match every previously stored byte.
        let (first, overlap) = {
            let saved = self.state.read()?;
            if caller != saved.source { return Ok(Err(Error::Unauthorized)); }
            if request.blocks.is_empty() { return Ok(Err(Error::InvalidRange)); }
            if request.blocks.len() > 1000 { return Ok(Err(Error::RequestTooLarge)); }
            let end = request.start.checked_add(request.blocks.len() as u64);
            if end.is_none() { return Ok(Err(Error::InvalidRange)); }
            let state = saved.chains.get(&request.chain);
            let first = state.as_ref().map_or(request.start, |s| s.first);
            let next = state.as_ref().map_or(request.start, |s| s.first + s.blocks.len() as u64);
            if request.start < first || request.start > next { return Ok(Err(Error::InvalidRange)); }
            let overlap = (next - request.start).min(request.blocks.len() as u64) as usize;
            let mut parent = if request.start > first {
                Some(memory::load(&state.as_ref().unwrap().blocks.get((request.start - first - 1) as usize).unwrap()).hash())
            } else { None };
            let mut bytes = 1024u64;
            for (i, block) in request.blocks.iter().enumerate() {
                let id = request.start + i as u64;
                if block.payload.len() > saved.max_payload_bytes as usize { return Ok(Err(Error::PayloadTooLarge)); }
                bytes += block.payload.len() as u64 + 64 + crate::leb_size(block.payload.len() as u64);
                if bytes > 1_450_000 { return Ok(Err(Error::RequestTooLarge)); }
                if (id == 0 && block.phash.is_some()) || (id > 0 && block.phash.is_none())
                    || parent.is_some_and(|hash| block.phash != Some(hash)) {
                    return Ok(Err(Error::ParentMismatch(id)));
                }
                if i < overlap {
                    let previous = state.as_ref().unwrap().blocks.get((id - first) as usize).unwrap();
                    if memory::load(&previous) != *block { return Ok(Err(Error::ConflictingRetry(id))); }
                }
                parent = Some(block.hash());
            }
            (first, overlap)
        };
        let mut saved = self.state.write()?;
        if saved.chains.get(&request.chain).is_none() {
            saved.chains.insert(request.chain, memory::current::ChainState {
                first, blocks: cdk_rsx_common::hylix::Vec::new(),
            });
        }
        let mut accepted = overlap;
        for block in request.blocks.iter().skip(overlap) {
            if saved.total_records >= saved.max_records
                || block.payload.len() as u64 > saved.max_bytes - saved.total_bytes { break; }
            saved.total_records += 1;
            saved.total_bytes += block.payload.len() as u64;
            saved.chains.get_mut(&request.chain).expect("created archive chain").blocks.push(memory::save(block.clone()));
            accepted += 1;
        }
        let state = saved.chains.get(&request.chain).expect("created archive chain");
        let full = accepted < request.blocks.len() || saved.total_records == saved.max_records
            || saved.total_bytes == saved.max_bytes;
        Ok(Ok(Acknowledgement { source: saved.source, chain: request.chain, start: request.start,
            next: request.start + accepted as u64, accepted: accepted as u32,
            first_index: first, chain_records: state.blocks.len() as u64,
            total_records: saved.total_records, total_bytes: saved.total_bytes,
            last_hash: accepted.checked_sub(1).map(|i| request.blocks[i].hash()), full }))
    }
}

#[cfg(test)]
mod tests;
