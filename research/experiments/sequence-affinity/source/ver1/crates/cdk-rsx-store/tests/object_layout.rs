#![cfg(feature = "derive")]

use cdk_rsx_store::codec::{BoundedBytes, BoundedString, FixedCodec, object, to_bytes};
use cdk_rsx_store::{Codec, Error, Persistent, Result};

fn object_bytes<T: Codec>(value: &T) -> Vec<u8> {
    // Start dirty so every deterministic padding assertion also verifies reuse
    // of an existing allocation rather than relying on zero-filled allocation.
    let mut bytes = vec![0xa5; T::OBJECT_SIZE.expect("fixed object layout")];
    value.encode_object(&mut bytes).unwrap();
    bytes
}

#[derive(Debug, PartialEq, Persistent)]
struct Ordered {
    a: u8,
    b: u64,
    c: u16,
}

#[derive(Debug, PartialEq, Persistent)]
struct Empty {}

#[derive(Debug, PartialEq, Persistent)]
struct Reordered {
    c: u16,
    a: u8,
    b: u64,
}

#[derive(Debug, PartialEq, Persistent)]
struct Nested<T> {
    child: T,
    enabled: bool,
}

#[derive(Debug, PartialEq, Persistent)]
struct WithName {
    a: BoundedString<5>,
    b: u64,
}

#[derive(Debug, PartialEq, Persistent)]
enum State {
    Ready(u64),
    Waiting,
}

#[derive(Debug, PartialEq, Persistent)]
enum ReorderedState {
    Waiting,
    Ready(u64),
}

#[derive(Debug, PartialEq, Persistent)]
#[persistent(transparent)]
struct Opaque {
    inner: WithName,
}

#[derive(Debug, PartialEq)]
struct Variable(BoundedBytes<7>);

impl Codec for Variable {
    const SCHEMA: u64 = 7;
    const MAX_SIZE: usize = 7;
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, bytes: &mut Vec<u8>) -> Result<()> {
        self.0.encode(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(BoundedBytes::decode(bytes)?))
    }
}

// Identical ordinary byte contract, but different explicit object alignment.
// An ancestor must incorporate the object ABI, not only the transport codec.
#[derive(Debug, PartialEq)]
struct Aligned<const ALIGN: usize>(u64);

impl<const ALIGN: usize> Codec for Aligned<ALIGN> {
    const SCHEMA: u64 = u64::SCHEMA;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const OBJECT_ALIGN: usize = ALIGN;
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, bytes: &mut Vec<u8>) -> Result<()> {
        self.0.encode(bytes)
    }

    fn encode_fixed(&self, bytes: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
}

impl<const ALIGN: usize> FixedCodec for Aligned<ALIGN> {
    const SIZE: usize = 8;
}

#[derive(Debug, PartialEq)]
struct ThreeBytes([u8; 3]);

impl Codec for ThreeBytes {
    const SCHEMA: u64 = 310;
    const MAX_SIZE: usize = 3;
    const FIXED_SIZE: Option<usize> = Some(3);
    const OBJECT_ALIGN: usize = 4;
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, bytes: &mut Vec<u8>) -> Result<()> {
        self.0.encode(bytes)
    }

    fn encode_fixed(&self, bytes: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(<[u8; 3]>::decode(bytes)?))
    }
}

impl FixedCodec for ThreeBytes {
    const SIZE: usize = 3;
}

#[test]
fn layout_is_const_evaluated_and_accounts_for_alignment() {
    const LAYOUT: object::ObjectLayout<3> =
        object::record_layout([(Some(1), 1), (Some(8), 8), (Some(2), 2)]);
    assert_eq!(LAYOUT.offsets, [0, 8, 16]);
    assert_eq!(LAYOUT.size, Some(24));
    assert_eq!(LAYOUT.align, 8);

    const EMPTY: object::ObjectLayout<0> = object::record_layout([]);
    assert_eq!(EMPTY.size, Some(0));
    assert_eq!(EMPTY.align, 1);

    const VARIABLE: object::ObjectLayout<2> = object::record_layout([(Some(8), 8), (None, 1)]);
    assert_eq!(VARIABLE.size, None);
}

#[test]
fn record_objects_have_compiled_offsets_without_per_field_framing() {
    let value = Ordered {
        a: 0x17,
        b: 0x0807_0605_0403_0201,
        c: 0x1122,
    };
    assert_eq!(Ordered::OBJECT_SIZE, Some(24));
    assert_eq!(Ordered::OBJECT_ALIGN, 8);
    let bytes = object_bytes(&value);
    assert_eq!(bytes[0], 0x17);
    assert_eq!(&bytes[1..8], &[0; 7]);
    assert_eq!(&bytes[8..16], &[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(&bytes[16..18], &[0x22, 0x11]);
    assert_eq!(&bytes[18..24], &[0; 6]);
    assert!(to_bytes(&value).unwrap().len() > bytes.len());
    assert_eq!(Ordered::decode_object(&bytes).unwrap(), value);
}

#[test]
fn field_reordering_and_rust_type_names_do_not_change_object_identity() {
    let first = Ordered { a: 1, b: 2, c: 3 };
    let second = Reordered { c: 3, a: 1, b: 2 };
    assert_eq!(Ordered::OBJECT_CONTRACT, Reordered::OBJECT_CONTRACT);
    assert_eq!(Ordered::OBJECT_SIZE, Reordered::OBJECT_SIZE);
    assert_eq!(object_bytes(&first), object_bytes(&second));
    assert_eq!(
        Reordered::decode_object(&object_bytes(&first)).unwrap(),
        second
    );
    assert_eq!(
        Nested::<Ordered>::OBJECT_CONTRACT,
        Nested::<Reordered>::OBJECT_CONTRACT
    );
}

#[test]
fn record_decode_rejects_wrong_extent_and_ignores_nonsemantic_padding() {
    let value = Ordered { a: 1, b: 2, c: 3 };
    let mut bytes = object_bytes(&value);
    assert!(Ordered::decode_object(&bytes[..bytes.len() - 1]).is_err());
    bytes.push(0);
    assert!(Ordered::decode_object(&bytes).is_err());
    bytes.pop();
    bytes[1..8].fill(0xff);
    bytes[18..24].fill(0xff);
    assert_eq!(Ordered::decode_object(&bytes).unwrap(), value);
}

#[test]
fn bounded_text_object_uses_utf8_byte_length_and_clears_unused_capacity() {
    let text = BoundedString::<5>::new("é!").unwrap();
    assert_eq!(BoundedString::<5>::OBJECT_SIZE, Some(9));
    assert_eq!(BoundedString::<5>::OBJECT_ALIGN, 4);
    let bytes = object_bytes(&text);
    assert_eq!(&bytes[..4], &3u32.to_le_bytes());
    assert_eq!(&bytes[4..7], "é!".as_bytes());
    assert_eq!(&bytes[7..], &[0; 2]);
    assert_eq!(BoundedString::<5>::decode_object(&bytes).unwrap(), text);

    let mut reused = object_bytes(&BoundedString::<5>::new("abcde").unwrap());
    BoundedString::<5>::new("x")
        .unwrap()
        .encode_object(&mut reused)
        .unwrap();
    assert_eq!(&reused[5..], &[0; 4]);
}

#[test]
fn bounded_object_decoders_reject_lengths_utf8_and_wrong_extent() {
    let mut bytes = object_bytes(&BoundedString::<5>::new("ok").unwrap());
    bytes[..4].copy_from_slice(&6u32.to_le_bytes());
    assert!(BoundedString::<5>::decode_object(&bytes).is_err());
    bytes[..4].copy_from_slice(&1u32.to_le_bytes());
    bytes[4] = 0xff;
    assert!(BoundedString::<5>::decode_object(&bytes).is_err());
    assert!(BoundedString::<5>::decode_object(&bytes[..8]).is_err());

    let mut bytes = object_bytes(&BoundedBytes::<5>::new([0xff, 0]).unwrap());
    assert_eq!(&bytes[..6], &[2, 0, 0, 0, 0xff, 0]);
    assert_eq!(&bytes[6..], &[0; 3]);
    bytes[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(BoundedBytes::<5>::decode_object(&bytes).is_err());

    assert_eq!(object_bytes(&BoundedString::<0>::new("").unwrap()), [0; 4]);
    assert_eq!(object_bytes(&BoundedBytes::<0>::new([]).unwrap()), [0; 4]);
}

#[test]
fn large_bounded_values_keep_variable_storage_instead_of_reserving_the_bound() {
    type Inline = BoundedBytes<{ object::INLINE_BYTES_LIMIT }>;
    type Larger = BoundedBytes<{ object::INLINE_BYTES_LIMIT + 1 }>;
    assert_eq!(Inline::OBJECT_SIZE, Some(4 + object::INLINE_BYTES_LIMIT));
    assert_eq!(Larger::OBJECT_SIZE, None);
    assert_eq!(Nested::<Larger>::OBJECT_SIZE, None);
    let value = Larger::new([1, 2, 3]).unwrap();
    let stored = object::with_encoded(&value, |bytes| Ok(bytes.to_vec())).unwrap();
    assert_eq!(stored, [1, 2, 3]);
    assert_eq!(object::decode::<Larger>(&stored).unwrap(), value);
}

#[test]
fn nested_bounded_field_reserves_its_capacity_and_aligns_following_field() {
    let small = WithName {
        a: BoundedString::new("x").unwrap(),
        b: 99,
    };
    let full = WithName {
        a: BoundedString::new("abcde").unwrap(),
        b: 99,
    };
    assert_eq!(WithName::OBJECT_SIZE, Some(24));
    let short_bytes = object_bytes(&small);
    let full_bytes = object_bytes(&full);
    assert_eq!(&short_bytes[9..16], &[0; 7]);
    assert_eq!(&full_bytes[9..16], &[0; 7]);
    assert_eq!(&short_bytes[16..], &99u64.to_le_bytes());
    assert_eq!(&short_bytes[16..], &full_bytes[16..]);
    assert_eq!(WithName::decode_object(&short_bytes).unwrap(), small);
}

#[test]
fn option_has_a_fixed_object_extent_and_rejects_unknown_tags() {
    assert_eq!(Option::<u64>::OBJECT_SIZE, Some(16));
    assert_eq!(Option::<u64>::OBJECT_ALIGN, 8);
    let some = object_bytes(&Some(77u64));
    assert_eq!(some[0], 1);
    assert_eq!(&some[1..8], &[0; 7]);
    assert_eq!(&some[8..], &77u64.to_le_bytes());
    assert_eq!(Option::<u64>::decode_object(&some).unwrap(), Some(77));
    let none = object_bytes(&None::<u64>);
    assert_eq!(none, [0; 16]);
    assert_eq!(Option::<u64>::decode_object(&none).unwrap(), None);
    let mut bad = some;
    bad[0] = 2;
    assert!(Option::<u64>::decode_object(&bad).is_err());
    bad[..4].copy_from_slice(&256u32.to_le_bytes());
    assert!(Option::<u64>::decode_object(&bad).is_err());
    assert!(Option::<u64>::decode_object(&bad[..15]).is_err());

    let mut none = object_bytes(&None::<bool>);
    none[4] = 0xff;
    assert_eq!(Option::<bool>::decode_object(&none).unwrap(), None);
}

#[test]
fn enum_ordinals_are_compiled_from_name_order_and_payloads_are_aligned() {
    assert_eq!(State::OBJECT_SIZE, Some(16));
    assert_eq!(State::OBJECT_ALIGN, 8);
    assert_eq!(State::OBJECT_CONTRACT, ReorderedState::OBJECT_CONTRACT);
    let ready = object_bytes(&State::Ready(42));
    assert_eq!(&ready[..4], &0u32.to_le_bytes());
    assert_eq!(&ready[4..8], &[0; 4]);
    assert_eq!(&ready[8..], &42u64.to_le_bytes());
    assert_eq!(ready, object_bytes(&ReorderedState::Ready(42)));
    assert_eq!(
        ReorderedState::decode_object(&ready).unwrap(),
        ReorderedState::Ready(42)
    );
    let waiting = object_bytes(&State::Waiting);
    assert_eq!(&waiting[..4], &1u32.to_le_bytes());
    assert_eq!(&waiting[4..], &[0; 12]);
    assert_eq!(State::decode_object(&waiting).unwrap(), State::Waiting);
    let mut bad = waiting;
    bad[..4].copy_from_slice(&2u32.to_le_bytes());
    assert!(State::decode_object(&bad).is_err());
    assert!(State::decode_object(&bad[..15]).is_err());
}

#[test]
fn object_contract_includes_alignment_and_recursive_child_object_abi() {
    assert_eq!(Aligned::<4>::CONTRACT, Aligned::<8>::CONTRACT);
    assert_eq!(Aligned::<4>::OBJECT_SIZE, Aligned::<8>::OBJECT_SIZE);
    assert_ne!(Aligned::<4>::OBJECT_CONTRACT, Aligned::<8>::OBJECT_CONTRACT);
    assert_eq!(
        Nested::<Aligned<4>>::CONTRACT,
        Nested::<Aligned<8>>::CONTRACT
    );
    assert_ne!(
        Nested::<Aligned<4>>::OBJECT_CONTRACT,
        Nested::<Aligned<8>>::OBJECT_CONTRACT
    );
    assert_ne!(
        Option::<Aligned<4>>::OBJECT_CONTRACT,
        Option::<Aligned<8>>::OBJECT_CONTRACT
    );
    assert_ne!(
        <(Aligned<4>,)>::OBJECT_CONTRACT,
        <(Aligned<8>,)>::OBJECT_CONTRACT
    );
    assert_ne!(
        <[Aligned<4>; 2]>::OBJECT_CONTRACT,
        <[Aligned<8>; 2]>::OBJECT_CONTRACT
    );
}

#[test]
fn tuple_objects_use_positional_offsets_and_validate_each_member() {
    type Value = (u8, u64, bool);
    let value: Value = (7, 99, true);
    assert_eq!(Value::OBJECT_SIZE, Some(24));
    assert_eq!(Value::OBJECT_ALIGN, 8);
    let mut bytes = object_bytes(&value);
    assert_eq!(bytes[0], 7);
    assert_eq!(&bytes[1..8], &[0; 7]);
    assert_eq!(&bytes[8..16], &99u64.to_le_bytes());
    assert_eq!(bytes[16], 1);
    assert_eq!(&bytes[17..24], &[0; 7]);
    assert_eq!(Value::decode_object(&bytes).unwrap(), value);
    bytes[16] = 2;
    assert!(Value::decode_object(&bytes).is_err());
    assert_eq!(<(Variable, u64)>::OBJECT_SIZE, None);
}

#[test]
fn array_objects_pad_each_element_stride_and_ignore_nonsemantic_padding() {
    type Value = [ThreeBytes; 2];
    let value = [ThreeBytes([1, 2, 3]), ThreeBytes([4, 5, 6])];
    assert_eq!(Value::OBJECT_SIZE, Some(8));
    assert_eq!(Value::OBJECT_ALIGN, 4);
    let mut bytes = object_bytes(&value);
    assert_eq!(bytes, [1, 2, 3, 0, 4, 5, 6, 0]);
    assert_eq!(Value::decode_object(&bytes).unwrap(), value);
    bytes[3] = 0xff;
    bytes[7] = 0xff;
    assert_eq!(Value::decode_object(&bytes).unwrap(), value);
    assert!(Value::decode_object(&bytes[..7]).is_err());
    assert_eq!(<[(); 3]>::OBJECT_SIZE, Some(0));
    assert_eq!(<[(); 3]>::decode_object(&[]).unwrap(), [(); 3]);
}

#[test]
fn transparent_wrappers_forward_the_entire_object_contract_and_bytes() {
    let wrapped = Opaque {
        inner: WithName {
            a: BoundedString::new("hello").unwrap(),
            b: 17,
        },
    };
    assert_eq!(Opaque::OBJECT_SIZE, WithName::OBJECT_SIZE);
    assert_eq!(Opaque::OBJECT_ALIGN, WithName::OBJECT_ALIGN);
    assert_eq!(Opaque::OBJECT_CONTRACT, WithName::OBJECT_CONTRACT);
    assert_eq!(object_bytes(&wrapped), object_bytes(&wrapped.inner));
    assert_eq!(
        Opaque::decode_object(&object_bytes(&wrapped)).unwrap(),
        wrapped
    );
}

#[test]
fn custom_variable_codecs_keep_the_bounded_framed_fallback() {
    assert_eq!(Variable::OBJECT_SIZE, None);
    assert_eq!(Nested::<Variable>::OBJECT_SIZE, None);
    assert_eq!(Option::<Variable>::OBJECT_SIZE, None);
    let value = Nested {
        child: Variable(BoundedBytes::new([1, 2, 3]).unwrap()),
        enabled: true,
    };
    let bytes = to_bytes(&value).unwrap();
    assert_eq!(Nested::<Variable>::decode(&bytes).unwrap(), value);
    assert!(matches!(
        value.encode_object(&mut [0; 64]),
        Err(Error::Codec(_))
    ));
    assert!(Nested::<Variable>::decode_object(&bytes).is_err());
}

#[test]
fn scalar_values_validate_their_encoding_inside_objects() {
    assert_eq!(u128::OBJECT_ALIGN, 8);
    assert_eq!(object_bytes(&0x0102u16), [2, 1]);
    assert_eq!(object_bytes(&true), [1]);
    assert!(bool::decode_object(&[2]).is_err());
    assert!(u64::decode_object(&[0; 7]).is_err());
    assert!(7u64.encode_object(&mut [0; 9]).is_err());
    let mut record = object_bytes(&Nested {
        child: 1u64,
        enabled: true,
    });
    // Locate the boolean by re-encoding false, independently of field order.
    let false_record = object_bytes(&Nested {
        child: 1u64,
        enabled: false,
    });
    let boolean = record
        .iter()
        .zip(&false_record)
        .position(|(a, b)| a != b)
        .unwrap();
    record[boolean] = 2;
    assert!(Nested::<u64>::decode_object(&record).is_err());
}

#[test]
fn empty_records_and_unit_variants_have_explicit_zero_sized_payloads() {
    assert_eq!(Empty::OBJECT_SIZE, Some(0));
    assert_eq!(Empty::OBJECT_ALIGN, 1);
    assert_eq!(object_bytes(&Empty {}), []);
    assert_eq!(Empty::decode_object(&[]).unwrap(), Empty {});
    assert!(Empty::decode_object(&[0]).is_err());
    assert_eq!(Option::<()>::OBJECT_SIZE, Some(4));
    assert_eq!(object_bytes(&None::<()>), [0, 0, 0, 0]);
    assert_eq!(object_bytes(&Some(())), [1, 0, 0, 0]);
    assert_eq!(
        Option::<()>::decode_object(&[1, 0, 0, 0]).unwrap(),
        Some(())
    );
}
