use super::*;
use cdk_rsx::tripwire::{Error, Source};
use std::{cell::RefCell, ops::Range};

struct Spy<'a> {
    bytes: &'a [u8],
    copies: RefCell<Vec<Range<usize>>>,
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        output.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
        self.copies.borrow_mut().push(offset..end);
        Ok(())
    }
}
fn spy(bytes: &[u8]) -> Spy<'_> {
    Spy {
        bytes,
        copies: RefCell::new(Vec::new()),
    }
}
fn unhex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn typed_orders_match_owned_business_validation_for_zero_and_every_benchmark_count() {
    for count in [0, 1, 8, 32, 128] {
        let fixed = model::fixed_order(count, u64::MAX, false);
        let variable = model::variable_order(count, u64::MAX, false);
        assert_eq!(
            FixedOrder::with_slice(&encode_fixed(&fixed), model::MAX_REQUEST, validate_fixed)
                .unwrap(),
            model::validate_fixed(&fixed)
        );
        assert_eq!(
            VariableOrder::with_slice(
                &encode_variable(&variable),
                model::MAX_REQUEST,
                validate_variable
            )
            .unwrap(),
            model::validate_variable(&variable)
        );
    }
    let mut request = model::fixed_order(1, u64::MAX, false);
    request.items[0].sku = u64::MAX;
    request.items[0].quantity = 1;
    request.items[0].unit_price = u64::MAX;
    request.items[0].taxable = false;
    let result =
        FixedOrder::with_slice(&encode_fixed(&request), model::MAX_REQUEST, validate_fixed)
            .unwrap()
            .unwrap();
    assert_eq!(result.total, u64::MAX);
    assert_eq!(result.selected_sku, u64::MAX);
}

#[test]
fn early_budget_rejection_reads_only_the_outer_fixed_header() {
    for count in [0, 1, 128] {
        let bytes = encode_fixed(&model::fixed_order(count, 7, true));
        let source = spy(&bytes);
        assert_eq!(
            FixedOrder::with_source(&source, model::MAX_REQUEST, validate_fixed).unwrap(),
            Err(model::BUDGET)
        );
        assert_eq!(*source.copies.borrow(), vec![0..FixedOrder::FIXED_LEN]);
        let bytes = encode_variable(&model::variable_order(count, 7, true));
        let source = spy(&bytes);
        assert_eq!(
            VariableOrder::with_source(&source, model::MAX_REQUEST, validate_variable).unwrap(),
            Err(model::BUDGET)
        );
        assert_eq!(*source.copies.borrow(), vec![0..VariableOrder::FIXED_LEN]);
        let mut bytes = bytes.clone();
        bytes[VariableOrder::FIXED_LEN..].fill(255);
        let source = spy(&bytes);
        assert_eq!(
            VariableOrder::with_source(&source, model::MAX_REQUEST, validate_variable).unwrap(),
            Err(model::BUDGET)
        );
        assert_eq!(*source.copies.borrow(), vec![0..VariableOrder::FIXED_LEN]);
    }
}

#[test]
fn held_children_outlive_local_parent_views_and_stop_before_unrelated_trailers() {
    let original = model::variable_order(8, 17, false);
    let bytes = encode_variable(&original);
    let source = spy(&bytes);
    VariableOrder::with_source(&source, model::MAX_REQUEST, |parent| {
        let address = parent.address().unwrap();
        let item = {
            let items = parent.items().unwrap();
            items.get(7).unwrap().unwrap()
        };
        drop(parent);
        let mut city = [0; 64];
        let mut street = [0; 96];
        let mut label = [0; 64];
        let mut note = [0; 64];
        assert_eq!(
            address.city().unwrap().read_into(&mut city).unwrap(),
            original.address.city
        );
        assert_eq!(
            address.street().unwrap().read_into(&mut street).unwrap(),
            original.address.street
        );
        assert_eq!(
            item.label().unwrap().read_into(&mut label).unwrap(),
            original.items[7].label
        );
        assert_eq!(
            item.note().unwrap().read_into(&mut note).unwrap(),
            original.items[7].note
        );
        assert_eq!(item.quantity(), original.items[7].quantity);
    })
    .unwrap();
    assert!(source.copies.borrow().iter().all(|r| r.end <= bytes.len()));
}

#[test]
fn malformed_metadata_and_last_child_values_fail_without_a_validated_order() {
    for case in crate::packets::malformed_packets() {
        let bytes = unhex(&case.hex);
        let source = spy(&bytes);
        let result = if case.method == "order_fixed" {
            FixedOrder::with_source(&source, model::MAX_REQUEST, validate_fixed)
        } else {
            VariableOrder::with_source(&source, model::MAX_REQUEST, validate_variable)
        };
        match case.expected_code {
            None => assert!(result.is_err(), "{}", case.name),
            Some(code) => assert_eq!(result.unwrap(), Err(code), "{}", case.name),
        }
    }
}

#[test]
fn list_count_caps_and_directories_reject_before_any_child_header_read() {
    for variable in [false, true] {
        let mut bytes = if variable {
            encode_variable(&model::variable_order(3, 1, false))
        } else {
            encode_fixed(&model::fixed_order(3, 1, false))
        };
        let address_len = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        let list_start = 24 + address_len;
        bytes[list_start..list_start + 4].copy_from_slice(&129u32.to_le_bytes());
        let source = spy(&bytes);
        if variable {
            VariableOrder::with_source(&source, model::MAX_REQUEST, |request| {
                assert!(request.items().is_err())
            })
            .unwrap();
        } else {
            FixedOrder::with_source(&source, model::MAX_REQUEST, |request| {
                assert!(request.items().is_err())
            })
            .unwrap();
        }
        assert!(
            source
                .copies
                .borrow()
                .iter()
                .all(|range| range.end <= list_start + 4)
        );
    }
    let mut bytes = encode_variable(&model::variable_order(3, 1, false));
    let address_len = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
    let list_start = 24 + address_len;
    let first_end = u32::from_le_bytes(bytes[list_start + 4..list_start + 8].try_into().unwrap());
    bytes[list_start + 8..list_start + 12].copy_from_slice(&(first_end - 1).to_le_bytes());
    let source = spy(&bytes);
    VariableOrder::with_source(&source, model::MAX_REQUEST, |request| {
        assert!(request.items().is_err())
    })
    .unwrap();
    assert!(
        source
            .copies
            .borrow()
            .iter()
            .all(|range| range.end <= list_start + 12)
    );
}

#[test]
fn native_metadata_pins_the_independent_packet_mutations() {
    assert_eq!(FixedOrder::FIXED_LEN, 24);
    assert_eq!(VariableOrder::FIXED_LEN, 24);
    assert_eq!(Address::FIXED_LEN, 8);
    assert_eq!(FixedItem::FIXED_LEN, 21);
    assert_eq!(Line::FIXED_LEN, 25);
    for fields in [FixedOrder::FIELDS, VariableOrder::FIELDS] {
        let address = fields.iter().find(|field| field.0 == "address").unwrap();
        assert_eq!(address.2, None);
        assert_eq!(address.3, Some(20));
    }
    let city = Address::FIELDS
        .iter()
        .find(|field| field.0 == "city")
        .unwrap();
    assert_eq!(city.3, Some(4));
    assert_eq!(
        FixedItem::FIELDS
            .iter()
            .find(|field| field.0 == "taxable")
            .unwrap()
            .2,
        Some(20)
    );
    assert_eq!(
        Line::FIELDS
            .iter()
            .find(|field| field.0 == "taxable")
            .unwrap()
            .2,
        Some(20)
    );
}

#[cdk_rsx::tripwire::message]
struct Empty {}
#[cdk_rsx::tripwire::message]
struct EmptyItems {
    items: List<Empty, 128>,
}
#[test]
fn zero_width_records_keep_their_count_without_child_reads() {
    for count in [0, 1, 128] {
        let items: Vec<_> = (0..count).map(|_| EmptyArgs {}).collect();
        let bytes = EmptyItemsArgs { items: &items }.encode().unwrap();
        assert_eq!(bytes, (count as u32).to_le_bytes());
        let source = spy(&bytes);
        EmptyItems::with_source(&source, model::MAX_REQUEST, |request| {
            let items = request.items().unwrap();
            assert_eq!(items.len(), count);
            assert_eq!(items.is_empty(), count == 0);
            assert_eq!(items.iter().map(|item| item.unwrap()).count(), count);
            assert!(items.get(count).unwrap().is_none());
        })
        .unwrap();
        assert_eq!(*source.copies.borrow(), vec![0..4]);
    }
}

#[test]
fn fixed_item_direct_stride_has_an_independent_byte_vector_and_final_destination() {
    let item = FixedItemArgs {
        sku: u64::MAX,
        quantity: u32::MAX,
        unit_price: 1,
        taxable: true,
    };
    let args = FixedOrderArgs {
        request_id: 1,
        max_total: 2,
        selected: 0,
        address: AddressArgs {
            postal_code: 3,
            city: "a",
            street: "b",
        },
        items: &[item],
    };
    let mut destination = vec![17; args.encoded_len().unwrap() + 8];
    let encoded = args.encode_into(&mut destination).unwrap();
    let mut expected = Vec::new();
    expected.extend_from_slice(&1u64.to_le_bytes());
    expected.extend_from_slice(&2u64.to_le_bytes());
    expected.extend_from_slice(&0u32.to_le_bytes());
    expected.extend_from_slice(&10u32.to_le_bytes());
    expected.extend_from_slice(&3u32.to_le_bytes());
    expected.extend_from_slice(&1u32.to_le_bytes());
    expected.extend_from_slice(b"ab");
    expected.extend_from_slice(&1u32.to_le_bytes());
    expected.extend_from_slice(&u64::MAX.to_le_bytes());
    expected.extend_from_slice(&u32::MAX.to_le_bytes());
    expected.extend_from_slice(&1u64.to_le_bytes());
    expected.push(1);
    assert_eq!(encoded, expected);
    assert_eq!(&destination[expected.len()..], &[17; 8]);
}

#[test]
fn oversized_typed_args_reject_before_touching_the_final_destination() {
    let items: Vec<_> = (0..129)
        .map(|_| FixedItemArgs {
            sku: 1,
            quantity: 1,
            unit_price: 1,
            taxable: false,
        })
        .collect();
    let request = FixedOrderArgs {
        request_id: 1,
        max_total: u64::MAX,
        selected: 0,
        address: AddressArgs {
            postal_code: 1,
            city: "a",
            street: "b",
        },
        items: &items,
    };
    let mut destination = vec![0xa5; 4096];
    assert!(request.encoded_len().is_err());
    assert!(request.encode_into(&mut destination).is_err());
    assert!(destination.iter().all(|&byte| byte == 0xa5));
}
