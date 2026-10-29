//! Compiled peer framing with packed descriptor rows and lazy payload subranges.
//! Row bytes are a distinct frozen contract, not a nested Wire body.
use super::{
    IntoBytes, PayloadBytes, SavedOrigin, SharedBatch, SharedFrame, SharedOutcome, SharedPayload,
};
use crate::wire::{Acknowledgement, Batch, Frame, Outcome, Payload, Prefix, Priority, Rejection};
use cdk_rsx::{
    Principal,
    tripwire::{BytesView, Error, Source},
};
use cdk_rsx_collections::nyxus::{Rc, SharedBytesBuilder, SharedText};
use cdk_rsx_common::{Error as CommonError, Result};
const MAX: usize = 2_000_000;
mod rows;
use rows::*;
const ROW_SCRATCH_BYTES: usize = 114 * 16;
// The shared owner has two native words of header. Keep an ordinary chunk's
// complete allocation within one 64 KiB page; a larger frame owns its own chunk.
const CHUNK_BYTES: usize = 64 * 1024 - 2 * size_of::<usize>();

#[cdk_rsx::tripwire::message]
pub struct BatchPacket {
    version: u32,
    segment_count: u8,
    frame_count: u32,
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
    ) -> SharedFrame {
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
                route: SharedText::from_utf8(route.append(chunk)).expect("typed peer route UTF-8"),
                body: body.append(chunk),
                expires_at: expires_at.into(),
            },
            PayloadRef::Response { id, route, outcome } => SharedPayload::Response {
                id,
                route: SharedText::from_utf8(route.append(chunk)).expect("typed peer route UTF-8"),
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
                route: SharedText::from_utf8(route.append(chunk)).expect("typed peer route UTF-8"),
                body: body.append(chunk),
            },
            PayloadRef::Event { id, body } => SharedPayload::Event {
                id,
                body: body.append(chunk),
            },
        };
        SharedFrame {
            sequence: frame.sequence,
            required_reader: frame.required_reader,
            wire_bytes,
            payload,
        }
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
    Packed {
        rows: &'a [u8],
        data: BytesView<'a, MAX>,
        wire_bytes: u64,
        count: usize,
        last_sequence: Option<u64>,
    },
    Native(&'a [Frame]),
}
impl<'a> FrameList<'a> {
    pub fn len(&self) -> usize {
        match self {
            Self::Packed { count, .. } => *count,
            Self::Native(frames) => frames.len(),
        }
    }
    pub fn wire_bound(&self) -> u64 {
        match self {
            Self::Packed { wire_bytes, .. } => *wire_bytes,
            Self::Native(frames) => frames.iter().fold(0u64, |bytes, frame| {
                bytes.saturating_add(frame.wire_bound())
            }),
        }
    }
    pub fn last_sequence(&self) -> Option<u64> {
        match self {
            Self::Packed { last_sequence, .. } => *last_sequence,
            Self::Native(frames) => frames.last().map(|frame| frame.sequence),
        }
    }
}
pub(crate) enum FrameListIter<'a> {
    Packed {
        rows: &'a [u8],
        data: BytesView<'a, MAX>,
    },
    Native(std::slice::Iter<'a, Frame>),
}
impl<'a> Iterator for FrameListIter<'a> {
    type Item = FrameRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Packed { rows, data } => {
                if rows.is_empty() {
                    return None;
                }
                let width = rows::length(rows[12]).expect("validated peer row kind");
                let (row, rest) = rows.split_at(width);
                *rows = rest;
                Some(parse_row(row, *data).expect("validated Tripwire peer row"))
            }
            Self::Native(frames) => frames.next().map(FrameRef::from),
        }
    }
}
impl<'a> IntoIterator for FrameList<'a> {
    type Item = FrameRef<'a>;
    type IntoIter = FrameListIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Packed { rows, data, .. } => FrameListIter::Packed { rows, data },
            Self::Native(frames) => FrameListIter::Native(frames.iter()),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Pending<'a> {
    segments: u8,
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
}
impl<'a> BatchRef<'a> {
    pub fn from_packet(packet: BatchPacket<'a>) -> std::result::Result<Self, Error> {
        Ok(Self {
            version: packet.version(),
            segment_count: usize::from(packet.segment_count()),
            segments: Vec::new(),
            pending: Some(Pending {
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
    pub(crate) fn with_materialized<R>(
        mut self,
        consume: impl for<'rows> FnOnce(BatchRef<'rows>) -> Result<R>,
    ) -> Result<R> {
        let Some(p) = self.pending.take() else {
            return consume(self);
        };
        let fail = || CommonError::InvalidInput("invalid Tripwire peer table");
        if p.table.len() != usize::from(p.segments) * 9 {
            return Err(fail());
        }
        let mut segments = [0; 27];
        let table = p.table.read_into(&mut segments).map_err(|_| fail())?;
        // Common transport batches need only this bounded synchronous scratch.
        // Larger configured batches still own one exact-size row buffer.
        let mut row_scratch = [0; ROW_SCRATCH_BYTES];
        let row_owner;
        let rows = if p.rows.len() <= row_scratch.len() {
            p.rows.read_into(&mut row_scratch).map_err(|_| fail())?
        } else {
            row_owner = p.rows.read_in(std::alloc::Global).map_err(|_| fail())?;
            row_owner.as_slice()
        };
        let mut segments = Vec::with_capacity(usize::from(p.segments));
        let mut next = 0usize;
        let mut cursor = 0usize;
        for header in table.chunks_exact(9) {
            let priority = priority(header[0]).ok_or_else(fail)?;
            let first = u32_at(header, 1) as usize;
            let count = u32_at(header, 5) as usize;
            if first != next
                || first
                    .checked_add(count)
                    .filter(|end| *end <= p.count as usize)
                    .is_none()
            {
                return Err(fail());
            }
            let start = cursor;
            let mut wire_bytes = 0u64;
            let mut last_sequence = None;
            for _ in 0..count {
                let kind = *rows
                    .get(cursor.checked_add(12).ok_or_else(fail)?)
                    .ok_or_else(fail)?;
                let width = rows::length(kind).ok_or_else(fail)?;
                let end = cursor.checked_add(width).ok_or_else(fail)?;
                let row = rows.get(cursor..end).ok_or_else(fail)?;
                wire_bytes = wire_bytes.saturating_add(
                    validate_row_fields(row, kind, p.data.len()).map_err(|_| fail())?,
                );
                last_sequence = Some(u64_at(row, 0));
                cursor = end;
            }
            let rows = &rows[start..cursor];
            segments.push(SegmentRef {
                priority,
                frames: FrameList::Packed {
                    rows,
                    data: p.data,
                    wire_bytes,
                    count,
                    last_sequence,
                },
            });
            next += count;
        }
        if next != p.count as usize || cursor != rows.len() {
            return Err(fail());
        }
        // The single row owner stays inside this synchronous call. Frame views
        // borrow its packed bytes; retained payloads still own only admitted
        // fields copied from the original source.
        consume(BatchRef {
            version: self.version,
            segment_count: self.segment_count,
            segments,
            pending: None,
        })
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
fn principal_at(bytes: &[u8], at: usize) -> std::result::Result<Principal, Error> {
    let n = usize::from(bytes[at]);
    if n > 29 {
        return Err(Error::Bounds);
    }
    Ok(Principal::from_slice(&bytes[at + 1..at + 1 + n]))
}
fn field<'a>(
    row: &[u8],
    at: usize,
    data: BytesView<'a, MAX>,
) -> std::result::Result<ByteRef<'a>, Error> {
    let start = u32_at(row, at) as usize;
    let end = start
        .checked_add(u32_at(row, at + 4) as usize)
        .ok_or(Error::Bounds)?;
    Ok(ByteRef::Lazy(data.slice(start..end)?))
}
fn field_length(row: &[u8], at: usize, data_len: usize) -> std::result::Result<usize, Error> {
    let start = u32_at(row, at) as usize;
    let length = u32_at(row, at + 4) as usize;
    let end = start.checked_add(length).ok_or(Error::Bounds)?;
    if end > data_len {
        return Err(Error::Bounds);
    }
    Ok(length)
}
/// Validate the complete frozen row before any admission, without constructing
/// principals or field/frame views. The generated data descriptor already proves
/// its absolute source range, so these relative bounds also prove each subrange.
/// The caller selects the compiled width and checks this complete row slice
/// before any indexed field access. Validate its dynamic values once.
fn validate_row_fields(row: &[u8], kind: u8, data_len: usize) -> std::result::Result<u64, Error> {
    let size = match kind {
        0 | 3 => {
            if row[13] > 29 || row[43] > 29 {
                return Err(Error::Bounds);
            }
            let (operation, route, body) = if kind == 0 {
                if row[81] > 1 {
                    return Err(Error::Bounds);
                }
                (90, 98, 106)
            } else {
                (73, 81, 89)
            };
            field_length(row, operation, data_len)?
                + field_length(row, route, data_len)?
                + field_length(row, body, data_len)?
        }
        1 => field_length(row, 21, data_len)? + field_length(row, 29, data_len)?,
        2 | 4 => field_length(row, 21, data_len)?,
        _ => return Err(Error::Bounds),
    };
    Ok(512 + size as u64)
}
fn parse_row<'a>(row: &[u8], data: BytesView<'a, MAX>) -> std::result::Result<FrameRef<'a>, Error> {
    let frame = |sequence, required_reader, payload| FrameRef {
        sequence,
        required_reader,
        payload,
    };
    match *row.get(12).ok_or(Error::Bounds)? {
        0 => RequestRow::with_slice(row, 114, |v| {
            Ok(frame(
                v.sequence(),
                v.required_reader(),
                PayloadRef::Request {
                    origin: OriginRef {
                        caller: principal_at(&v.caller(), 0)?,
                        issuer: principal_at(&v.issuer(), 0)?,
                        operation: field(row, 90, data)?,
                    },
                    id: v.id(),
                    route: field(row, 98, data)?,
                    body: field(row, 106, data)?,
                    expires_at: if v.has_expiry()? {
                        Some(v.expires_at())
                    } else {
                        None
                    },
                },
            ))
        })?,
        1 => ReplyRow::with_slice(row, 37, |v| {
            Ok(frame(
                v.sequence(),
                v.required_reader(),
                PayloadRef::Response {
                    id: v.id(),
                    route: field(row, 21, data)?,
                    outcome: OutcomeRef::Reply(field(row, 29, data)?),
                },
            ))
        })?,
        2 => ExpiredRow::with_slice(row, 29, |v| {
            Ok(frame(
                v.sequence(),
                v.required_reader(),
                PayloadRef::Response {
                    id: v.id(),
                    route: field(row, 21, data)?,
                    outcome: OutcomeRef::Expired,
                },
            ))
        })?,
        3 => NotifyRow::with_slice(row, 97, |v| {
            Ok(frame(
                v.sequence(),
                v.required_reader(),
                PayloadRef::Notify {
                    origin: OriginRef {
                        caller: principal_at(&v.caller(), 0)?,
                        issuer: principal_at(&v.issuer(), 0)?,
                        operation: field(row, 73, data)?,
                    },
                    route: field(row, 81, data)?,
                    body: field(row, 89, data)?,
                },
            ))
        })?,
        4 => EventRow::with_slice(row, 29, |v| {
            Ok(frame(
                v.sequence(),
                v.required_reader(),
                PayloadRef::Event {
                    id: v.id(),
                    body: field(row, 21, data)?,
                },
            ))
        })?,
        _ => Err(Error::Bounds),
    }
}
fn principal_bytes(value: Principal) -> [u8; 30] {
    let mut output = [0; 30];
    output[0] = value.as_slice().len() as u8;
    output[1..1 + value.as_slice().len()].copy_from_slice(value.as_slice());
    output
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
fn row_len(frame: &SharedFrame) -> usize {
    match &frame.payload {
        SharedPayload::Request { .. } => RequestRow::FIXED_LEN,
        SharedPayload::Response {
            outcome: SharedOutcome::Reply(_),
            ..
        } => ReplyRow::FIXED_LEN,
        SharedPayload::Response {
            outcome: SharedOutcome::Expired,
            ..
        } => ExpiredRow::FIXED_LEN,
        SharedPayload::Notify { .. } => NotifyRow::FIXED_LEN,
        SharedPayload::Event { .. } => EventRow::FIXED_LEN,
    }
}
fn append_field(data: &mut [u8], next: &mut usize, bytes: &[u8]) -> (u32, u32) {
    let offset = *next;
    let end = offset + bytes.len();
    data[offset..end].copy_from_slice(bytes);
    *next = end;
    (offset as u32, bytes.len() as u32)
}
fn encode_row(frame: &SharedFrame, row: &mut [u8], data: &mut [u8], next: &mut usize) {
    let sequence = frame.sequence;
    let required_reader = frame.required_reader;
    match &frame.payload {
        SharedPayload::Request {
            origin,
            id,
            route,
            body,
            expires_at,
        } => {
            let (operation_offset, operation_length) = append_field(data, next, &origin.operation);
            let (route_offset, route_length) = append_field(data, next, route.as_bytes());
            let (body_offset, body_length) = append_field(data, next, body);
            RequestRowArgs {
                sequence,
                required_reader,
                kind: 0,
                caller: principal_bytes(origin.caller),
                issuer: principal_bytes(origin.issuer),
                id: *id,
                has_expiry: expires_at.as_ref().is_some(),
                expires_at: expires_at.as_ref().copied().unwrap_or(0),
                operation_offset,
                operation_length,
                route_offset,
                route_length,
                body_offset,
                body_length,
            }
            .encode_into(row)
        }
        SharedPayload::Response {
            id,
            route,
            outcome: SharedOutcome::Reply(body),
        } => {
            let (route_offset, route_length) = append_field(data, next, route.as_bytes());
            let (body_offset, body_length) = append_field(data, next, body);
            ReplyRowArgs {
                sequence,
                required_reader,
                kind: 1,
                id: *id,
                route_offset,
                route_length,
                body_offset,
                body_length,
            }
            .encode_into(row)
        }
        SharedPayload::Response {
            id,
            route,
            outcome: SharedOutcome::Expired,
        } => {
            let (route_offset, route_length) = append_field(data, next, route.as_bytes());
            ExpiredRowArgs {
                sequence,
                required_reader,
                kind: 2,
                id: *id,
                route_offset,
                route_length,
            }
            .encode_into(row)
        }
        SharedPayload::Notify {
            origin,
            route,
            body,
        } => {
            let (operation_offset, operation_length) = append_field(data, next, &origin.operation);
            let (route_offset, route_length) = append_field(data, next, route.as_bytes());
            let (body_offset, body_length) = append_field(data, next, body);
            NotifyRowArgs {
                sequence,
                required_reader,
                kind: 3,
                caller: principal_bytes(origin.caller),
                issuer: principal_bytes(origin.issuer),
                operation_offset,
                operation_length,
                route_offset,
                route_length,
                body_offset,
                body_length,
            }
            .encode_into(row)
        }
        SharedPayload::Event { id, body } => {
            let (body_offset, body_length) = append_field(data, next, body);
            EventRowArgs {
                sequence,
                required_reader,
                kind: 4,
                id: *id,
                body_offset,
                body_length,
            }
            .encode_into(row)
        }
    }
    .expect("compiled peer row");
}
pub fn encode_batch(batch: &SharedBatch) -> Vec<u8> {
    const { assert!(BatchPacket::FIXED_LEN == 17) };
    let count: usize = batch
        .segments
        .iter()
        .map(|segment| segment.frames.len())
        .sum();
    let segments_len = batch.segments.len() * 9;
    assert!(segments_len <= 27);
    let (rows_len, data_len) = batch
        .segments
        .iter()
        .flat_map(|segment| &segment.frames)
        .try_fold((0usize, 0usize), |(rows, data), frame| {
            Some((
                rows.checked_add(row_len(frame))?,
                data.checked_add(payload_len(frame))?,
            ))
        })
        .expect("bounded peer rows/payload");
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
        segments: &[],
        frames: &[],
        data: &[],
    }
    .encode_into(&mut output[..BatchPacket::FIXED_LEN])
    .expect("compiled Tripwire peer fixed fields");
    output[9..13].copy_from_slice(&(segments_len as u32).to_le_bytes());
    output[13..17].copy_from_slice(&((segments_len + rows_len) as u32).to_le_bytes());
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
            let end = cursor + row_len(frame);
            encode_row(frame, &mut rows[cursor..end], data, &mut next);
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
