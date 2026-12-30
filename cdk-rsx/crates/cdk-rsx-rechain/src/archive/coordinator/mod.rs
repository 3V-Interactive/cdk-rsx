//! Off-dispatch transfer planning and acknowledgement-driven prefix release.
pub mod memory;
use super::{AppendRequest, AppendResponse, Limits};
use crate::wire;
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error as StorageError, Result};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retention {
    pub max_records: u64,
    pub settle_records: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnknownChain(u8),
    UnrecordedChain,
    InvalidRange,
    Capacity,
    Busy,
    NoPendingTransfer,
    WrongDestination,
    Rejected(super::Error),
    InvalidAcknowledgement,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub destination: Principal,
    /// Exact normal-method parameter tuple, persisted before the first send.
    pub bytes: Vec<u8>,
}
impl Transfer {
    pub const METHOD: &'static str = "append_blocks";
    /// Ordinary typed SDK endpoints accept this exact saved parameter tuple.
    /// Construct outside a Store frame and poll under the shared physical-call
    /// permit; the host decodes `response.wire::<AppendResponse>()` and finishes
    /// in a new frame. Call timeout never authorizes replacing these bytes.
    pub fn call(&self) -> cdk_rsx::call::Call<'static, '_> {
        cdk_rsx::call::Call::bounded_wait(self.destination, Self::METHOD)
            .with_raw_args(&self.bytes)
            .with_response_limits(super::ACK_LIMITS)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferStatus {
    Idle,
    NeedArchive,
    Prepared(Transfer),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub chain: u8,
    pub start: u64,
    pub count: u32,
    pub remaining: u64,
    pub full: bool,
}

pub struct Coordinator {
    state: Binding<memory::Memory>,
}
pub struct View<'a, A: Access> {
    state: MemoryView<'a, A, memory::Memory>,
}
impl Coordinator {
    pub fn bind(
        access: &impl Access,
        module: ModuleRef<memory::Memory>,
        source: Principal,
    ) -> Result<Rc<Self>> {
        let state = memory::bind(module);
        {
            let view = state.view(access);
            if view.read()?.source != source {
                return Err(StorageError::InvalidInput(
                    "archive coordinator belongs to a different source",
                ));
            }
        }
        Ok(Rc::new(Self { state }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            state: self.state.view(access),
        }
    }
}
impl<A: Access> View<'_, A> {
    /// Query-safe delivery debt; original transfer bytes require a write scope.
    pub fn has_pending(&self) -> Result<bool> {
        Ok(self.state.read()?.pending.as_ref().is_some())
    }
    /// Compose this query instead of the local-only Runtime query when archives
    /// are enabled. Pending/unacknowledged ranges remain served locally.
    ///
    /// Uses the history view's [read limits](crate::View::read_limits).
    /// Requests over the limit return `Ok(Err(wire::ChainError::ReadRejected(_)))`
    /// before scanning local history or building archive redirects.
    pub fn get_blocks<B: Access>(
        &self,
        history: crate::View<'_, B>,
        requests: &[wire::TransactionRange],
        selected: Option<u8>,
        context: &crate::ReadContext,
    ) -> Result<wire::GetBlocksResponse> {
        let mut response = match history.wire_get_blocks(requests, selected, context)? {
            Ok(response) => response,
            Err(error) => return Ok(Err(error)),
        };
        let saved = self.state.read()?;
        let mut count = 0;
        let mut bytes = 512u64;
        'requests: for request in requests {
            let Some(request_start) = request.start.try_to_u64() else {
                continue;
            };
            let request_end =
                request_start.saturating_add(request.length.try_to_u64().unwrap_or(u64::MAX));
            for range in saved.ranges.iter().filter(|r| r.chain == response.chain) {
                let start = request_start.max(range.start);
                let end = request_end.min(range.start + range.length);
                if end <= start {
                    continue;
                }
                let destination = saved
                    .destinations
                    .get(range.destination as usize)
                    .expect("saved archive destination")
                    .principal;
                let cost = 256
                    + destination.as_slice().len() as u64
                    + crate::leb_size(start)
                    + crate::leb_size(end - start);
                if count == 1000 || bytes + cost > 100_000 {
                    break 'requests;
                }
                bytes += cost;
                count += 1;
                // At most one descriptor per requested range preserves overlap
                // and order without introducing a protocol/fleet registry.
                response.archived_blocks.push(wire::ArchivedBlocks {
                    chain: response.chain,
                    args: vec![wire::TransactionRange {
                        start: start.into(),
                        length: (end - start).into(),
                    }],
                    callback: wire::GetBlocksFn::new(destination, "get_blocks".into()),
                });
            }
        }
        Ok(Ok(response))
    }
    pub fn chain_info<B: Access>(
        &self,
        history: crate::View<'_, B>,
        me: Principal,
        request: &wire::GetChainInfoArgs,
        selected: Option<u8>,
    ) -> Result<core::result::Result<wire::ChainInfo, wire::ChainError>> {
        let mut response = match history.wire_chain_info(me, request, selected)? {
            Ok(response) => response,
            Err(error) => return Ok(Err(error)),
        };
        let saved = self.state.read()?;
        response.chain.settings.archive_enabled = true;
        response.chain.settings.max_records_to_archive = saved.max_batch_records.into();
        for chain in &mut response.chains {
            chain.settings.archive_enabled = true;
            chain.settings.max_records_to_archive = saved.max_batch_records.into();
        }
        let mut found = request.from.is_none() || request.from == Some(me);
        let mut bytes = 512u64;
        for range in saved.ranges.iter().filter(|r| r.chain == response.chain.id) {
            let destination = saved
                .destinations
                .get(range.destination as usize)
                .expect("saved archive destination")
                .principal;
            if found {
                let cost = 128
                    + destination.as_slice().len() as u64
                    + crate::leb_size(range.start)
                    + crate::leb_size(range.start + range.length - 1);
                if response.archives.len() == 1000 || bytes + cost > 100_000 {
                    break;
                }
                response.archives.push(wire::ArchiveInfo {
                    canister_id: destination,
                    start: range.start.into(),
                    end: (range.start + range.length - 1).into(),
                });
                bytes += cost;
            }
            if request.from == Some(destination) {
                found = true;
            }
        }
        response.next_archive = response.archives.last().map(|a| a.canister_id);
        Ok(Ok(response))
    }
}
impl View<'_, Scope<'_>> {
    /// Exact saved originals belong to the internal transfer producer, never
    /// a query/read view. Lost or rejected calls reuse these bytes unchanged.
    /// ```compile_fail
    /// use cdk_rsx_rechain::archive::Coordinator;
    /// use cdk_rsx_store::ReadScope;
    /// fn query(coordinator: &Coordinator, scope: &ReadScope<'_>) {
    ///     let _ = coordinator.view(scope).pending();
    /// }
    /// ```
    pub fn pending(&self) -> Result<Option<Transfer>> {
        let saved = self.state.read()?;
        Ok(saved.pending.as_ref().map(|pending| Transfer {
            destination: saved
                .destinations
                .get(pending.destination as usize)
                .expect("saved archive destination")
                .principal,
            bytes: pending.request.as_slice().to_vec(),
        }))
    }

    /// Register an explicitly provisioned empty archive. The host must own and
    /// authenticate that archive; this does not create it or transfer cycles.
    /// Capacity stays frozen for that destination, including when it is empty.
    pub fn register(
        &self,
        destination: Principal,
        limits: Limits,
    ) -> Result<core::result::Result<(), Error>> {
        limits.validate()?;
        let mut saved = self.state.write()?;
        if let Some(existing) = saved
            .destinations
            .iter()
            .find(|d| d.principal == destination)
        {
            if existing.max_records != limits.max_records
                || existing.max_bytes != limits.max_bytes
                || existing.max_payload_bytes != limits.max_payload_bytes
            {
                return Ok(Err(Error::Capacity));
            }
            return Ok(Ok(()));
        }
        if saved.destinations.len() == saved.max_archives as usize {
            return Ok(Err(Error::Capacity));
        }
        saved.destinations.push(memory::current::Destination {
            principal: destination,
            max_records: limits.max_records,
            max_bytes: limits.max_bytes,
            max_payload_bytes: limits.max_payload_bytes,
            records: 0,
            bytes: 0,
            full: false,
        });
        Ok(Ok(()))
    }
    pub fn prepare_retention(
        &self,
        history: crate::View<'_, Scope<'_>>,
        chain: u8,
        policy: Retention,
    ) -> Result<core::result::Result<TransferStatus, Error>> {
        if policy.settle_records > policy.max_records {
            return Err(StorageError::InvalidInput("invalid archive retention"));
        }
        let Some(stats) = history.stats(chain)? else {
            return Ok(Err(Error::UnknownChain(chain)));
        };
        let end = if stats.local_records > policy.max_records {
            stats.next_index - policy.settle_records
        } else {
            stats.first_index
        };
        self.prepare_prefix(history, chain, end)
    }
    /// Freeze a target prefix, then prepare at most one bounded batch. Once a
    /// target is chosen, later batches finish it even below the trigger threshold.
    /// Storage-pressure/age/byte policy may choose an explicit end off dispatch.
    pub fn prepare_prefix(
        &self,
        history: crate::View<'_, Scope<'_>>,
        chain: u8,
        end: u64,
    ) -> Result<core::result::Result<TransferStatus, Error>> {
        if let Some(pending) = self.pending()? {
            if self.state.read()?.pending.as_ref().unwrap().chain != chain {
                return Ok(Err(Error::Busy));
            }
            return Ok(Ok(TransferStatus::Prepared(pending)));
        }
        let Some(stats) = history.stats(chain)? else {
            return Ok(Err(Error::UnknownChain(chain)));
        };
        if !stats.recorded {
            return Ok(Err(Error::UnrecordedChain));
        }
        if end < stats.first_index || end > stats.next_index {
            return Ok(Err(Error::InvalidRange));
        }
        let saved = self.state.read()?;
        let end = saved.targets.get(&chain).map_or(end, |target| *target);
        if end == stats.first_index {
            return Ok(Ok(TransferStatus::Idle));
        }
        let freeze_target = saved
            .targets
            .get(&chain)
            .is_none_or(|target| *target != end);
        drop(saved);
        if freeze_target {
            self.state.write()?.targets.insert(chain, end);
        }
        // Freeze before returning NeedArchive: provisioning can yield, while
        // new business blocks must not extend this cleanup's original target.
        let saved = self.state.read()?;
        let count = (end - stats.first_index).min(saved.max_batch_records as u64);
        let mut blocks = history
            .original_blocks(
                chain,
                &[crate::TransactionRange {
                    start: stats.first_index,
                    length: count,
                }],
            )?
            .map_err(|_| StorageError::Corrupt("archive source chain disappeared"))?
            .blocks;
        let Some(first) = blocks.first() else {
            return Ok(Ok(TransferStatus::NeedArchive));
        };
        // One contiguous prefix must start at the next local record. Spare
        // capacity for smaller records cannot help this transfer.
        let first_bytes = first.block.payload.len();
        let destination = saved
            .destinations
            .iter()
            .enumerate()
            .filter(|(index, d)| {
                !d.full
                    && d.records < d.max_records
                    && first_bytes <= d.max_payload_bytes as usize
                    && first_bytes as u64 <= d.max_bytes - d.bytes
                    && saved
                        .ranges
                        .iter()
                        .find(|range| range.chain == chain && range.destination == *index as u32)
                        .is_none_or(|range| range.start + range.length == stats.first_index)
            })
            .last();
        let Some((destination_index, destination)) = destination else {
            return Ok(Ok(TransferStatus::NeedArchive));
        };
        blocks.truncate(count.min(destination.max_records - destination.records) as usize);
        let mut bytes = destination.max_bytes - destination.bytes;
        let mut request_bytes = 1024u64;
        let mut accepted = 0;
        for block in &blocks {
            let cost =
                cdk_rsx_wire::encoded_len(&block.block, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
                    .map_err(|_| StorageError::Corrupt("archive source record cannot encode"))?
                    as u64;
            if block.block.payload.len() > destination.max_payload_bytes as usize
                || block.block.payload.len() as u64 > bytes
                || request_bytes + cost > 1_450_000
            {
                break;
            }
            bytes -= block.block.payload.len() as u64;
            request_bytes += cost;
            accepted += 1;
        }
        if accepted == 0 {
            return Ok(Ok(TransferStatus::NeedArchive));
        }
        blocks.truncate(accepted);
        let request = AppendRequest {
            chain,
            start: stats.first_index,
            blocks: blocks.into_iter().map(|b| b.block).collect(),
        };
        let bytes = cdk_rsx_wire::encode(&(request,), cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
            .map_err(|_| StorageError::InvalidInput("archive request exceeds Wire limits"))?;
        let principal = destination.principal;
        let prior = saved
            .ranges
            .iter()
            .find(|r| r.chain == chain && r.destination == destination_index as u32);
        let (first_index, chain_records) =
            prior.map_or((stats.first_index, 0), |range| (range.start, range.length));
        // A destination may own only one contiguous range for a given chain.
        if first_index + chain_records != stats.first_index {
            return Ok(Err(Error::InvalidRange));
        }
        drop(saved);
        let mut saved = self.state.write()?;
        saved.pending = memory::current::PendingSlot::Pending(memory::current::Pending {
            destination: destination_index as u32,
            chain,
            start: stats.first_index,
            count: accepted as u32,
            first_index,
            chain_records,
            request: memory::request(bytes.clone()),
        });
        Ok(Ok(TransferStatus::Prepared(Transfer {
            destination: principal,
            bytes,
        })))
    }
    /// A lost/rejected/invalid reply leaves the exact pending request and all
    /// local records intact. Only a validated accepted prefix releases storage.
    pub fn finish(
        &self,
        history: crate::View<'_, Scope<'_>>,
        destination: Principal,
        response: AppendResponse,
    ) -> Result<core::result::Result<Moved, Error>> {
        let saved = self.state.read()?;
        let Some(pending) = saved.pending.as_ref() else {
            return Ok(Err(Error::NoPendingTransfer));
        };
        let entry = saved
            .destinations
            .get(pending.destination as usize)
            .expect("saved archive destination");
        if entry.principal != destination {
            return Ok(Err(Error::WrongDestination));
        }
        let ack = match response {
            Ok(ack) => ack,
            Err(error) => return Ok(Err(Error::Rejected(error))),
        };
        let (request,): (AppendRequest,) = cdk_rsx_wire::decode(
            pending.request.as_slice(),
            cdk_rsx_reactor::wire::PAYLOAD_LIMITS,
        )
        .map_err(|_| StorageError::Corrupt("saved archive request cannot decode"))?;
        let count = ack.accepted as usize;
        let accepted_bytes = request
            .blocks
            .iter()
            .take(count)
            .map(|block| block.payload.len() as u64)
            .sum::<u64>();
        let last_hash = count
            .checked_sub(1)
            .and_then(|i| request.blocks.get(i))
            .map(|block| block.hash());
        if ack.source != saved.source
            || ack.chain != pending.chain
            || ack.start != pending.start
            || ack.accepted > pending.count
            || ack.next != pending.start + ack.accepted as u64
            || ack.first_index != pending.first_index
            || ack.chain_records != pending.chain_records + ack.accepted as u64
            || ack.total_records != entry.records + ack.accepted as u64
            || ack.total_records > entry.max_records
            || ack.total_bytes != entry.bytes + accepted_bytes
            || ack.total_bytes > entry.max_bytes
            || ack.last_hash != last_hash
            || (ack.accepted == 0 && !ack.full)
        {
            return Ok(Err(Error::InvalidAcknowledgement));
        }
        let chain = pending.chain;
        let start = pending.start;
        let destination_index = pending.destination;
        let first_index = pending.first_index;
        let target = *saved.targets.get(&chain).expect("saved archive target");
        drop(saved);
        crate::abort_on_commit_error((|| -> Result<()> {
            history.release_archived_prefix(chain, start, ack.accepted as u64, ack.last_hash)?;
            let mut saved = self.state.write()?;
            {
                let entry = saved
                    .destinations
                    .get_mut(destination_index as usize)
                    .expect("saved archive destination");
                entry.records = ack.total_records;
                entry.bytes = ack.total_bytes;
                entry.full |= ack.full;
            }
            if ack.accepted > 0 {
                let range_index = saved
                    .ranges
                    .iter()
                    .position(|r| r.chain == chain && r.destination == destination_index);
                if let Some(index) = range_index {
                    let range = saved.ranges.get_mut(index).expect("saved archive range");
                    range.length += ack.accepted as u64;
                } else {
                    saved.ranges.push(memory::current::Range {
                        destination: destination_index,
                        chain,
                        start: first_index,
                        length: ack.accepted as u64,
                    });
                }
            }
            saved.pending = memory::current::PendingSlot::Empty;
            if ack.next >= target {
                saved.targets.remove(&chain);
            }
            Ok(())
        })());
        Ok(Ok(Moved {
            chain,
            start,
            count: ack.accepted,
            remaining: target.saturating_sub(ack.next),
            full: ack.full,
        }))
    }
}
