//! Packed peer rows with batch-selected full-domain unsigned integer widths.
//! Width codes select 1, 2, 4 or 8 little-endian bytes; no integer domain narrows.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Layout {
    sequence: usize,
    reader: usize,
    id: usize,
}
impl Layout {
    pub fn new(sequence: u64, reader: u32, id: u64) -> Self {
        fn width(value: u64) -> usize {
            match value {
                0..=0xff => 1,
                0x100..=0xffff => 2,
                0x1_0000..=0xffff_ffff => 4,
                _ => 8,
            }
        }
        Self {
            sequence: width(sequence),
            reader: width(u64::from(reader)),
            id: width(id),
        }
    }
    pub fn from_byte(code: u8) -> Option<Self> {
        if code & 0xc0 != 0 || (code >> 2) & 3 == 3 {
            return None;
        }
        Some(Self {
            sequence: 1 << (code & 3),
            reader: 1 << ((code >> 2) & 3),
            id: 1 << ((code >> 4) & 3),
        })
    }
    pub fn to_byte(self) -> u8 {
        self.sequence.trailing_zeros() as u8
            | (self.reader.trailing_zeros() as u8) << 2
            | (self.id.trailing_zeros() as u8) << 4
    }
    pub fn kind_at(self) -> usize {
        self.sequence + self.reader
    }
    pub fn prefix(self, kind: u8) -> usize {
        self.kind_at() + 1 + if kind == 3 { 0 } else { self.id }
    }
    pub fn sequence(self, row: &[u8]) -> u64 {
        read(&row[..self.sequence])
    }
    pub fn reader(self, row: &[u8]) -> u32 {
        read(&row[self.sequence..self.kind_at()]) as u32
    }
    pub fn id(self, row: &[u8]) -> u64 {
        read(&row[self.kind_at() + 1..self.prefix(0)])
    }
    pub fn write(self, row: &mut [u8], sequence: u64, reader: u32, kind: u8, id: u64) {
        row[..self.sequence].copy_from_slice(&sequence.to_le_bytes()[..self.sequence]);
        row[self.sequence..self.kind_at()].copy_from_slice(&reader.to_le_bytes()[..self.reader]);
        row[self.kind_at()] = kind;
        if kind != 3 {
            row[self.kind_at() + 1..self.prefix(kind)]
                .copy_from_slice(&id.to_le_bytes()[..self.id]);
        }
    }
}
fn read(bytes: &[u8]) -> u64 {
    match bytes.len() {
        1 => u64::from(bytes[0]),
        2 => u64::from(u16::from_le_bytes(bytes.try_into().unwrap())),
        4 => u64::from(u32::from_le_bytes(bytes.try_into().unwrap())),
        8 => u64::from_le_bytes(bytes.try_into().unwrap()),
        _ => unreachable!("validated batch integer width"),
    }
}

#[cdk_rsx::tripwire::message]
pub(super) struct RequestRow {
    has_expiry: bool,
    expires_at: u64,
    caller_length: u8,
    issuer_length: u8,
    operation_end: u32,
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(RequestRow::FIXED_LEN == 23);
#[cdk_rsx::tripwire::message]
pub(super) struct ReplyRow {
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(ReplyRow::FIXED_LEN == 8);
#[cdk_rsx::tripwire::message]
pub(super) struct ExpiredRow {
    route_end: u32,
}
const _: () = assert!(ExpiredRow::FIXED_LEN == 4);
#[cdk_rsx::tripwire::message]
pub(super) struct NotifyRow {
    caller_length: u8,
    issuer_length: u8,
    operation_end: u32,
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(NotifyRow::FIXED_LEN == 14);
#[cdk_rsx::tripwire::message]
pub(super) struct EventRow {
    body_end: u32,
}
const _: () = assert!(EventRow::FIXED_LEN == 4);

pub(super) fn length(kind: u8) -> Option<usize> {
    Some(match kind {
        0 => RequestRow::FIXED_LEN,
        1 => ReplyRow::FIXED_LEN,
        2 => ExpiredRow::FIXED_LEN,
        3 => NotifyRow::FIXED_LEN,
        4 => EventRow::FIXED_LEN,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_width_code_has_one_bounded_layout() {
        let mut admitted = 0;
        for code in 0..=u8::MAX {
            let Some(layout) = Layout::from_byte(code) else {
                continue;
            };
            admitted += 1;
            assert_eq!(layout.to_byte(), code);
            assert!([1, 2, 4, 8].contains(&layout.sequence));
            assert!([1, 2, 4].contains(&layout.reader));
            assert!([1, 2, 4, 8].contains(&layout.id));
        }
        assert_eq!(admitted, 4 * 3 * 4);
    }
    #[test]
    fn typed_variant_contracts_pin_every_raw_validation_position() {
        type Field = (&'static str, &'static str, Option<u32>, Option<u32>, u32);
        fn offsets(actual: &[Field], scalar_offsets: &[Option<usize>], expected: &[(&str, u32)]) {
            assert_eq!(
                actual
                    .iter()
                    .map(|f| (f.0, f.2.expect("fixed field")))
                    .collect::<Vec<_>>(),
                expected
            );
            assert!(actual.iter().all(|f| f.3.is_none()));
            assert_eq!(
                scalar_offsets,
                actual
                    .iter()
                    .map(|f| f.2.map(|offset| offset as usize))
                    .collect::<Vec<_>>()
            );
        }
        offsets(
            RequestRow::FIELDS,
            &RequestRow::SCALAR_OFFSETS,
            &[
                ("has_expiry", 0),
                ("expires_at", 1),
                ("caller_length", 9),
                ("issuer_length", 10),
                ("operation_end", 11),
                ("route_end", 15),
                ("body_end", 19),
            ],
        );
        offsets(
            ReplyRow::FIELDS,
            &ReplyRow::SCALAR_OFFSETS,
            &[("route_end", 0), ("body_end", 4)],
        );
        offsets(
            ExpiredRow::FIELDS,
            &ExpiredRow::SCALAR_OFFSETS,
            &[("route_end", 0)],
        );
        offsets(
            NotifyRow::FIELDS,
            &NotifyRow::SCALAR_OFFSETS,
            &[
                ("caller_length", 0),
                ("issuer_length", 1),
                ("operation_end", 2),
                ("route_end", 6),
                ("body_end", 10),
            ],
        );
        offsets(
            EventRow::FIELDS,
            &EventRow::SCALAR_OFFSETS,
            &[("body_end", 0)],
        );
    }
}
