//! Frozen variant-shaped peer rows. Spans address the shared lazy data region.
#[cdk_rsx::tripwire::message]
pub(super) struct RequestRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    caller: [u8; 30],
    issuer: [u8; 30],
    id: u64,
    has_expiry: bool,
    expires_at: u64,
    operation_offset: u32,
    operation_length: u32,
    route_offset: u32,
    route_length: u32,
    body_offset: u32,
    body_length: u32,
}
const _: () = assert!(RequestRow::FIXED_LEN == 114);
#[cdk_rsx::tripwire::message]
pub(super) struct ReplyRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    route_offset: u32,
    route_length: u32,
    body_offset: u32,
    body_length: u32,
}
const _: () = assert!(ReplyRow::FIXED_LEN == 37);
#[cdk_rsx::tripwire::message]
pub(super) struct ExpiredRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    route_offset: u32,
    route_length: u32,
}
const _: () = assert!(ExpiredRow::FIXED_LEN == 29);
#[cdk_rsx::tripwire::message]
pub(super) struct NotifyRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    caller: [u8; 30],
    issuer: [u8; 30],
    operation_offset: u32,
    operation_length: u32,
    route_offset: u32,
    route_length: u32,
    body_offset: u32,
    body_length: u32,
}
const _: () = assert!(NotifyRow::FIXED_LEN == 97);
#[cdk_rsx::tripwire::message]
pub(super) struct EventRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    body_offset: u32,
    body_length: u32,
}
const _: () = assert!(EventRow::FIXED_LEN == 29);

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
    type Field = (&'static str, &'static str, Option<u32>, Option<u32>, u32);
    fn offsets(actual: &[Field], expected: &[(&str, u32)]) {
        assert_eq!(
            actual
                .iter()
                .map(|field| (field.0, field.2.expect("fixed scalar")))
                .collect::<Vec<_>>(),
            expected
        );
        assert!(actual.iter().all(|field| field.3.is_none()));
    }
    #[test]
    fn native_row_contracts_pin_every_raw_validation_position() {
        offsets(
            RequestRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("caller", 13),
                ("issuer", 43),
                ("id", 73),
                ("has_expiry", 81),
                ("expires_at", 82),
                ("operation_offset", 90),
                ("operation_length", 94),
                ("route_offset", 98),
                ("route_length", 102),
                ("body_offset", 106),
                ("body_length", 110),
            ],
        );
        offsets(
            ReplyRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("route_offset", 21),
                ("route_length", 25),
                ("body_offset", 29),
                ("body_length", 33),
            ],
        );
        offsets(
            ExpiredRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("route_offset", 21),
                ("route_length", 25),
            ],
        );
        offsets(
            NotifyRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("caller", 13),
                ("issuer", 43),
                ("operation_offset", 73),
                ("operation_length", 77),
                ("route_offset", 81),
                ("route_length", 85),
                ("body_offset", 89),
                ("body_length", 93),
            ],
        );
        offsets(
            EventRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("body_offset", 21),
                ("body_length", 25),
            ],
        );
    }
}
