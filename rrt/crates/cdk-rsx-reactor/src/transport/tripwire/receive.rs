//! Receive-only capability for complete, validated packed descriptor rows.
//!
//! Construction stays in `with_materialized`: only after every external row,
//! principal tail and data boundary has passed validation can iteration consume
//! the bytes directly. No row owner or source-backed frame escapes its scoped
//! synchronous callback.
use super::*;

// These positions come from the same compiled declarations as typed row
// encoders/getters. Native fixtures pin each declaration index to its field name.
const REQUEST_EXPIRY: usize = RequestRow::SCALAR_OFFSETS[0].unwrap();
const REQUEST_EXPIRES_AT: usize = RequestRow::SCALAR_OFFSETS[1].unwrap();
const REQUEST_CALLER: usize = RequestRow::SCALAR_OFFSETS[2].unwrap();
const REQUEST_ISSUER: usize = RequestRow::SCALAR_OFFSETS[3].unwrap();
const REQUEST_OPERATION: usize = RequestRow::SCALAR_OFFSETS[4].unwrap();
const REQUEST_ROUTE: usize = RequestRow::SCALAR_OFFSETS[5].unwrap();
const REQUEST_BODY: usize = RequestRow::SCALAR_OFFSETS[6].unwrap();
const REPLY_ROUTE: usize = ReplyRow::SCALAR_OFFSETS[0].unwrap();
const REPLY_BODY: usize = ReplyRow::SCALAR_OFFSETS[1].unwrap();
const EXPIRED_ROUTE: usize = ExpiredRow::SCALAR_OFFSETS[0].unwrap();
const NOTIFY_CALLER: usize = NotifyRow::SCALAR_OFFSETS[0].unwrap();
const NOTIFY_ISSUER: usize = NotifyRow::SCALAR_OFFSETS[1].unwrap();
const NOTIFY_OPERATION: usize = NotifyRow::SCALAR_OFFSETS[2].unwrap();
const NOTIFY_ROUTE: usize = NotifyRow::SCALAR_OFFSETS[3].unwrap();
const NOTIFY_BODY: usize = NotifyRow::SCALAR_OFFSETS[4].unwrap();
const EVENT_BODY: usize = EventRow::SCALAR_OFFSETS[0].unwrap();

/// A segment whose complete descriptor and data geometry has been checked.
/// Private fields prevent other transport code from manufacturing this proof.
#[derive(Debug)]
pub(crate) struct ValidatedRows<'a> {
    rows: &'a [u8],
    layout: Layout,
    data: BytesView<'a, MAX>,
    data_start: usize,
    wire_bytes: u64,
    count: usize,
    last_sequence: Option<u64>,
}
impl ValidatedRows<'_> {
    pub(super) fn len(&self) -> usize {
        self.count
    }
    pub(super) fn wire_bound(&self) -> u64 {
        self.wire_bytes
    }
    pub(super) fn last_sequence(&self) -> Option<u64> {
        self.last_sequence
    }
}

pub(crate) struct RowsIter<'a> {
    rows: &'a [u8],
    layout: Layout,
    data: BytesView<'a, MAX>,
    cursor: usize,
}
impl<'a> IntoIterator for ValidatedRows<'a> {
    type Item = FrameRef<'a>;
    type IntoIter = RowsIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        RowsIter {
            rows: self.rows,
            layout: self.layout,
            data: self.data,
            cursor: self.data_start,
        }
    }
}
impl<'a> Iterator for RowsIter<'a> {
    type Item = FrameRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.rows.is_empty() {
            return None;
        }
        let row = self.rows;
        let layout = self.layout;
        let kind = row[layout.kind_at()];
        let prefix = layout.prefix(kind);
        let fields = &row[prefix..];
        let data = self.data;
        let start = self.cursor;
        let (payload, end, width) = match kind {
            0 => {
                let caller = fields[REQUEST_CALLER];
                let issuer = fields[REQUEST_ISSUER];
                let operation = u32_at(fields, REQUEST_OPERATION);
                let route = u32_at(fields, REQUEST_ROUTE);
                let body = u32_at(fields, REQUEST_BODY);
                let fixed = prefix + RequestRow::FIXED_LEN;
                (
                    PayloadRef::Request {
                        origin: row_origin(
                            row,
                            fixed,
                            caller,
                            issuer,
                            data_field(data, start, operation),
                        ),
                        id: layout.id(row),
                        route: data_field(data, operation as usize, route),
                        body: data_field(data, route as usize, body),
                        // Validation proved this byte has the boolean domain.
                        expires_at: (fields[REQUEST_EXPIRY] != 0)
                            .then(|| u64_at(fields, REQUEST_EXPIRES_AT)),
                    },
                    body,
                    fixed + usize::from(caller) + usize::from(issuer),
                )
            }
            1 => {
                let route = u32_at(fields, REPLY_ROUTE);
                let body = u32_at(fields, REPLY_BODY);
                (
                    PayloadRef::Response {
                        id: layout.id(row),
                        route: data_field(data, start, route),
                        outcome: OutcomeRef::Reply(data_field(data, route as usize, body)),
                    },
                    body,
                    prefix + ReplyRow::FIXED_LEN,
                )
            }
            2 => {
                let route = u32_at(fields, EXPIRED_ROUTE);
                (
                    PayloadRef::Response {
                        id: layout.id(row),
                        route: data_field(data, start, route),
                        outcome: OutcomeRef::Expired,
                    },
                    route,
                    prefix + ExpiredRow::FIXED_LEN,
                )
            }
            3 => {
                let caller = fields[NOTIFY_CALLER];
                let issuer = fields[NOTIFY_ISSUER];
                let operation = u32_at(fields, NOTIFY_OPERATION);
                let route = u32_at(fields, NOTIFY_ROUTE);
                let body = u32_at(fields, NOTIFY_BODY);
                let fixed = prefix + NotifyRow::FIXED_LEN;
                (
                    PayloadRef::Notify {
                        origin: row_origin(
                            row,
                            fixed,
                            caller,
                            issuer,
                            data_field(data, start, operation),
                        ),
                        route: data_field(data, operation as usize, route),
                        body: data_field(data, route as usize, body),
                    },
                    body,
                    fixed + usize::from(caller) + usize::from(issuer),
                )
            }
            4 => {
                let body = u32_at(fields, EVENT_BODY);
                (
                    PayloadRef::Event {
                        id: layout.id(row),
                        body: data_field(data, start, body),
                    },
                    body,
                    prefix + EventRow::FIXED_LEN,
                )
            }
            _ => unreachable!("validated peer row kind"),
        };
        self.rows = &row[width..];
        self.cursor = end as usize;
        Some(FrameRef {
            sequence: layout.sequence(row),
            required_reader: layout.reader(row),
            payload,
        })
    }
}

fn data_field<'a>(data: BytesView<'a, MAX>, start: usize, end: u32) -> ByteRef<'a> {
    // Source-window selection retains its checked public boundary. The private
    // row capability already proved the external cumulative-end ordering.
    ByteRef::Lazy(
        data.slice(start..end as usize)
            .expect("validated peer data range"),
    )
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

fn row_width(prefix: &[u8], kind: u8, layout: Layout) -> std::result::Result<usize, Error> {
    let fixed = prefix.len();
    let fields = &prefix[layout.prefix(kind)..];
    let lengths = match kind {
        0 => Some((fields[REQUEST_CALLER], fields[REQUEST_ISSUER])),
        3 => Some((fields[NOTIFY_CALLER], fields[NOTIFY_ISSUER])),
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

// The complete row (including its principal tails) is already range-checked.
// Advance the data cursor in wire order: no overlaps, holes or unused tail.
pub(super) fn validate_row_fields(
    row: &[u8],
    kind: u8,
    start: usize,
    data_len: usize,
    layout: Layout,
) -> std::result::Result<(u64, usize), Error> {
    let fields = &row[layout.prefix(kind)..];
    let ends: &[usize] = match kind {
        0 => {
            if fields[REQUEST_EXPIRY] > 1 {
                return Err(Error::Bounds);
            }
            &[REQUEST_OPERATION, REQUEST_ROUTE, REQUEST_BODY]
        }
        1 => &[REPLY_ROUTE, REPLY_BODY],
        2 => &[EXPIRED_ROUTE],
        3 => &[NOTIFY_OPERATION, NOTIFY_ROUTE, NOTIFY_BODY],
        4 => &[EVENT_BODY],
        _ => return Err(Error::Bounds),
    };
    let mut previous = start;
    for &at in ends {
        let end = u32_at(fields, at) as usize;
        if end < previous || end > data_len {
            return Err(Error::Bounds);
        }
        previous = end;
    }
    Ok((512 + (previous - start) as u64, previous))
}

impl BatchRef<'_> {
    pub(super) fn with_rows_materialized<R>(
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
            let mut last_row = None;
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
                last_row = Some(row);
                cursor = end;
            }
            let rows = &rows[start..cursor];
            segments.push(SegmentRef {
                priority,
                frames: FrameList::Packed(ValidatedRows {
                    rows,
                    layout: p.layout,
                    data: p.data,
                    data_start,
                    wire_bytes,
                    count,
                    last_sequence: last_row.map(|row| p.layout.sequence(row)),
                }),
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
            envelope: None,
        })
    }
}
