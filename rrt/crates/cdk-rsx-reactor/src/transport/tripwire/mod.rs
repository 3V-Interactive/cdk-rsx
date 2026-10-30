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
        layout: Layout,
        data: BytesView<'a, MAX>,
        data_start: usize,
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
        layout: Layout,
        data: BytesView<'a, MAX>,
        cursor: usize,
    },
    Native(std::slice::Iter<'a, Frame>),
}
impl<'a> Iterator for FrameListIter<'a> {
    type Item = FrameRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Packed {
                rows,
                layout,
                data,
                cursor,
            } => {
                if rows.is_empty() {
                    return None;
                }
                let fixed =
                    fixed_len(rows[layout.kind_at()], *layout).expect("validated peer row kind");
                let width =
                    fixed + principal_tail_len(&rows[..fixed], rows[layout.kind_at()], *layout);
                let (row, rest) = rows.split_at(width);
                *rows = rest;
                let (frame, end) =
                    parse_row(row, *data, *cursor, *layout).expect("validated Tripwire peer row");
                *cursor = end;
                Some(frame)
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
            Self::Packed {
                rows,
                layout,
                data,
                data_start,
                ..
            } => FrameListIter::Packed {
                rows,
                layout,
                data,
                cursor: data_start,
            },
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
}
impl<'a> BatchRef<'a> {
    pub fn from_packet(packet: BatchPacket<'a>) -> std::result::Result<Self, Error> {
        Ok(Self {
            version: packet.version(),
            segment_count: usize::from(packet.segment_count()),
            segments: Vec::new(),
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
        let mut data_cursor = 0usize;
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
            let data_start = data_cursor;
            let mut wire_bytes = 0u64;
            let mut last_sequence = None;
            for _ in 0..count {
                let kind = *rows
                    .get(cursor.checked_add(p.layout.kind_at()).ok_or_else(fail)?)
                    .ok_or_else(fail)?;
                let fixed = fixed_len(kind, p.layout).ok_or_else(fail)?;
                let fixed_end = cursor.checked_add(fixed).ok_or_else(fail)?;
                let prefix = rows.get(cursor..fixed_end).ok_or_else(fail)?;
                let width = row_width(prefix, kind, p.layout).map_err(|_| fail())?;
                let end = cursor.checked_add(width).ok_or_else(fail)?;
                let row = rows.get(cursor..end).ok_or_else(fail)?;
                let (bound, data_end) =
                    validate_row_fields(row, kind, data_cursor, p.data.len(), p.layout)
                        .map_err(|_| fail())?;
                wire_bytes = wire_bytes.saturating_add(bound);
                data_cursor = data_end;
                last_sequence = Some(p.layout.sequence(row));
                cursor = end;
            }
            let rows = &rows[start..cursor];
            segments.push(SegmentRef {
                priority,
                frames: FrameList::Packed {
                    rows,
                    layout: p.layout,
                    data: p.data,
                    data_start,
                    wire_bytes,
                    count,
                    last_sequence,
                },
            });
            next += count;
        }
        if next != p.count as usize || cursor != rows.len() || data_cursor != p.data.len() {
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
// Length bytes live in a complete, range-checked fixed prefix. Iteration uses
// this same geometry after the single raw validation pass proves both lengths.
fn principal_tail_len(prefix: &[u8], kind: u8, layout: Layout) -> usize {
    let prefix = &prefix[layout.prefix(kind)..];
    match kind {
        0 => usize::from(prefix[9]) + usize::from(prefix[10]),
        3 => usize::from(prefix[0]) + usize::from(prefix[1]),
        _ => 0,
    }
}
fn fixed_len(kind: u8, layout: Layout) -> Option<usize> {
    Some(layout.prefix(kind) + rows::length(kind)?)
}
fn row_width(prefix: &[u8], kind: u8, layout: Layout) -> std::result::Result<usize, Error> {
    let fixed = prefix.len();
    let prefix = &prefix[layout.prefix(kind)..];
    let lengths = match kind {
        0 => Some((prefix[9], prefix[10])),
        3 => Some((prefix[0], prefix[1])),
        _ => None,
    };
    if let Some((caller, issuer)) = lengths {
        if caller > 29 || issuer > 29 {
            return Err(Error::Bounds);
        }
        Ok(fixed + usize::from(caller) + usize::from(issuer))
    } else {
        Ok(fixed)
    }
}
fn data_field<'a>(
    data: BytesView<'a, MAX>,
    start: usize,
    end: u32,
) -> std::result::Result<ByteRef<'a>, Error> {
    Ok(ByteRef::Lazy(data.slice(start..end as usize)?))
}
// The complete row (including its principal tails) is already range-checked.
// The data cursor is forwarded in wire order: no overlapping fields, holes or
// unconsumed tail are part of this fresh positional contract.
fn validate_row_fields(
    row: &[u8],
    kind: u8,
    start: usize,
    data_len: usize,
    layout: Layout,
) -> std::result::Result<(u64, usize), Error> {
    let row = &row[layout.prefix(kind)..];
    let ends: &[usize] = match kind {
        0 => {
            if row[0] > 1 {
                return Err(Error::Bounds);
            }
            &[11, 15, 19]
        }
        1 => &[0, 4],
        2 | 4 => &[0],
        3 => &[2, 6, 10],
        _ => return Err(Error::Bounds),
    };
    let mut previous = start;
    for &at in ends {
        let end = u32_at(row, at) as usize;
        if end < previous || end > data_len {
            return Err(Error::Bounds);
        }
        previous = end;
    }
    Ok((512 + (previous - start) as u64, previous))
}
fn row_origin<'a>(
    row: &[u8],
    fixed: usize,
    caller_length: u8,
    issuer_length: u8,
    operation: ByteRef<'a>,
) -> OriginRef<'a> {
    let caller_end = fixed + usize::from(caller_length);
    let issuer_end = caller_end + usize::from(issuer_length);
    OriginRef {
        caller: Principal::from_slice(&row[fixed..caller_end]),
        issuer: Principal::from_slice(&row[caller_end..issuer_end]),
        operation,
    }
}
fn parse_row<'a>(
    row: &[u8],
    data: BytesView<'a, MAX>,
    start: usize,
    layout: Layout,
) -> std::result::Result<(FrameRef<'a>, usize), Error> {
    let frame = |sequence, required_reader, payload, end| {
        (
            FrameRef {
                sequence,
                required_reader,
                payload,
            },
            end as usize,
        )
    };
    let kind = row[layout.kind_at()];
    let prefix = layout.prefix(kind);
    let fields = &row[prefix..];
    match kind {
        0 => RequestRow::with_slice(
            &fields[..RequestRow::FIXED_LEN],
            RequestRow::FIXED_LEN,
            |v| {
                Ok(frame(
                    layout.sequence(row),
                    layout.reader(row),
                    PayloadRef::Request {
                        origin: row_origin(
                            row,
                            prefix + RequestRow::FIXED_LEN,
                            v.caller_length(),
                            v.issuer_length(),
                            data_field(data, start, v.operation_end())?,
                        ),
                        id: layout.id(row),
                        route: data_field(data, v.operation_end() as usize, v.route_end())?,
                        body: data_field(data, v.route_end() as usize, v.body_end())?,
                        expires_at: if v.has_expiry()? {
                            Some(v.expires_at())
                        } else {
                            None
                        },
                    },
                    v.body_end(),
                ))
            },
        )?,
        1 => ReplyRow::with_slice(fields, ReplyRow::FIXED_LEN, |v| {
            Ok(frame(
                layout.sequence(row),
                layout.reader(row),
                PayloadRef::Response {
                    id: layout.id(row),
                    route: data_field(data, start, v.route_end())?,
                    outcome: OutcomeRef::Reply(data_field(
                        data,
                        v.route_end() as usize,
                        v.body_end(),
                    )?),
                },
                v.body_end(),
            ))
        })?,
        2 => ExpiredRow::with_slice(fields, ExpiredRow::FIXED_LEN, |v| {
            Ok(frame(
                layout.sequence(row),
                layout.reader(row),
                PayloadRef::Response {
                    id: layout.id(row),
                    route: data_field(data, start, v.route_end())?,
                    outcome: OutcomeRef::Expired,
                },
                v.route_end(),
            ))
        })?,
        3 => NotifyRow::with_slice(&fields[..NotifyRow::FIXED_LEN], NotifyRow::FIXED_LEN, |v| {
            Ok(frame(
                layout.sequence(row),
                layout.reader(row),
                PayloadRef::Notify {
                    origin: row_origin(
                        row,
                        prefix + NotifyRow::FIXED_LEN,
                        v.caller_length(),
                        v.issuer_length(),
                        data_field(data, start, v.operation_end())?,
                    ),
                    route: data_field(data, v.operation_end() as usize, v.route_end())?,
                    body: data_field(data, v.route_end() as usize, v.body_end())?,
                },
                v.body_end(),
            ))
        })?,
        4 => EventRow::with_slice(fields, EventRow::FIXED_LEN, |v| {
            Ok(frame(
                layout.sequence(row),
                layout.reader(row),
                PayloadRef::Event {
                    id: layout.id(row),
                    body: data_field(data, start, v.body_end())?,
                },
                v.body_end(),
            ))
        })?,
        _ => Err(Error::Bounds),
    }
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

pub fn encode_batch(batch: &SharedBatch) -> Vec<u8> {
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
