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
const ROW: usize = 114;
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
        let origin = Rc::new(SavedOrigin {
            caller: frame.origin.caller,
            issuer: frame.origin.issuer,
            operation: frame.origin.operation.append(chunk),
        });
        let payload = match frame.payload {
            PayloadRef::Request {
                id,
                route,
                body,
                expires_at,
            } => SharedPayload::Request {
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
            PayloadRef::Notify { route, body } => SharedPayload::Notify {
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
            origin,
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
    pub origin: OriginRef<'a>,
    pub required_reader: u32,
    pub payload: PayloadRef<'a>,
}
impl FrameRef<'_> {
    pub fn wire_bound(&self) -> u64 {
        let size = match self.payload {
            PayloadRef::Request { route, body, .. } | PayloadRef::Notify { route, body } => {
                route.len() + body.len()
            }
            PayloadRef::Response { route, outcome, .. } => {
                route.len()
                    + match outcome {
                        OutcomeRef::Reply(v) => v.len(),
                        OutcomeRef::Expired => 0,
                    }
            }
            PayloadRef::Event { body, .. } => body.len(),
        };
        512 + size as u64 + self.origin.operation.len() as u64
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
    },
    Native(&'a [Frame]),
}
impl<'a> FrameList<'a> {
    pub fn len(&self) -> usize {
        match self {
            Self::Packed { rows, .. } => rows.len() / ROW,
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
            Self::Packed { rows, .. } => {
                rows.chunks_exact(ROW).next_back().map(|row| u64_at(row, 0))
            }
            Self::Native(frames) => frames.last().map(|frame| frame.sequence),
        }
    }
}
pub(crate) enum FrameListIter<'a> {
    Packed {
        rows: std::slice::ChunksExact<'a, u8>,
        data: BytesView<'a, MAX>,
    },
    Native(std::slice::Iter<'a, Frame>),
}
impl<'a> Iterator for FrameListIter<'a> {
    type Item = FrameRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Packed { rows, data } => rows
                .next()
                .map(|row| parse_row(row, *data).expect("validated Tripwire peer row")),
            Self::Native(frames) => frames.next().map(FrameRef::from),
        }
    }
}
impl<'a> IntoIterator for FrameList<'a> {
    type Item = FrameRef<'a>;
    type IntoIter = FrameListIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Packed { rows, data, .. } => FrameListIter::Packed {
                rows: rows.chunks_exact(ROW),
                data,
            },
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
        if p.table.len() != usize::from(p.segments) * 9
            || p.rows.len() != (p.count as usize).checked_mul(ROW).ok_or_else(fail)?
        {
            return Err(fail());
        }
        let mut segments = [0; 27];
        let table = p.table.read_into(&mut segments).map_err(|_| fail())?;
        // Common transport batches need only this bounded synchronous scratch.
        // Larger configured batches still own one exact-size row buffer.
        let mut row_scratch = [0; ROW * 16];
        let row_owner;
        let rows = if p.rows.len() <= row_scratch.len() {
            p.rows.read_into(&mut row_scratch).map_err(|_| fail())?
        } else {
            row_owner = p.rows.read_in(std::alloc::Global).map_err(|_| fail())?;
            row_owner.as_slice()
        };
        let mut segments = Vec::with_capacity(usize::from(p.segments));
        let mut next = 0usize;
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
            let rows = &rows[first * ROW..(first + count) * ROW];
            let mut wire_bytes = 0u64;
            for row in rows.chunks_exact(ROW) {
                wire_bytes =
                    wire_bytes.saturating_add(validate_row(row, p.data.len()).map_err(|_| fail())?);
            }
            segments.push(SegmentRef {
                priority,
                frames: FrameList::Packed {
                    rows,
                    data: p.data,
                    wire_bytes,
                },
            });
            next += count;
        }
        if next != p.count as usize {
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
fn validate_row(row: &[u8], data_len: usize) -> std::result::Result<u64, Error> {
    if row[8] > 29 || row[38] > 29 {
        return Err(Error::Bounds);
    }
    let operation = field_length(row, 90, data_len)?;
    let route = field_length(row, 98, data_len)?;
    let body = field_length(row, 106, data_len)?;
    let size = match row[72] {
        0 => {
            if row[81] > 1 {
                return Err(Error::Bounds);
            }
            route + body
        }
        1 | 3 => route + body,
        2 => route,
        4 => body,
        _ => return Err(Error::Bounds),
    };
    Ok(512 + size as u64 + operation as u64)
}
fn parse_row<'a>(row: &[u8], data: BytesView<'a, MAX>) -> std::result::Result<FrameRef<'a>, Error> {
    let origin = OriginRef {
        caller: principal_at(row, 8)?,
        issuer: principal_at(row, 38)?,
        operation: field(row, 90, data)?,
    };
    let id = u64_at(row, 73);
    let route = field(row, 98, data)?;
    let body = field(row, 106, data)?;
    let payload = match row[72] {
        0 => PayloadRef::Request {
            id,
            route,
            body,
            expires_at: match row[81] {
                0 => None,
                1 => Some(u64_at(row, 82)),
                _ => return Err(Error::Bounds),
            },
        },
        1 => PayloadRef::Response {
            id,
            route,
            outcome: OutcomeRef::Reply(body),
        },
        2 => PayloadRef::Response {
            id,
            route,
            outcome: OutcomeRef::Expired,
        },
        3 => PayloadRef::Notify { route, body },
        4 => PayloadRef::Event { id, body },
        _ => return Err(Error::Bounds),
    };
    Ok(FrameRef {
        sequence: u64_at(row, 0),
        origin,
        required_reader: u32_at(row, 68),
        payload,
    })
}
fn put_principal(row: &mut [u8], at: usize, value: Principal) {
    let bytes = value.as_slice();
    row[at] = bytes.len() as u8;
    row[at + 1..at + 1 + bytes.len()].copy_from_slice(bytes)
}
fn put_span(header: &mut [u8], at: usize, start: usize, length: usize) {
    header[at..at + 4].copy_from_slice(&(start as u32).to_le_bytes());
    header[at + 4..at + 8].copy_from_slice(&(length as u32).to_le_bytes());
}
fn put_field(row: &mut [u8], at: usize, data: &mut [u8], next: &mut usize, bytes: &[u8]) {
    row[at..at + 4].copy_from_slice(&(*next as u32).to_le_bytes());
    row[at + 4..at + 8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    let end = *next + bytes.len();
    data[*next..end].copy_from_slice(bytes);
    *next = end;
}
fn payload_fields(frame: &super::SharedFrame) -> (u8, u64, &str, &[u8], Option<u64>) {
    use super::SharedPayload as P;
    match &frame.payload {
        P::Request {
            id,
            route,
            body,
            expires_at,
        } => (0, *id, route.as_str(), body.as_ref(), expires_at.snapshot()),
        P::Response { id, route, outcome } => (
            match outcome {
                super::SharedOutcome::Reply(_) => 1,
                super::SharedOutcome::Expired => 2,
            },
            *id,
            route.as_str(),
            match outcome {
                super::SharedOutcome::Reply(v) => v.as_ref(),
                super::SharedOutcome::Expired => &[],
            },
            None,
        ),
        P::Notify { route, body } => (3, 0, route.as_str(), body.as_ref(), None),
        P::Event { id, body } => (4, *id, "", body.as_ref(), None),
    }
}
pub fn encode_batch(batch: &SharedBatch) -> Vec<u8> {
    const { assert!(BatchPacket::FIXED_LEN == 17) };
    let count: usize = batch.segments.iter().map(|s| s.frames.len()).sum();
    let segments_len = batch.segments.len() * 9;
    assert!(segments_len <= 27);
    let rows_len = count.checked_mul(ROW).expect("bounded Tripwire row size");
    let data_len = batch
        .segments
        .iter()
        .flat_map(|s| &s.frames)
        .try_fold(0usize, |total, frame| {
            let (_, _, route, body, _) = payload_fields(frame);
            total
                .checked_add(frame.origin.operation.len())?
                .checked_add(route.len())?
                .checked_add(body.len())
        })
        .expect("bounded Tripwire payload size");
    let total = BatchPacket::FIXED_LEN
        .checked_add(segments_len)
        .and_then(|length| length.checked_add(rows_len))
        .and_then(|length| length.checked_add(data_len))
        .expect("bounded Tripwire peer size");
    assert!(total <= MAX);
    let mut output = cdk_rsx::tripwire::allocate(total).expect("bounded Tripwire peer allocation");
    // Generate the compiled fixed fields in place, then fill the cumulative
    // payload boundaries. The final data boundary comes from the message length.
    // No temporary segment, row or payload owner is needed.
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
    let mut index = 0usize;
    let mut next = 0usize;
    for (segment, header) in batch.segments.iter().zip(segments.chunks_exact_mut(9)) {
        header[0] = segment.priority.rank() as u8;
        put_span(header, 1, index, segment.frames.len());
        for frame in &segment.frames {
            let row = &mut rows[index * ROW..(index + 1) * ROW];
            row[..8].copy_from_slice(&frame.sequence.to_le_bytes());
            put_principal(row, 8, frame.origin.caller);
            put_principal(row, 38, frame.origin.issuer);
            row[68..72].copy_from_slice(&frame.required_reader.to_le_bytes());
            put_field(row, 90, data, &mut next, &frame.origin.operation);
            let (kind, id, route, body, expiry) = payload_fields(frame);
            row[72] = kind;
            row[73..81].copy_from_slice(&id.to_le_bytes());
            if let Some(expiry) = expiry {
                row[81] = 1;
                row[82..90].copy_from_slice(&expiry.to_le_bytes())
            }
            put_field(row, 98, data, &mut next, route.as_bytes());
            put_field(row, 106, data, &mut next, body);
            index += 1;
        }
    }
    debug_assert_eq!(next, data_len);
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
                id,
                route,
                body,
                expires_at,
            } => PayloadRef::Request {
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
            Payload::Notify { route, body } => PayloadRef::Notify {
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
            origin: OriginRef {
                caller: frame.origin.caller,
                issuer: frame.origin.issuer,
                operation: bytes(&frame.origin.operation),
            },
            required_reader: frame.required_reader,
            payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, ops::Range};

    #[test]
    fn direct_batch_output_matches_generated_builder_for_every_payload() {
        use crate::wire::{Origin, Segment};
        let origin = Origin {
            caller: Principal::from_slice(&[1; 29]),
            issuer: Principal::from_slice(&[2]),
            operation: vec![0, 255, 17],
        };
        let payloads = [
            Payload::Request {
                id: u64::MAX,
                route: "é.route".into(),
                body: vec![0, 255, 1],
                expires_at: Some(u64::MAX),
            },
            Payload::Request {
                id: 8,
                route: String::new(),
                body: Vec::new(),
                expires_at: None,
            },
            Payload::Response {
                id: 9,
                route: "reply".into(),
                outcome: Outcome::Reply(vec![3; 4097]),
            },
            Payload::Response {
                id: 10,
                route: "expired".into(),
                outcome: Outcome::Expired,
            },
            Payload::Notify {
                route: "notify".into(),
                body: vec![4; 65537],
            },
            Payload::Event {
                id: 11,
                body: vec![5; 513],
            },
        ];
        let mut payloads = payloads.into_iter().enumerate();
        let batch = SharedBatch::from(Batch {
            version: u32::MAX,
            segments: [
                Priority::Maintenance,
                Priority::Control,
                Priority::Interactive,
            ]
            .into_iter()
            .map(|priority| Segment {
                priority,
                frames: payloads
                    .by_ref()
                    .take(2)
                    .map(|(index, payload)| Frame {
                        sequence: u64::MAX - index as u64,
                        origin: origin.clone(),
                        required_reader: u32::MAX - index as u32,
                        payload,
                    })
                    .collect(),
            })
            .collect(),
        });
        let mut segments = Vec::new();
        let mut rows = vec![0; 6 * ROW];
        let mut data = Vec::new();
        let mut index = 0usize;
        for segment in &batch.segments {
            segments.push(segment.priority.rank() as u8);
            segments.extend_from_slice(&(index as u32).to_le_bytes());
            segments.extend_from_slice(&(segment.frames.len() as u32).to_le_bytes());
            for frame in &segment.frames {
                let row = &mut rows[index * ROW..(index + 1) * ROW];
                row[..8].copy_from_slice(&frame.sequence.to_le_bytes());
                put_principal(row, 8, frame.origin.caller);
                put_principal(row, 38, frame.origin.issuer);
                row[68..72].copy_from_slice(&frame.required_reader.to_le_bytes());
                let (kind, id, route, body, expiry) = payload_fields(frame);
                row[72] = kind;
                row[73..81].copy_from_slice(&id.to_le_bytes());
                if let Some(expiry) = expiry {
                    row[81] = 1;
                    row[82..90].copy_from_slice(&expiry.to_le_bytes());
                }
                for (at, bytes) in [
                    (90, frame.origin.operation.as_slice()),
                    (98, route.as_bytes()),
                    (106, body),
                ] {
                    put_span(row, at, data.len(), bytes.len());
                    data.extend_from_slice(bytes);
                }
                index += 1;
            }
        }
        let expected = BatchPacketArgs {
            version: batch.version,
            segment_count: 3,
            frame_count: 6,
            segments: &segments,
            frames: &rows,
            data: &data,
        }
        .encode()
        .unwrap();
        let actual = encode_batch(&batch);
        assert_eq!(actual, expected);
        assert_eq!(
            &actual[..17],
            &[255, 255, 255, 255, 3, 6, 0, 0, 0, 27, 0, 0, 0, 199, 2, 0, 0]
        );
        assert_eq!(actual.len(), 17 + 27 + 6 * 114 + data.len());
        let first_row = &actual[17 + 27..17 + 27 + 114];
        assert_eq!(first_row[8], 29);
        assert_eq!(&first_row[9..38], &[1; 29]);
        assert_eq!(first_row[38], 1);
        assert_eq!(first_row[39], 2);
        assert_eq!(&first_row[40..68], &[0; 28]);
        assert_eq!(u32_at(first_row, 68), u32::MAX);
        assert_eq!(first_row[72], 0);
        assert_eq!(first_row[81], 1);
        assert_eq!(u64_at(first_row, 82), u64::MAX);
        let empty = SharedBatch {
            version: 1,
            segments: Vec::new(),
        };
        let empty_bytes = encode_batch(&empty);
        assert_eq!(empty_bytes.len(), 17);
        assert_eq!(
            empty_bytes,
            BatchPacketArgs {
                version: 1,
                segment_count: 0,
                frame_count: 0,
                segments: &[],
                frames: &[],
                data: &[],
            }
            .encode()
            .unwrap()
        );
    }

    struct Spy<'a> {
        bytes: &'a [u8],
        reads: RefCell<Vec<Range<usize>>>,
        destinations: RefCell<Vec<usize>>,
    }
    impl cdk_rsx::tripwire::Source for Spy<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, out: &mut [u8]) -> std::result::Result<(), Error> {
            let end = offset.checked_add(out.len()).ok_or(Error::Bounds)?;
            out.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
            self.reads.borrow_mut().push(offset..end);
            self.destinations.borrow_mut().push(out.as_ptr() as usize);
            Ok(())
        }
    }

    #[test]
    fn admitted_fields_share_final_chunk_without_fetching_the_rejected_suffix() {
        let mut rows = [0; ROW * 2];
        let operation = b"origin";
        let route = "é.route".as_bytes();
        let body = [0, 255, 17];
        let mut data = Vec::new();
        for (index, row) in rows.chunks_exact_mut(ROW).enumerate() {
            row[..8].copy_from_slice(&(index as u64 + 1).to_le_bytes());
            row[72] = 3;
            for (at, field) in [(90, &operation[..]), (98, route), (106, &body[..])] {
                put_span(row, at, data.len(), field.len());
                data.extend_from_slice(field);
            }
        }
        let accepted_bytes = data.len() / 2;
        let segments = [1, 0, 0, 0, 0, 2, 0, 0, 0];
        let bytes = BatchPacketArgs {
            version: 1,
            segment_count: 1,
            frame_count: 2,
            segments: &segments,
            frames: &rows,
            data: &data,
        }
        .encode()
        .unwrap();
        let data_start = BatchPacket::FIXED_LEN + segments.len() + rows.len();
        let spy = Spy {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
            destinations: RefCell::new(Vec::new()),
        };
        let saved = BatchPacket::with_source(&spy, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized(|batch| {
                    let frame = batch
                        .segments
                        .into_iter()
                        .next()
                        .unwrap()
                        .frames
                        .into_iter()
                        .next()
                        .unwrap();
                    let mut retained = RetainedPacket::new();
                    Ok(retained.frame(frame, frame.wire_bound(), data.len()))
                })
                .unwrap()
        })
        .unwrap();
        let SharedPayload::Notify {
            route: saved_route,
            body: saved_body,
        } = &saved.payload
        else {
            panic!("notification");
        };
        assert_eq!(saved_route.as_str(), "é.route");
        assert_eq!(saved_body.as_slice(), body);
        assert!(PayloadBytes::shares_owner(
            &saved.origin.operation,
            saved_body
        ));
        let copies: Vec<_> = spy
            .reads
            .borrow()
            .iter()
            .filter(|range| range.start >= data_start)
            .cloned()
            .collect();
        assert_eq!(
            copies,
            [
                data_start..data_start + operation.len(),
                data_start + operation.len()..data_start + operation.len() + route.len(),
                data_start + operation.len() + route.len()..data_start + accepted_bytes,
            ]
        );
        let destinations = spy.destinations.borrow();
        assert_eq!(
            saved.origin.operation.as_ptr() as usize,
            destinations[destinations.len() - 3]
        );
        assert_eq!(
            saved_route.as_ptr() as usize,
            destinations[destinations.len() - 2]
        );
        assert_eq!(
            saved_body.as_ptr() as usize,
            destinations[destinations.len() - 1]
        );
    }

    #[test]
    fn retained_chunks_are_bounded_and_large_frames_never_share_with_following_empty_frames() {
        let sizes = [CHUNK_BYTES - 1, 1, 1, CHUNK_BYTES + 1, 0, 1];
        let frames: Vec<_> = sizes
            .iter()
            .enumerate()
            .map(|(index, size)| Frame {
                sequence: index as u64 + 1,
                origin: crate::wire::Origin {
                    caller: Principal::anonymous(),
                    issuer: Principal::anonymous(),
                    operation: vec![],
                },
                required_reader: 1,
                payload: Payload::Event {
                    id: index as u64,
                    body: vec![index as u8; *size],
                },
            })
            .collect();
        let mut remaining: usize = sizes.iter().sum();
        let mut retained = RetainedPacket::new();
        let mut bodies = Vec::new();
        for (index, frame) in frames.iter().enumerate() {
            let frame = FrameRef::from(frame);
            let saved = retained.frame(frame, frame.wire_bound(), remaining);
            remaining -= sizes[index];
            let capacity = retained.chunk.as_ref().unwrap().capacity();
            assert!(capacity <= CHUNK_BYTES || capacity == sizes[index]);
            let SharedPayload::Event { body, .. } = saved.payload else {
                panic!("event")
            };
            assert_eq!(body.as_slice(), vec![index as u8; sizes[index]]);
            bodies.push(body);
        }
        assert!(PayloadBytes::shares_owner(&bodies[0], &bodies[1]));
        assert!(!PayloadBytes::shares_owner(&bodies[1], &bodies[2]));
        assert!(!PayloadBytes::shares_owner(&bodies[2], &bodies[3]));
        assert!(!PayloadBytes::shares_owner(&bodies[3], &bodies[4]));
        assert!(PayloadBytes::shares_owner(&bodies[4], &bodies[5]));
    }

    #[test]
    fn descriptor_materialization_keeps_body_lazy_then_retains_exact_final_allocation() {
        let body: Vec<u8> = (0..4097).map(|i| (i * 17) as u8).collect();
        let mut rows = [0; ROW];
        rows[..8].copy_from_slice(&1u64.to_le_bytes());
        put_principal(&mut rows, 8, Principal::from_slice(&[1]));
        put_principal(&mut rows, 38, Principal::from_slice(&[2]));
        rows[68..72].copy_from_slice(&1u32.to_le_bytes());
        rows[72] = 4;
        rows[73..81].copy_from_slice(&7u64.to_le_bytes());
        rows[110..114].copy_from_slice(&(body.len() as u32).to_le_bytes());
        let segments = [1, 0, 0, 0, 0, 1, 0, 0, 0];
        let bytes = BatchPacketArgs {
            version: 1,
            segment_count: 1,
            frame_count: 1,
            segments: &segments,
            frames: &rows,
            data: &body,
        }
        .encode()
        .unwrap();
        let spy = Spy {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
            destinations: RefCell::new(Vec::new()),
        };
        let saved = BatchPacket::with_source(&spy, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized(|batch| {
                    let payload_start = BatchPacket::FIXED_LEN + segments.len() + ROW;
                    assert!(
                        spy.reads
                            .borrow()
                            .iter()
                            .all(|range| range.end <= payload_start)
                    );
                    let frame = batch
                        .segments
                        .into_iter()
                        .next()
                        .unwrap()
                        .frames
                        .into_iter()
                        .next()
                        .unwrap();
                    let PayloadRef::Event { body, .. } = frame.payload else {
                        panic!("event")
                    };
                    let saved = body.into_bytes();
                    assert_eq!(
                        saved.as_ptr() as usize,
                        *spy.destinations.borrow().last().unwrap(),
                        "the source filled the final retained allocation"
                    );
                    Ok(saved)
                })
                .unwrap()
        })
        .unwrap();
        assert_eq!(saved.as_slice(), body);
        assert_eq!(spy.reads.borrow().last().unwrap().len(), body.len());
    }

    #[test]
    fn raw_row_validation_matches_reader_values_and_rejects_the_same_invalid_fields() {
        let bytes = BatchPacketArgs {
            version: 1,
            segment_count: 0,
            frame_count: 0,
            segments: &[],
            frames: &[],
            data: &[17; 16],
        }
        .encode()
        .unwrap();
        let spy = Spy {
            bytes: &bytes,
            reads: RefCell::new(Vec::new()),
            destinations: RefCell::new(Vec::new()),
        };
        BatchPacket::with_source(&spy, MAX, |packet| {
            let data = packet.data().unwrap();
            let check = |row: &[u8; ROW]| {
                let expected = parse_row(row, data).map(|frame| frame.wire_bound());
                assert_eq!(validate_row(row, data.len()), expected);
                expected
            };
            let mut row = [255; ROW];
            row[8] = 29;
            row[38] = 29;
            put_span(&mut row, 90, 0, 3);
            put_span(&mut row, 98, 3, 5);
            put_span(&mut row, 106, 8, 7);
            for (kind, expected) in [(0, 527), (1, 527), (2, 520), (3, 527), (4, 522)] {
                row[72] = kind;
                // Other payload kinds ignore the expiry flag and unused scalar
                // bytes, including nonzero padding in the principal slots.
                for flag in if kind == 0 {
                    &[0, 1][..]
                } else {
                    &[0, 1, 255][..]
                } {
                    row[81] = *flag;
                    assert_eq!(check(&row), Ok(expected));
                }
                for at in [90, 98, 106] {
                    for (start, length) in [(0, 0), (16, 0), (0, 16), (1, 15)] {
                        let mut changed = row;
                        put_span(&mut changed, at, start, length);
                        assert!(check(&changed).is_ok());
                    }
                    for (start, length) in [
                        (17, 0),
                        (16, 1),
                        (u32::MAX as usize, 0),
                        (u32::MAX as usize, 1),
                        (1, u32::MAX as usize),
                        (u32::MAX as usize, u32::MAX as usize),
                    ] {
                        let mut changed = row;
                        put_span(&mut changed, at, start, length);
                        assert_eq!(check(&changed), Err(Error::Bounds));
                    }
                }
            }
            for at in [8, 38] {
                for length in [30, 255] {
                    let mut changed = row;
                    changed[at] = length;
                    assert_eq!(check(&changed), Err(Error::Bounds));
                }
            }
            for kind in [5, 255] {
                let mut changed = row;
                changed[72] = kind;
                assert_eq!(check(&changed), Err(Error::Bounds));
            }
            for flag in [2, 255] {
                let mut changed = row;
                changed[72] = 0;
                changed[81] = flag;
                assert_eq!(check(&changed), Err(Error::Bounds));
            }
        })
        .unwrap();
        assert_eq!(
            spy.reads.borrow().len(),
            1,
            "row validation fetched no data"
        );
    }

    #[test]
    fn packed_rows_are_all_validated_before_receive_and_never_fetch_rejected_payloads() {
        for case in 0..7 {
            let mut rows = [0; ROW * 2];
            for (index, row) in rows.chunks_exact_mut(ROW).enumerate() {
                row[..8].copy_from_slice(&(index as u64 + 1).to_le_bytes());
                row[72] = 4;
                put_span(row, 106, 0, 4097);
            }
            // Every kind of malformed final row must reject before the consumer
            // can admit the valid first row, without fetching either payload.
            let last = &mut rows[ROW..];
            match case {
                0 => last[8] = 30,
                1 => last[38] = 30,
                2 => last[72] = 255,
                3 => {
                    last[72] = 0;
                    last[81] = 2;
                }
                4 => put_span(last, 90, 4098, 0),
                5 => put_span(last, 98, 0, 4098),
                6 => put_span(last, 106, u32::MAX as usize, 1),
                _ => unreachable!(),
            }
            let segments = [1, 0, 0, 0, 0, 2, 0, 0, 0];
            let bytes = BatchPacketArgs {
                version: 1,
                segment_count: 1,
                frame_count: 2,
                segments: &segments,
                frames: &rows,
                data: &[17; 4097],
            }
            .encode()
            .unwrap();
            let spy = Spy {
                bytes: &bytes,
                reads: RefCell::new(Vec::new()),
                destinations: RefCell::new(Vec::new()),
            };
            let result = BatchPacket::with_source(&spy, MAX, |packet| {
                BatchRef::from_packet(packet)
                    .unwrap()
                    .with_materialized::<()>(|_| panic!("invalid batch reached receive"))
            })
            .unwrap();
            assert!(result.is_err(), "invalid final row case {case}");
            assert!(
                spy.reads
                    .borrow()
                    .iter()
                    .all(|range| range.end <= BatchPacket::FIXED_LEN + segments.len() + rows.len())
            );
        }
    }

    #[test]
    fn packed_row_iteration_preserves_values_across_scratch_and_owned_buffer_sizes() {
        for count in [16usize, 17, 1024] {
            let mut rows = vec![0; ROW * count];
            for (index, row) in rows.chunks_exact_mut(ROW).enumerate() {
                row[..8].copy_from_slice(&(index as u64 + 1).to_le_bytes());
                row[72] = 4;
                row[73..81].copy_from_slice(&(index as u64 * 7).to_le_bytes());
            }
            let mut segments = [0; 9];
            segments[0] = 1;
            segments[5..].copy_from_slice(&(count as u32).to_le_bytes());
            let bytes = BatchPacketArgs {
                version: 1,
                segment_count: 1,
                frame_count: count as u32,
                segments: &segments,
                frames: &rows,
                data: &[],
            }
            .encode()
            .unwrap();
            let spy = Spy {
                bytes: &bytes,
                reads: RefCell::new(Vec::new()),
                destinations: RefCell::new(Vec::new()),
            };
            BatchPacket::with_source(&spy, MAX, |packet| {
                BatchRef::from_packet(packet)
                    .unwrap()
                    .with_materialized(|batch| {
                        let segment = batch.segments.into_iter().next().unwrap();
                        assert_eq!(segment.frames.len(), count);
                        assert_eq!(segment.frames.wire_bound(), 512 * count as u64);
                        assert_eq!(segment.frames.last_sequence(), Some(count as u64));
                        for (index, frame) in segment.frames.into_iter().enumerate() {
                            assert_eq!(frame.sequence, index as u64 + 1);
                            assert!(
                                matches!(frame.payload, PayloadRef::Event { id, body } if id == index as u64 * 7 && body.len() == 0)
                            );
                        }
                        Ok(())
                    })
                    .unwrap();
            })
            .unwrap();
            assert_eq!(spy.reads.borrow().len(), 3);
            assert_eq!(spy.reads.borrow().last().unwrap().len(), rows.len());
        }
    }
    #[test]
    fn ack_and_turn_contracts_keep_compact_sizes_and_reject_malformed_bytes() {
        assert_eq!(AckPacket::FIXED_LEN, 1);
        assert_eq!(TurnPacket::FIXED_LEN, 0);
        assert_eq!(TurnReply::FIXED_LEN, 1);
        let ack = Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: u64::MAX,
        }]);
        let bytes = encode_ack(&ack);
        assert_eq!(decode_ack(&bytes), Some(ack));
        let mut trailing = bytes;
        trailing.push(0);
        assert_eq!(decode_ack(&trailing), None);
        assert_eq!(decode_ack(&[255]), None);
        assert_eq!(decode_ack(&[1, 0]), None);
        assert!(encode_turn().is_empty());
        assert!(decode_turn(&encode_turn()));
        assert!(!decode_turn(&[0]));
        assert_eq!(encode_turn_reply(false), [0]);
        assert_eq!(encode_turn_reply(true), [1]);
        assert_eq!(decode_turn_reply(&encode_turn_reply(false)), Some(false));
        assert_eq!(decode_turn_reply(&[2]), None);
        assert_eq!(decode_turn_reply(&[0, 0]), None);
    }

    #[test]
    fn acknowledgement_response_capacity_covers_every_prefix_count() {
        let capacity = AckPacket::FIXED_LEN + 3 * (1 + std::mem::size_of::<u64>());
        for count in 0..=3 {
            let prefixes = Priority::ALL
                .into_iter()
                .take(count)
                .map(|priority| Prefix {
                    priority,
                    accepted: u64::MAX,
                })
                .collect();
            let ack = Acknowledgement::Accepted(prefixes);
            let bytes = encode_ack(&ack);
            assert!(bytes.len() <= capacity);
            assert_eq!(decode_ack(&bytes), Some(ack));
        }
        for reason in [
            Rejection::Unauthorized,
            Rejection::Version,
            Rejection::TooLarge,
        ] {
            let ack = Acknowledgement::Rejected(reason);
            let bytes = encode_ack(&ack);
            assert!(bytes.len() <= capacity);
            assert_eq!(decode_ack(&bytes), Some(ack));
        }
    }
}
