//! Source-bound block replay, independent of dispatch and transport ownership.
//!
//! A host begins a poll in a write frame, executes its owned read requests with
//! its shared Reactor callback permits, drains every launched request, then
//! applies the poll in one fresh write frame. No Store view crosses an await.
//! Hosts own polling deadlines; constructing a Reader creates no timer or work.
pub mod memory;
use crate::{block::{self, Block}, wire};
use cdk_rsx::Principal;
use cdk_rsx_common::{Error as StorageError, Result};
use cdk_rsx_store::{Access, ModuleRef, Scope, hylix::binding::{Memory as Binding, MemoryView}};
use std::{collections::{BTreeMap, VecDeque}, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start { At(u64), Last }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_blocks: u32,
    pub max_requests: u32,
    pub max_redirect_depth: u8,
}
impl Default for Limits {
    fn default() -> Self { Self { max_blocks: 1000, max_requests: 16, max_redirect_depth: 8 } }
}
impl Limits {
    fn validate(self) -> Result<()> {
        if self.max_blocks == 0 || self.max_blocks > 1000 || self.max_requests == 0
            || self.max_requests > 64 || self.max_redirect_depth > 8 {
            return Err(StorageError::InvalidInput("invalid Reader limits"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnknownChain(u8), WrongChain, InvalidRange, InvalidCallback,
    RedirectDepth, ResponseTooLarge, ConflictingBlock(u64),
    ParentMismatch(u64), InvalidPayload { id: u64, reason: String },
    StalePoll, OutstandingRequests, FailedRequest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub source: Principal, pub chain: u8, pub initialized: bool,
    pub next: u64, pub hash: Option<block::Hash>,
}
/// An application commits only a leading prefix, including when it reports an
/// application error. An acknowledgement beyond the supplied batch traps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadResult<E> { Ok(u32), Err { accepted: u32, error: E } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied<E> {
    pub first: u64, pub supplied: u32, pub accepted: u32, pub next: u64,
    pub error: Option<E>,
}

pub struct Reader {
    state: Binding<memory::Memory>, source: Principal,
    limits: Limits, identity: Rc<()>,
}
pub struct View<'a, A: Access> {
    owner: &'a Reader, state: MemoryView<'a, A, memory::Memory>,
}
impl Reader {
    pub fn bind(access: &impl Access, module: ModuleRef<memory::Memory>,
        source: Principal, chain: u8, limits: Limits) -> Result<Rc<Self>> {
        limits.validate()?;
        let state = memory::bind(module);
        {
            let view = state.view(access);
            let saved = view.read()?;
            if saved.source != source || saved.chain != chain {
                return Err(StorageError::InvalidInput("Reader belongs to a different source or chain"));
            }
        }
        Ok(Rc::new(Self { state, source, limits, identity: Rc::new(()) }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View { owner: self, state: self.state.view(access) }
    }
}
impl<A: Access> View<'_, A> {
    pub fn cursor(&self) -> Result<Cursor> {
        let saved = self.state.read()?;
        Ok(Cursor { source: saved.source, chain: saved.chain,
            initialized: saved.initialized, next: saved.next,
            hash: saved.has_hash.then_some(saved.hash) })
    }
}

/// An owned transport plan, usable after leaving the Store frame. Its private
/// token ties the response to the exact endpoint and requested interval.
#[derive(Clone, Debug)]
pub struct Request {
    poll: Rc<()>, token: u32, callback: wire::GetBlocksFn, range: crate::TransactionRange,
    chain: u8, depth: u8, probe: bool,
}
impl Request {
    pub fn callback(&self) -> &wire::GetBlocksFn { &self.callback }
    pub fn chain(&self) -> u8 { self.chain }
    pub fn range(&self) -> crate::TransactionRange { self.range }
    pub fn args(&self) -> (Vec<wire::TransactionRange>, Option<u8>) {
        (vec![wire::TransactionRange { start: self.range.start.into(), length: self.range.length.into() }], Some(self.chain))
    }
}
/// Transient bounded response assembly. A discarded poll never changes the
/// replay cursor. Rebinding/restarting simply rediscovers archive redirects.
pub struct Poll {
    owner: Rc<()>, requests: Rc<()>, original: Cursor, generation: u64, limits: Limits,
    first: u64, end: u64, queue: VecDeque<Request>, in_flight: BTreeMap<u32, Request>,
    seen: Vec<Request>, issued: u32, blocks: BTreeMap<u64, Block>, bytes: u64,
    failure: Option<Error>, initialized: bool,
}
impl Poll {
    fn enqueue(&mut self, callback: wire::GetBlocksFn, start: u64, length: u64,
        depth: u8, probe: bool) -> core::result::Result<(), Error> {
        if callback.method.is_empty() || callback.method.len() > 128 { return Err(Error::InvalidCallback); }
        if depth > self.limits.max_redirect_depth { return Err(Error::RedirectDepth); }
        if !probe && length == 0 { return Ok(()); }
        if self.seen.iter().any(|r| r.callback.principal == callback.principal
            && r.callback.method == callback.method && r.range.start == start && r.range.length == length) {
            return Ok(());
        }
        // Unrequested suffixes are rediscovered from the source on the next
        // poll. Bound plan storage as well as physical requests.
        if self.seen.len() >= self.limits.max_requests as usize { return Ok(()); }
        let request = Request { poll: self.requests.clone(), token: self.seen.len() as u32, callback,
            range: crate::TransactionRange { start, length }, chain: self.original.chain, depth, probe };
        self.seen.push(request.clone());
        self.queue.push_back(request);
        Ok(())
    }
    pub fn next_request(&mut self) -> Option<Request> {
        if self.failure.is_some() || self.issued == self.limits.max_requests { return None; }
        let request = self.queue.pop_front()?;
        self.issued += 1;
        self.in_flight.insert(request.token, request.clone());
        Some(request)
    }
    pub fn outstanding_requests(&self) -> usize { self.in_flight.len() }
    /// Record a transport failure after its physical call has completed. Other
    /// launched requests still have to be drained before applying this poll.
    pub fn fail(&mut self, request: Request) -> core::result::Result<(), Error> {
        if !Rc::ptr_eq(&request.poll, &self.requests) { return Err(Error::InvalidRange); }
        let Some(request) = self.in_flight.remove(&request.token) else { return Err(Error::InvalidRange); };
        // A failed archive read creates a gap, while an earlier verified prefix
        // can still make progress. A failed source poll has no valid cycle.
        if request.depth == 0 { self.failure.get_or_insert(Error::FailedRequest); }
        Ok(())
    }
    pub fn accept(&mut self, request: Request, response: wire::GetBlocksResponse)
        -> core::result::Result<(), Error> {
        if !Rc::ptr_eq(&request.poll, &self.requests) { return Err(Error::InvalidRange); }
        let Some(expected) = self.in_flight.remove(&request.token) else { return Err(Error::InvalidRange); };
        // Always remove the physical request, even when a different response
        // already failed. This lets the host drain every callback permit.
        if self.failure.is_some() { return Ok(()); }
        let result = self.accept_response(expected, response);
        if let Err(error) = &result { self.failure = Some(error.clone()); }
        result
    }
    fn accept_response(&mut self, request: Request, response: wire::GetBlocksResponse)
        -> core::result::Result<(), Error> {
        let result = response.map_err(|wire::ChainError::UnknownChain(id)| Error::UnknownChain(id))?;
        if result.chain != self.original.chain { return Err(Error::WrongChain); }
        let log_length = result.log_length.try_to_u64().ok_or(Error::InvalidRange)?;
        if request.probe {
            if !result.blocks.is_empty() || !result.archived_blocks.is_empty() { return Err(Error::InvalidRange); }
            self.first = log_length.saturating_sub(1);
            self.end = self.first.saturating_add(self.limits.max_blocks as u64);
            self.initialized = true;
            return self.enqueue(request.callback, self.first, self.end - self.first, 0, false);
        }
        if result.blocks.len() > 1000 || result.archived_blocks.len() > 1000 { return Err(Error::ResponseTooLarge); }
        let end = request.range.start.saturating_add(request.range.length);
        for item in result.blocks {
            let id = item.id.try_to_u64().ok_or(Error::InvalidRange)?;
            if id < request.range.start || id >= end || id >= log_length { return Err(Error::InvalidRange); }
            if item.block.payload.len() > 1_000_000 { return Err(Error::ResponseTooLarge); }
            if let Some(previous) = self.blocks.get(&id) {
                if previous != &item.block { return Err(Error::ConflictingBlock(id)); }
            } else {
                self.bytes += item.block.payload.len() as u64 + 64;
                if self.bytes > 1_450_000 { return Err(Error::ResponseTooLarge); }
                self.blocks.insert(id, item.block);
            }
        }
        let mut redirects = Vec::new();
        let mut ranges = 0;
        for archive in result.archived_blocks {
            if archive.chain != self.original.chain { return Err(Error::WrongChain); }
            ranges += archive.args.len();
            if ranges > 1000 { return Err(Error::ResponseTooLarge); }
            for range in archive.args {
                let start = range.start.try_to_u64().ok_or(Error::InvalidRange)?.max(request.range.start);
                let length = range.length.try_to_u64().unwrap_or(u64::MAX);
                let advertised_start = range.start.try_to_u64().ok_or(Error::InvalidRange)?;
                let last = advertised_start.saturating_add(length).min(end);
                if last > start { redirects.push((start, last - start, archive.callback.clone())); }
            }
        }
        redirects.sort_by_key(|r| (r.0, r.1));
        for (start, length, callback) in redirects {
            self.enqueue(callback, start, length, request.depth + 1, false)?;
        }
        Ok(())
    }
}
impl View<'_, Scope<'_>> {
    pub fn begin(&self) -> Result<Poll> {
        let original = self.cursor()?;
        let generation = {
            let mut saved = self.state.write()?;
            saved.generation = saved.generation.checked_add(1).ok_or(StorageError::Overflow)?;
            saved.generation
        };
        let mut poll = Poll { owner: self.owner.identity.clone(), requests: Rc::new(()), original, generation,
            limits: self.owner.limits, first: original.next,
            end: original.next.saturating_add(self.owner.limits.max_blocks as u64),
            queue: VecDeque::new(), in_flight: BTreeMap::new(), seen: Vec::new(),
            issued: 0, blocks: BTreeMap::new(), bytes: 0, failure: None,
            initialized: original.initialized };
        poll.enqueue(wire::GetBlocksFn::new(self.owner.source, "get_blocks".into()),
            original.next, if original.initialized { poll.end - original.next } else { 0 },
            0, !original.initialized).expect("Reader binding and limits validated");
        Ok(poll)
    }
    pub fn apply<T: serde::de::DeserializeOwned, E>(&self, poll: Poll,
        on_read: impl FnOnce(&[T], u64) -> ReadResult<E>) -> Result<core::result::Result<Applied<E>, Error>> {
        if !Rc::ptr_eq(&poll.owner, &self.owner.identity) { return Ok(Err(Error::StalePoll)); }
        if !poll.in_flight.is_empty() { return Ok(Err(Error::OutstandingRequests)); }
        if let Some(error) = poll.failure { return Ok(Err(error)); }
        if !poll.queue.is_empty() && poll.issued < poll.limits.max_requests { return Ok(Err(Error::OutstandingRequests)); }
        if !poll.initialized { return Ok(Err(Error::OutstandingRequests)); }
        {
            let saved = self.state.read()?;
            if saved.generation != poll.generation || self.cursor()? != poll.original { return Ok(Err(Error::StalePoll)); }
        }
        let mut next = poll.first;
        let mut parent = poll.original.hash;
        let mut verified = Vec::new();
        for (id, block) in poll.blocks {
            if id != next { break; }
            if (id == 0 && block.phash.is_some())
                || (id > 0 && (block.phash.is_none() || parent.is_some_and(|hash| block.phash != Some(hash)))) {
                return Ok(Err(Error::ParentMismatch(id)));
            }
            let hash = block.hash();
            verified.push((id, block.payload, hash));
            parent = Some(hash);
            next = next.checked_add(1).ok_or(StorageError::Overflow)?;
        }
        // Complete structural validation and decode before the application can
        // change anything. A malformed suffix cannot commit a leading prefix.
        let mut actions = Vec::with_capacity(verified.len());
        for (id, payload, _) in &verified {
            match block::decode::<T>(payload) {
                Ok(action) => actions.push(action),
                Err(reason) => return Ok(Err(Error::InvalidPayload { id: *id, reason })),
            }
        }
        let (accepted, error) = if actions.is_empty() { (0, None) } else {
            match on_read(&actions, poll.first) {
                ReadResult::Ok(accepted) => (accepted, None),
                ReadResult::Err { accepted, error } => (accepted, Some(error)),
            }
        };
        if accepted as usize > actions.len() { cdk_rsx::trap("Reader acknowledgement exceeds supplied actions"); }
        let next = poll.first + accepted as u64;
        crate::abort_on_commit_error((|| -> Result<()> {
            let mut saved = self.state.write()?;
            saved.initialized = true;
            saved.next = next;
            if accepted > 0 {
                saved.has_hash = true;
                saved.hash = verified[accepted as usize - 1].2;
            }
            // Consuming the generation also rejects a cloned/cross-message
            // continuation even when the application deferred the whole batch.
            saved.generation = saved.generation.checked_add(1).ok_or(StorageError::Overflow)?;
            Ok(())
        })());
        Ok(Ok(Applied { first: poll.first, supplied: actions.len() as u32,
            accepted, next, error }))
    }
}

#[cfg(test)]
mod tests;
