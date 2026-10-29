//! Fresh packed peer rows: exact principal tails and cumulative shared-data ends.
#[cdk_rsx::tripwire::message]
pub(super) struct RequestRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    has_expiry: bool,
    expires_at: u64,
    caller_length: u8,
    issuer_length: u8,
    operation_end: u32,
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(RequestRow::FIXED_LEN == 44);
#[cdk_rsx::tripwire::message]
pub(super) struct ReplyRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(ReplyRow::FIXED_LEN == 29);
#[cdk_rsx::tripwire::message]
pub(super) struct ExpiredRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    route_end: u32,
}
const _: () = assert!(ExpiredRow::FIXED_LEN == 25);
#[cdk_rsx::tripwire::message]
pub(super) struct NotifyRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    caller_length: u8,
    issuer_length: u8,
    operation_end: u32,
    route_end: u32,
    body_end: u32,
}
const _: () = assert!(NotifyRow::FIXED_LEN == 27);
#[cdk_rsx::tripwire::message]
pub(super) struct EventRow {
    sequence: u64,
    required_reader: u32,
    kind: u8,
    id: u64,
    body_end: u32,
}
const _: () = assert!(EventRow::FIXED_LEN == 25);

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
                ("id", 13),
                ("has_expiry", 21),
                ("expires_at", 22),
                ("caller_length", 30),
                ("issuer_length", 31),
                ("operation_end", 32),
                ("route_end", 36),
                ("body_end", 40),
            ],
        );
        offsets(
            ReplyRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("route_end", 21),
                ("body_end", 25),
            ],
        );
        offsets(
            ExpiredRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("route_end", 21),
            ],
        );
        offsets(
            NotifyRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("caller_length", 13),
                ("issuer_length", 14),
                ("operation_end", 15),
                ("route_end", 19),
                ("body_end", 23),
            ],
        );
        offsets(
            EventRow::FIELDS,
            &[
                ("sequence", 0),
                ("required_reader", 8),
                ("kind", 12),
                ("id", 13),
                ("body_end", 21),
            ],
        );
    }
}
