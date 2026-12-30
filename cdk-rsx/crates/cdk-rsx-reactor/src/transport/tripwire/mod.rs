//! Compiled peer framing with packed descriptor rows and lazy payload subranges.
//! Row bytes are a distinct frozen contract, not a nested Wire body.
use super::{
    IntoBytes, PayloadBytes, SavedOrigin, SharedBatch, SharedFrame, SharedOutcome, SharedPayload,
};
use crate::wire::{Acknowledgement, Batch, Frame, Outcome, Payload, Prefix, Priority, Rejection};
use crate::{Error as CommonError, Result};
use cdk_rsx::{
    Principal,
    tripwire::{BytesView, Error, Source},
};
use cdk_rsx_collections::nyxus::{Rc, SharedBytesBuilder, SharedText};
const MAX: usize = 2_000_000;
mod envelope;
use envelope::Encoded;
pub use envelope::{EnvelopePacket, EnvelopePacketArgs, MAX_ENVELOPE_BYTES, encode_envelope};
mod receive;
mod rows;
#[cfg(test)]
use receive::validate_row_fields;
use receive::{RowsIter, ValidatedRows};
use rows::*;
const ROW_SCRATCH_BYTES: usize = 1824;
// The shared owner has two native words of header. Keep an ordinary chunk's
// complete allocation within one 64 KiB page; a larger frame owns its own chunk.
const CHUNK_BYTES: usize = 64 * 1024 - 2 * size_of::<usize>();

#[cdk_rsx::tripwire::message]
pub struct BatchPacket {
    version: u32,
    segment_count: u8,
    frame_count: u32,
    integer_widths: u8,
    segments: Bytes<27>,
    frames: Bytes<2000000>,
    data: Bytes<2000000>,
}
#[cdk_rsx::tripwire::message]
pub struct AckPacket {
    kind: u8,
    prefixes: Bytes<27>,
}
#[cdk_rsx::tripwire::message]
pub struct TurnPacket {}
#[cdk_rsx::tripwire::message]
pub struct TurnReply {
    ready: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ByteRef<'a> {
    Slice(&'a [u8]),
    Lazy(BytesView<'a, MAX>),
}
impl ByteRef<'_> {
    pub fn len(&self) -> usize {
        match self {
            Self::Slice(v) => v.len(),
            Self::Lazy(v) => v.len(),
        }
    }
    pub fn shared(self) -> PayloadBytes {
        match self {
            Self::Slice(bytes) => PayloadBytes::copy_from_slice(bytes),
            Self::Lazy(view) => PayloadBytes::from_reader(view.len(), |destination| {
                Source::copy_range_uninit(&view, 0, destination).expect("validated peer bytes")
            }),
        }
    }
    fn append(self, chunk: &mut SharedBytesBuilder) -> PayloadBytes {
        match self {
            Self::Slice(bytes) => chunk.append_copy(bytes),
            Self::Lazy(view) => chunk.append_from_reader(view.len(), |destination| {
                Source::copy_range_uninit(&view, 0, destination).expect("validated peer bytes")
            }),
        }
        .expect("admitted peer frame fits retained chunk")
    }
}
impl IntoBytes for ByteRef<'_> {
    fn into_bytes(self) -> PayloadBytes {
        self.shared()
    }
}

/// One synchronous receive's append-only retained storage. Capacity is planned
/// from validated descriptor lengths, but source bytes enter only after each
/// frame's ordinary admission check. Emitted spans pin their chunk through the
/// owning queue entry; the unused tail never contains an unaccepted payload.
pub(super) struct RetainedPacket {
    chunk: Option<SharedBytesBuilder>,
}
impl RetainedPacket {
    pub fn new() -> Self {
        Self { chunk: None }
    }
    pub fn frame(
        &mut self,
        frame: FrameRef<'_>,
        wire_bytes: u64,
        remaining_bytes: usize,
    ) -> Result<SharedFrame> {
        let frame_bytes = wire_bytes as usize - 512;
        if self
            .chunk
            .as_ref()
            .is_none_or(|chunk| chunk.capacity() > CHUNK_BYTES || chunk.remaining() < frame_bytes)
        {
            let capacity = remaining_bytes.min(CHUNK_BYTES).max(frame_bytes);
            self.chunk = Some(SharedBytesBuilder::new(capacity));
        }
        let chunk = self.chunk.as_mut().expect("retained peer chunk");
        let text = |bytes| {
            SharedText::from_utf8(bytes)
                .map_err(|_| CommonError::Codec("invalid Tripwire route UTF-8"))
        };
        let payload = match frame.payload {
            PayloadRef::Request {
                origin,
                id,
                route,
                body,
                expires_at,
            } => SharedPayload::Request {
                origin: Rc::new(SavedOrigin {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: origin.operation.append(chunk),
                }),
                id,
                route: text(route.append(chunk))?,
                body: body.append(chunk),
                expires_at: expires_at.into(),
            },
            PayloadRef::Response { id, route, outcome } => SharedPayload::Response {
                id,
                route: text(route.append(chunk))?,
                outcome: match outcome {
                    OutcomeRef::Reply(body) => SharedOutcome::Reply(body.append(chunk)),
                    OutcomeRef::Expired => SharedOutcome::Expired,
                },
            },
            PayloadRef::Notify {
                origin,
                route,
                body,
            } => SharedPayload::Notify {
                origin: Rc::new(SavedOrigin {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: origin.operation.append(chunk),
                }),
                route: text(route.append(chunk))?,
                body: body.append(chunk),
            },
            PayloadRef::Event { id, body } => SharedPayload::Event {
                id,
                body: body.append(chunk),
            },
        };
        Ok(SharedFrame {
            sequence: frame.sequence,
            required_reader: frame.required_reader,
            wire_bytes,
            payload,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct OriginRef<'a> {
    pub caller: Principal,
    pub issuer: Principal,
    pub operation: ByteRef<'a>,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum OutcomeRef<'a> {
    Reply(ByteRef<'a>),
    Expired,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum PayloadRef<'a> {
    Request {
        origin: OriginRef<'a>,
        id: u64,
        route: ByteRef<'a>,
        body: ByteRef<'a>,
        expires_at: Option<u64>,
    },
    Response {
        id: u64,
        route: ByteRef<'a>,
        outcome: OutcomeRef<'a>,
    },
    Notify {
        origin: OriginRef<'a>,
        route: ByteRef<'a>,
        body: ByteRef<'a>,
    },
    Event {
        id: u64,
        body: ByteRef<'a>,
    },
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameRef<'a> {
    pub sequence: u64,
    pub required_reader: u32,
    pub payload: PayloadRef<'a>,
}
impl FrameRef<'_> {
    pub fn wire_bound(&self) -> u64 {
        let size = match self.payload {
            PayloadRef::Request {
                origin,
                route,
                body,
                ..
            }
            | PayloadRef::Notify {
                origin,
                route,
                body,
            } => origin.operation.len() + route.len() + body.len(),
            PayloadRef::Response { route, outcome, .. } => {
                route.len()
                    + match outcome {
                        OutcomeRef::Reply(v) => v.len(),
                        OutcomeRef::Expired => 0,
                    }
            }
            PayloadRef::Event { body, .. } => body.len(),
        };
        512 + size as u64
    }
}
#[derive(Debug)]
pub(crate) struct SegmentRef<'a> {
    pub priority: Priority,
    pub frames: FrameList<'a>,
}
#[derive(Debug)]
pub(crate) enum FrameList<'a> {
    Packed(ValidatedRows<'a>),
    Native(&'a [Frame]),
}
impl<'a> FrameList<'a> {
    pub fn len(&self) -> usize {
        match self {
            Self::Packed(rows) => rows.len(),
            Self::Native(frames) => frames.len(),
        }
    }
    pub fn wire_bound(&self) -> u64 {
        match self {
            Self::Packed(rows) => rows.wire_bound(),
            Self::Native(frames) => frames.iter().fold(0u64, |bytes, frame| {
                bytes.saturating_add(frame.wire_bound())
            }),
        }
    }
    pub fn last_sequence(&self) -> Option<u64> {
        match self {
            Self::Packed(rows) => rows.last_sequence(),
            Self::Native(frames) => frames.last().map(|frame| frame.sequence),
        }
    }
}
pub(crate) enum FrameListIter<'a> {
    Packed(RowsIter<'a>),
    Native(std::slice::Iter<'a, Frame>),
}
impl<'a> Iterator for FrameListIter<'a> {
    type Item = FrameRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Packed(rows) => rows.next(),
            Self::Native(frames) => frames.next().map(FrameRef::from),
        }
    }
}
impl<'a> IntoIterator for FrameList<'a> {
    type Item = FrameRef<'a>;
    type IntoIter = FrameListIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Packed(rows) => FrameListIter::Packed(rows.into_iter()),
            Self::Native(frames) => FrameListIter::Native(frames.iter()),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Pending<'a> {
    segments: u8,
    layout: Layout,
    count: u32,
    table: BytesView<'a, 27>,
    rows: BytesView<'a, MAX>,
    data: BytesView<'a, MAX>,
}
#[derive(Debug)]
pub struct BatchRef<'a> {
    pub(crate) version: u32,
    segment_count: usize,
    pub(crate) segments: Vec<SegmentRef<'a>>,
    pending: Option<Pending<'a>>,
    envelope: Option<Encoded<'a>>,
}
impl<'a> BatchRef<'a> {
    pub fn from_packet(packet: BatchPacket<'a>) -> std::result::Result<Self, Error> {
        Ok(Self {
            version: packet.version(),
            segment_count: usize::from(packet.segment_count()),
            segments: Vec::new(),
            envelope: None,
            pending: Some(Pending {
                layout: Layout::from_byte(packet.integer_widths()).ok_or(Error::Bounds)?,
                segments: packet.segment_count(),
                count: packet.frame_count(),
                table: packet.segments()?,
                rows: packet.frames()?,
                data: packet.data()?,
            }),
        })
    }
    pub(crate) fn segment_count(&self) -> usize {
        self.segment_count
    }
}
fn priority(tag: u8) -> Option<Priority> {
    match tag {
        0 => Some(Priority::Control),
        1 => Some(Priority::Interactive),
        2 => Some(Priority::Maintenance),
        _ => None,
    }
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn fixed_len(kind: u8, layout: Layout) -> Option<usize> {
    Some(layout.prefix(kind) + rows::length(kind)?)
}

fn put_span(header: &mut [u8], at: usize, start: usize, length: usize) {
    header[at..at + 4].copy_from_slice(&(start as u32).to_le_bytes());
    header[at + 4..at + 8].copy_from_slice(&(length as u32).to_le_bytes());
}
fn payload_len(frame: &SharedFrame) -> usize {
    match &frame.payload {
        SharedPayload::Request {
            origin,
            route,
            body,
            ..
        }
        | SharedPayload::Notify {
            origin,
            route,
            body,
        } => origin.operation.len() + route.len() + body.len(),
        SharedPayload::Response { route, outcome, .. } => {
            route.len()
                + match outcome {
                    SharedOutcome::Reply(body) => body.len(),
                    SharedOutcome::Expired => 0,
                }
        }
        SharedPayload::Event { body, .. } => body.len(),
    }
}
fn row_tag_id(frame: &SharedFrame) -> (u8, u64) {
    match &frame.payload {
        SharedPayload::Request { id, .. } => (0, *id),
        SharedPayload::Response {
            id,
            outcome: SharedOutcome::Reply(_),
            ..
        } => (1, *id),
        SharedPayload::Response {
            id,
            outcome: SharedOutcome::Expired,
            ..
        } => (2, *id),
        SharedPayload::Notify { .. } => (3, 0),
        SharedPayload::Event { id, .. } => (4, *id),
    }
}
fn row_tail_len(frame: &SharedFrame, kind: u8) -> usize {
    let tails = match &frame.payload {
        SharedPayload::Request { origin, .. } | SharedPayload::Notify { origin, .. } => {
            origin.caller.as_slice().len() + origin.issuer.as_slice().len()
        }
        _ => 0,
    };
    rows::length(kind).expect("compiled peer row kind") + tails
}
fn row_len(frame: &SharedFrame, layout: Layout) -> usize {
    let (kind, _) = row_tag_id(frame);
    layout.prefix(kind) + row_tail_len(frame, kind)
}
fn append_field(data: &mut [u8], next: &mut usize, bytes: &[u8]) -> u32 {
    let end = *next + bytes.len();
    data[*next..end].copy_from_slice(bytes);
    *next = end;
    end as u32
}
fn put_principal_tails(row: &mut [u8], fixed: usize, caller: Principal, issuer: Principal) {
    let caller = caller.as_slice();
    let issuer = issuer.as_slice();
    let caller_end = fixed + caller.len();
    row[fixed..caller_end].copy_from_slice(caller);
    row[caller_end..caller_end + issuer.len()].copy_from_slice(issuer);
}
fn encode_row(
    frame: &SharedFrame,
    row: &mut [u8],
    data: &mut [u8],
    next: &mut usize,
    layout: Layout,
) {
    let (kind, id) = row_tag_id(frame);
    layout.write(row, frame.sequence, frame.required_reader, kind, id);
    let prefix = layout.prefix(kind);
    let fixed = fixed_len(kind, layout).expect("compiled peer row kind");
    match &frame.payload {
        SharedPayload::Request {
            origin,
            route,
            body,
            expires_at,
            ..
        } => {
            let operation_end = append_field(data, next, &origin.operation);
            let route_end = append_field(data, next, route.as_bytes());
            let body_end = append_field(data, next, body);
            RequestRowArgs {
                has_expiry: expires_at.as_ref().is_some(),
                expires_at: expires_at.as_ref().copied().unwrap_or(0),
                caller_length: origin.caller.as_slice().len() as u8,
                issuer_length: origin.issuer.as_slice().len() as u8,
                operation_end,
                route_end,
                body_end,
            }
            .encode_into(&mut row[prefix..fixed])
            .expect("compiled request row");
            put_principal_tails(row, fixed, origin.caller, origin.issuer);
        }
        SharedPayload::Response {
            route,
            outcome: SharedOutcome::Reply(body),
            ..
        } => {
            let route_end = append_field(data, next, route.as_bytes());
            let body_end = append_field(data, next, body);
            ReplyRowArgs {
                route_end,
                body_end,
            }
            .encode_into(&mut row[prefix..fixed])
            .expect("compiled reply row");
        }
        SharedPayload::Response {
            route,
            outcome: SharedOutcome::Expired,
            ..
        } => {
            let route_end = append_field(data, next, route.as_bytes());
            ExpiredRowArgs { route_end }
                .encode_into(&mut row[prefix..fixed])
                .expect("compiled expired row");
        }
        SharedPayload::Notify {
            origin,
            route,
            body,
        } => {
            let operation_end = append_field(data, next, &origin.operation);
            let route_end = append_field(data, next, route.as_bytes());
            let body_end = append_field(data, next, body);
            NotifyRowArgs {
                caller_length: origin.caller.as_slice().len() as u8,
                issuer_length: origin.issuer.as_slice().len() as u8,
                operation_end,
                route_end,
                body_end,
            }
            .encode_into(&mut row[prefix..fixed])
            .expect("compiled notify row");
            put_principal_tails(row, fixed, origin.caller, origin.issuer);
        }
        SharedPayload::Event { body, .. } => {
            let body_end = append_field(data, next, body);
            EventRowArgs { body_end }
                .encode_into(&mut row[prefix..fixed])
                .expect("compiled event row");
        }
    }
}

pub(crate) fn encode_batch(batch: &SharedBatch) -> Vec<u8> {
    const { assert!(BatchPacket::FIXED_LEN == 18) };
    let count: usize = batch
        .segments
        .iter()
        .map(|segment| segment.frames.len())
        .sum();
    let segments_len = batch.segments.len() * 9;
    assert!(segments_len <= 27);
    // Aggregate width requirements during the existing bounded sizing pass.
    // OR has the same leading-bit width as the maximum, without narrowing IDs.
    let (tail_len, data_len, sequence, reader, id, ids) = batch
        .segments
        .iter()
        .flat_map(|segment| &segment.frames)
        .try_fold(
            (0usize, 0usize, 0u64, 0u32, 0u64, 0usize),
            |(rows, data, sequence, reader, ids_bits, ids), frame| {
                let (kind, id) = row_tag_id(frame);
                Some((
                    rows.checked_add(row_tail_len(frame, kind))?,
                    data.checked_add(payload_len(frame))?,
                    sequence | frame.sequence,
                    reader | frame.required_reader,
                    ids_bits | id,
                    ids + usize::from(kind != 3),
                ))
            },
        )
        .expect("bounded peer rows/payload");
    let layout = Layout::new(sequence, reader, id);
    let rows_len = tail_len
        .checked_add(count * (layout.kind_at() + 1))
        .and_then(|length| length.checked_add(ids * (layout.prefix(0) - layout.kind_at() - 1)))
        .expect("bounded peer rows");
    let total = BatchPacket::FIXED_LEN
        .checked_add(segments_len)
        .and_then(|length| length.checked_add(rows_len))
        .and_then(|length| length.checked_add(data_len))
        .expect("bounded Tripwire peer size");
    assert!(total <= MAX);
    let mut output = cdk_rsx::tripwire::allocate(total).expect("bounded Tripwire peer allocation");
    BatchPacketArgs {
        version: batch.version,
        segment_count: batch.segments.len() as u8,
        frame_count: count as u32,
        integer_widths: layout.to_byte(),
        segments: &[],
        frames: &[],
        data: &[],
    }
    .encode_into(&mut output[..BatchPacket::FIXED_LEN])
    .expect("compiled Tripwire peer fixed fields");
    output[10..14].copy_from_slice(&(segments_len as u32).to_le_bytes());
    output[14..18].copy_from_slice(&((segments_len + rows_len) as u32).to_le_bytes());
    let (_, fields) = output.split_at_mut(BatchPacket::FIXED_LEN);
    let (segments, fields) = fields.split_at_mut(segments_len);
    let (rows, data) = fields.split_at_mut(rows_len);
    let mut index = 0;
    let mut cursor = 0;
    let mut next = 0;
    for (segment, header) in batch.segments.iter().zip(segments.chunks_exact_mut(9)) {
        header[0] = segment.priority.rank() as u8;
        put_span(header, 1, index, segment.frames.len());
        for frame in &segment.frames {
            let end = cursor + row_len(frame, layout);
            encode_row(frame, &mut rows[cursor..end], data, &mut next, layout);
            cursor = end;
            index += 1;
        }
    }
    debug_assert_eq!((cursor, next), (rows_len, data_len));
    output
}

pub fn encode_ack(ack: &Acknowledgement) -> Vec<u8> {
    let mut prefixes = [0; 27];
    let (kind, count) = match ack {
        Acknowledgement::Rejected(reason) => (
            match reason {
                Rejection::Unauthorized => 1,
                Rejection::Version => 2,
                Rejection::TooLarge => 3,
            },
            0,
        ),
        Acknowledgement::Accepted(values) => {
            assert!(values.len() <= 3);
            for (index, value) in values.iter().enumerate() {
                prefixes[index * 9] = value.priority.rank() as u8;
                prefixes[index * 9 + 1..index * 9 + 9]
                    .copy_from_slice(&value.accepted.to_le_bytes())
            }
            (0, values.len() * 9)
        }
    };
    AckPacketArgs {
        kind,
        prefixes: &prefixes[..count],
    }
    .encode()
    .expect("bounded Tripwire ACK")
}
pub fn decode_ack(bytes: &[u8]) -> Option<Acknowledgement> {
    AckPacket::with_slice(bytes, 1024, |packet| {
        let kind = packet.kind();
        let prefixes = packet.prefixes().ok()?;
        if bytes.len() != AckPacket::FIXED_LEN + prefixes.len() {
            return None;
        }
        if kind != 0 {
            return if prefixes.is_empty() {
                Some(Acknowledgement::Rejected(match kind {
                    1 => Rejection::Unauthorized,
                    2 => Rejection::Version,
                    3 => Rejection::TooLarge,
                    _ => return None,
                }))
            } else {
                None
            };
        }
        let data = prefixes.as_slice()?;
        if data.len() % 9 != 0 {
            return None;
        }
        let mut out = Vec::with_capacity(data.len() / 9);
        for item in data.chunks_exact(9) {
            out.push(Prefix {
                priority: priority(item[0])?,
                accepted: u64_at(item, 1),
            })
        }
        Some(Acknowledgement::Accepted(out))
    })
    .ok()
    .flatten()
}
pub fn encode_turn() -> Vec<u8> {
    TurnPacketArgs {}.encode().expect("fixed Tripwire turn")
}
pub fn decode_turn(bytes: &[u8]) -> bool {
    if bytes.len() != TurnPacket::FIXED_LEN {
        return false;
    }
    TurnPacket::with_slice(bytes, 64, |_| ()).is_ok()
}
pub fn encode_turn_reply(ready: bool) -> Vec<u8> {
    TurnReplyArgs { ready }
        .encode()
        .expect("fixed Tripwire turn reply")
}
pub fn decode_turn_reply(bytes: &[u8]) -> Option<bool> {
    if bytes.len() != TurnReply::FIXED_LEN {
        return None;
    }
    TurnReply::with_slice(bytes, 64, |p| p.ready().ok())
        .ok()
        .flatten()
}

impl<'a> From<&'a Batch> for BatchRef<'a> {
    fn from(batch: &'a Batch) -> Self {
        Self {
            version: batch.version,
            // Preserve shape rejection even though only three headers are built.
            segment_count: batch.segments.len(),
            pending: None,
            envelope: None,
            segments: batch
                .segments
                .iter()
                .take(3)
                .map(|s| SegmentRef {
                    priority: s.priority,
                    frames: FrameList::Native(&s.frames),
                })
                .collect(),
        }
    }
}
impl<'a> From<&'a Frame> for FrameRef<'a> {
    fn from(frame: &'a Frame) -> Self {
        let bytes = ByteRef::Slice;
        let payload = match &frame.payload {
            Payload::Request {
                origin,
                id,
                route,
                body,
                expires_at,
            } => PayloadRef::Request {
                origin: OriginRef {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: bytes(&origin.operation),
                },
                id: *id,
                route: bytes(route.as_bytes()),
                body: bytes(body),
                expires_at: *expires_at,
            },
            Payload::Response { id, route, outcome } => PayloadRef::Response {
                id: *id,
                route: bytes(route.as_bytes()),
                outcome: match outcome {
                    Outcome::Reply(v) => OutcomeRef::Reply(bytes(v)),
                    Outcome::Expired => OutcomeRef::Expired,
                },
            },
            Payload::Notify {
                origin,
                route,
                body,
            } => PayloadRef::Notify {
                origin: OriginRef {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: bytes(&origin.operation),
                },
                route: bytes(route.as_bytes()),
                body: bytes(body),
            },
            Payload::Event { id, body } => PayloadRef::Event {
                id: *id,
                body: bytes(body),
            },
        };
        Self {
            sequence: frame.sequence,
            required_reader: frame.required_reader,
            payload,
        }
    }
}

#[cfg(test)]
mod tests;
