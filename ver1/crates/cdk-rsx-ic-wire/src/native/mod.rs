//! Explicit resource admission for native Serde payloads in the same Postcard format.
//!
//! Types, IDs, deterministic serialization and domain rules are consumer-owned.
//! This does not implement `Wire` for arbitrary types or infer a finite schema.
//! Custom Serde implementations are trusted: allocations/work outside visited
//! values cannot be constrained here. See the runtime guide for budget semantics.
mod decode;
mod encode;

use crate::{Error, Limits, contract};
use alloc::vec::Vec;
use core::cell::Cell;
use serde::{Deserialize, Serialize};

struct Budget {
    nodes: Cell<usize>,
    heap: Cell<usize>,
    depth: usize,
    refused: Cell<bool>,
}
impl Budget {
    fn new(limits: Limits) -> Self {
        Self {
            nodes: Cell::new(limits.nodes),
            heap: Cell::new(limits.allocation.saturating_sub(limits.bytes)),
            depth: limits.depth,
            refused: Cell::new(limits.allocation < limits.bytes),
        }
    }
    #[cfg_attr(target_family = "wasm", inline(always))]
    fn enter(&self, depth: usize, size: usize) -> bool {
        self.enter_many(depth, size, 1)
    }
    #[cfg_attr(target_family = "wasm", inline(always))]
    fn enter_many(&self, depth: usize, size: usize, count: usize) -> bool {
        if self.refused.get() {
            return false;
        }
        let Some(nodes) = self.nodes.get().checked_sub(count) else {
            self.refused.set(true);
            return false;
        };
        if depth > self.depth || !self.bytes(size) {
            self.refused.set(true);
            return false;
        }
        self.nodes.set(nodes);
        true
    }
    #[cfg_attr(target_family = "wasm", inline(always))]
    fn bytes(&self, bytes: usize) -> bool {
        let Some(cost) = bytes.checked_mul(8) else {
            self.refused.set(true);
            return false;
        };
        let Some(heap) = self.heap.get().checked_sub(cost) else {
            self.refused.set(true);
            return false;
        };
        self.heap.set(heap);
        true
    }
    fn error(&self) -> Error {
        if self.refused.get() {
            Error::Limit
        } else {
            Error::Malformed
        }
    }
}

/// Measure one native payload with no output allocation; `bytes` excludes a frame.
pub fn encoded_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    let budget = Budget::new(limits);
    let size = postcard::experimental::serialized_size(&encode::Bounded {
        value,
        budget: &budget,
        depth: 1,
    })
    .map_err(|_| budget.error())?;
    if size > limits.bytes {
        return Err(Error::Limit);
    }
    Ok(size)
}

/// Encode an owned or borrowed native payload under explicit traversal allowances.
pub fn encode<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<Vec<u8>, Error> {
    encode_prefixed(value, limits, &[])
}

/// Encode once and lend the completed bytes to a synchronous consumer.
/// Small outputs use stack storage; larger outputs spill to ordinary owned storage.
/// The consumer is never called for a rejected or partially encoded value.
/// An owned input is dropped before consumption; pass a reference to retain it.
/// The temporary bytes cannot escape the callback, including inside a future.
///
/// ```compile_fail
/// let limits = ic_wire::Limits { bytes: 128, allocation: 128, nodes: 64, depth: 8 };
/// let escaped = ic_wire::native::with_encoded(&7u8, limits, |bytes| async move { bytes });
/// ```
pub fn with_encoded<T: Serialize, R>(
    value: T,
    limits: Limits,
    consume: impl FnOnce(&[u8]) -> R,
) -> Result<R, Error> {
    if limits.allocation < limits.bytes {
        return Err(Error::Limit);
    }
    let budget = Budget::new(limits);
    let failure = Cell::new(None);
    let mut output = InlineOutput {
        inline: [0; 128],
        len: 0,
        heap: Vec::new(),
        limit: limits.bytes,
        failure: &failure,
    };
    postcard::serialize_with_flavor(
        &encode::Bounded {
            value: &value,
            budget: &budget,
            depth: 1,
        },
        &mut output,
    )
    .map_err(|_| failure.get().unwrap_or_else(|| budget.error()))?;
    // Preserve owned reply destruction before any bytes are published.
    drop(value);
    Ok(consume(if output.heap.capacity() == 0 {
        &output.inline[..output.len]
    } else {
        &output.heap
    }))
}

struct InlineOutput<'a> {
    inline: [u8; 128],
    len: usize,
    heap: Vec<u8>,
    limit: usize,
    failure: &'a Cell<Option<Error>>,
}
impl postcard::ser_flavors::Flavor for &mut InlineOutput<'_> {
    type Output = ();
    fn try_push(&mut self, byte: u8) -> postcard::Result<()> {
        self.try_extend(&[byte])
    }
    fn try_extend(&mut self, bytes: &[u8]) -> postcard::Result<()> {
        let Some(needed) = self
            .len
            .checked_add(bytes.len())
            .filter(|n| *n <= self.limit)
        else {
            self.failure.set(Some(Error::Limit));
            return Err(postcard::Error::SerializeBufferFull);
        };
        if self.heap.capacity() == 0 && needed <= self.inline.len() {
            self.inline[self.len..needed].copy_from_slice(bytes);
        } else {
            let mut output = GrowingOutput {
                bytes: &mut self.heap,
                limit: self.limit,
                failure: self.failure,
            };
            if output.bytes.capacity() == 0 {
                // Continue the ordinary growth policy from the inline capacity.
                output.reserve(needed.max(self.inline.len() * 2).min(self.limit))?;
                output.bytes.extend_from_slice(&self.inline[..self.len]);
            }
            output.try_extend(bytes)?;
        }
        self.len = needed;
        Ok(())
    }
    fn finalize(self) -> postcard::Result<()> {
        Ok(())
    }
}
fn encode_prefixed<T: Serialize + ?Sized>(
    value: &T,
    limits: Limits,
    prefix: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    encode_prefixed_into(value, limits, prefix, &mut bytes)?;
    Ok(bytes)
}

/// Encode into reusable caller storage. Previous contents are cleared, including on error.
/// Capacity is retained on success and failure; output growth never requests more than the byte cap.
/// Retain a separate immutable frame when bytes must survive subsequent calls for retries.
pub fn encode_into<T: Serialize + ?Sized>(
    value: &T,
    limits: Limits,
    bytes: &mut Vec<u8>,
) -> Result<(), Error> {
    encode_prefixed_into(value, limits, &[], bytes)
}
// One serialization pass with fallible, byte-capped growth. The caller's buffer
// is borrowed so an error can clear it while retaining its allocated storage.
struct GrowingOutput<'a> {
    bytes: &'a mut Vec<u8>,
    limit: usize,
    failure: &'a Cell<Option<Error>>,
}
impl GrowingOutput<'_> {
    fn reserve(&mut self, additional: usize) -> postcard::Result<()> {
        let Some(needed) = self
            .bytes
            .len()
            .checked_add(additional)
            .filter(|n| *n <= self.limit)
        else {
            self.failure.set(Some(Error::Limit));
            return Err(postcard::Error::SerializeBufferFull);
        };
        if needed > self.bytes.capacity() {
            let target = needed
                .max(self.bytes.capacity().saturating_mul(2))
                .max(64)
                .min(self.limit);
            if self
                .bytes
                .try_reserve_exact(target - self.bytes.len())
                .is_err()
            {
                self.failure.set(Some(Error::Allocation));
                return Err(postcard::Error::SerializeBufferFull);
            }
        }
        Ok(())
    }
}
impl postcard::ser_flavors::Flavor for GrowingOutput<'_> {
    type Output = ();
    fn try_push(&mut self, byte: u8) -> postcard::Result<()> {
        self.reserve(1)?;
        self.bytes.push(byte);
        Ok(())
    }
    fn try_extend(&mut self, bytes: &[u8]) -> postcard::Result<()> {
        self.reserve(bytes.len())?;
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn finalize(self) -> postcard::Result<()> {
        Ok(())
    }
}
fn encode_prefixed_into<T: Serialize + ?Sized>(
    value: &T,
    limits: Limits,
    prefix: &[u8],
    bytes: &mut Vec<u8>,
) -> Result<(), Error> {
    bytes.clear();
    // Preserve framing admission before allocating or invoking user Serialize.
    let payload = payload_limits(limits, prefix.len())?;
    if payload.allocation < payload.bytes {
        return Err(Error::Limit);
    }
    let budget = Budget::new(limits);
    let failure = Cell::new(None);
    let result = (|| {
        let mut output = GrowingOutput {
            bytes,
            limit: limits.bytes,
            failure: &failure,
        };
        postcard::ser_flavors::Flavor::try_extend(&mut output, prefix)?;
        postcard::serialize_with_flavor(
            &encode::Bounded {
                value,
                budget: &budget,
                depth: 1,
            },
            output,
        )
    })();
    if result.is_err() {
        bytes.clear();
        return Err(failure.get().unwrap_or_else(|| budget.error()));
    }
    Ok(())
}

/// Encode a request into reusable storage; follows [`encode_into`] failure semantics.
pub fn encode_request_into<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
    bytes: &mut Vec<u8>,
) -> Result<(), Error> {
    encode_prefixed_into(value, limits, &contract::header(id, 0), bytes)
}

/// Encode a response into reusable storage; follows [`encode_into`] failure semantics.
pub fn encode_response_into<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
    bytes: &mut Vec<u8>,
) -> Result<(), Error> {
    encode_prefixed_into(value, limits, &contract::header(id, 1), bytes)
}

/// Decode a complete payload; allocation admission precedes visitor calls.
/// Borrowed bytes and strings may refer directly to the input for its lifetime.
/// Controlled producers own serialization; no reserialization pass is performed.
pub fn decode<'de, T: Deserialize<'de>>(bytes: &'de [u8], limits: Limits) -> Result<T, Error> {
    if bytes.len() > limits.bytes {
        return Err(Error::Limit);
    }
    let budget = Budget::new(limits);
    let mut input = postcard::Deserializer::from_bytes(bytes);
    let value = T::deserialize(decode::Bounded {
        inner: &mut input,
        budget: &budget,
        depth: 1,
    })
    .map_err(|_| budget.error())?;
    if !input.finalize().map_err(|_| Error::Malformed)?.is_empty() {
        return Err(Error::Trailing);
    }
    Ok(value)
}

/// Encode a complete request; `limits.bytes` includes the canonical frame header.
pub fn encode_request<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    encode_prefixed(value, limits, &contract::header(id, 0))
}
/// Encode a complete response, including borrowed response projections.
pub fn encode_response<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    encode_prefixed(value, limits, &contract::header(id, 1))
}
/// Measure a request or response frame; both directions have equal header length.
pub fn encoded_frame_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    encoded_len(value, payload_limits(limits, contract::HEADER)?)
        .map(|size| size + contract::HEADER)
}
/// Check request identity and direction before decoding its bounded native value.
pub fn decode_request<'de, T: Deserialize<'de>>(
    id: u64,
    bytes: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    decode_frame(id, 0, bytes, limits)
}
/// Check response identity and direction before decoding its bounded native value.
pub fn decode_response<'de, T: Deserialize<'de>>(
    id: u64,
    bytes: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    decode_frame(id, 1, bytes, limits)
}
fn decode_frame<'de, T: Deserialize<'de>>(
    id: u64,
    direction: u8,
    bytes: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    if bytes.len() > limits.bytes {
        return Err(Error::Limit);
    }
    let payload = contract::payload(id, direction, bytes)?;
    decode(payload, payload_limits(limits, contract::HEADER)?)
}

fn payload_limits(limits: Limits, prefix: usize) -> Result<Limits, Error> {
    Ok(Limits {
        bytes: limits.bytes.checked_sub(prefix).ok_or(Error::Limit)?,
        allocation: limits.allocation.checked_sub(prefix).ok_or(Error::Limit)?,
        ..limits
    })
}
