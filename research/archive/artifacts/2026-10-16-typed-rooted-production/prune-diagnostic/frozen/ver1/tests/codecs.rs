use cdk_rsx_store::codec::{BoundedBytes, BoundedString, FixedCodec, to_bytes};
use cdk_rsx_store::{Codec, Error, Persistent, Record, ResourceId};

#[derive(Debug, PartialEq, Persistent)]
struct Fixture {
    counter: u32,
    enabled: bool,
}

#[derive(Debug, PartialEq, Persistent)]
struct TypeRenamedAndReordered {
    enabled: bool,
    counter: u32,
}

#[derive(Debug, PartialEq, Persistent)]
struct FieldRenamed {
    counter: u32,
    active: bool,
}

#[derive(Debug, PartialEq, Persistent)]
struct Nested<T> {
    name: BoundedString<16>,
    payload: T,
    links: Option<(ResourceId, [ResourceId; 2])>,
}

#[derive(Debug, PartialEq, Persistent)]
struct Empty {}

#[derive(Debug, PartialEq, Persistent)]
enum Phase<T> {
    Waiting(T),
    Ready,
}

#[derive(Debug, PartialEq, Persistent)]
enum TypeRenamedPhase<T> {
    Ready,
    Waiting(T),
}

#[derive(Debug, PartialEq, Persistent)]
enum VariantRenamedPhase<T> {
    Available,
    Pending(T),
}

#[derive(Debug, PartialEq, Persistent)]
enum Switch {
    Off,
    On,
}

// Independently calculated from the frozen specification: UTF-8 label IDs use
// h = h*223 + byte modulo 2^32; the record schema uses FNV-1a64 and LE64 mixing
// of structural-record domain, member count, then sorted ID/name hash/type schema.
// counter=492416764 precedes enabled=2117141633, irrespective of source order.
const FIXTURE_BYTES: &[u8] = &[
    0x67, 0xca, 0xd5, 0xe3, 0x53, 0xc3, 0x71, 0x65, 0x02, 0x00, 0x00, 0x00, 0xfc, 0xae, 0x59, 0x1d,
    0x04, 0x00, 0x00, 0x00, 0x78, 0x56, 0x34, 0x12, 0x81, 0x04, 0x31, 0x7e, 0x01, 0x00, 0x00, 0x00,
    0x01,
];

// Codec fixtures may decode durable handles; application code cannot mint them.
fn resource_fixture(slot: u64, serial: u64) -> ResourceId {
    let mut bytes = [0x5a; 32];
    bytes[16..24].copy_from_slice(&slot.to_le_bytes());
    bytes[24..32].copy_from_slice(&serial.to_le_bytes());
    ResourceId::decode(&bytes).unwrap()
}

#[test]
fn frozen_fixture_is_canonical_and_independent_of_rust_field_order() {
    let original = Fixture {
        counter: 0x12345678,
        enabled: true,
    };
    assert_eq!(Fixture::SCHEMA, 0x6571c353e3d5ca67);
    assert_eq!(Fixture::MAX_SIZE, FIXTURE_BYTES.len());
    assert_eq!(to_bytes(&original).unwrap(), FIXTURE_BYTES);
    assert_eq!(Fixture::decode(FIXTURE_BYTES).unwrap(), original);
    assert_eq!(TypeRenamedAndReordered::SCHEMA, Fixture::SCHEMA);
    let renamed = TypeRenamedAndReordered {
        enabled: true,
        counter: 0x12345678,
    };
    assert_eq!(to_bytes(&renamed).unwrap(), FIXTURE_BYTES);
    let schema = Fixture::schema();
    assert_eq!(schema.fingerprint, Fixture::SCHEMA);
    assert_eq!(
        schema
            .fields
            .iter()
            .map(|field| field.tag)
            .collect::<Vec<_>>(),
        [492_416_764, 2_117_141_633]
    );
    assert_eq!(schema.fields[0].name, "counter");
}

#[test]
fn field_names_are_schema_identity_and_raw_identifiers_use_the_plain_name() {
    assert_ne!(FieldRenamed::SCHEMA, Fixture::SCHEMA);
    assert_eq!(
        FieldRenamed::decode(FIXTURE_BYTES),
        Err(Error::SchemaMismatch)
    );

    #[derive(Debug, PartialEq, Persistent)]
    struct RawIdentifier {
        r#type: u8,
    }
    let schema = RawIdentifier::schema();
    assert_eq!(schema.fields[0].name, "type");
    assert_eq!(schema.fields[0].tag, 1_292_432_058);
    let value = RawIdentifier { r#type: 77 };
    let bytes = to_bytes(&value).unwrap();
    assert_eq!(&bytes[12..16], &1_292_432_058u32.to_le_bytes());
    assert_eq!(RawIdentifier::decode(&bytes).unwrap(), value);
}

#[test]
fn colliding_logical_ids_in_separate_schemas_cannot_alias_field_names() {
    #[derive(Debug, PartialEq, Persistent)]
    struct First {
        f98yy9go29: u64,
    }
    #[derive(Debug, PartialEq, Persistent)]
    struct Second {
        f645ptvfom: u64,
    }
    assert_eq!(First::schema().fields[0].tag, 931_747_235);
    assert_eq!(Second::schema().fields[0].tag, 931_747_235);
    assert_ne!(First::SCHEMA, Second::SCHEMA);
    let first = to_bytes(&First { f98yy9go29: 12 }).unwrap();
    let second = to_bytes(&Second { f645ptvfom: 12 }).unwrap();
    assert_eq!(&first[8..], &second[8..]);
    assert_eq!(First::decode(&second), Err(Error::SchemaMismatch));
    assert_eq!(Second::decode(&first), Err(Error::SchemaMismatch));
}

#[test]
fn every_truncation_and_trailing_data_is_rejected() {
    for end in 0..FIXTURE_BYTES.len() {
        assert!(
            Fixture::decode(&FIXTURE_BYTES[..end]).is_err(),
            "accepted {end} bytes"
        );
    }
    let mut bytes = FIXTURE_BYTES.to_vec();
    bytes.push(0);
    assert!(Fixture::decode(&bytes).is_err());
}

#[test]
fn record_rejects_wrong_schema_tags_counts_bounds_and_noncanonical_values() {
    let mut wrong_schema = FIXTURE_BYTES.to_vec();
    wrong_schema[0] ^= 1;
    assert_eq!(Fixture::decode(&wrong_schema), Err(Error::SchemaMismatch));
    for offset in [8, 12, 16, 24, 28] {
        let mut wrong = FIXTURE_BYTES.to_vec();
        wrong[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(
            Fixture::decode(&wrong).is_err(),
            "accepted corruption at {offset}"
        );
    }
    let mut duplicate_tag = FIXTURE_BYTES.to_vec();
    duplicate_tag[24..28].copy_from_slice(&492_416_764u32.to_le_bytes());
    assert!(Fixture::decode(&duplicate_tag).is_err());
    let mut invalid_bool = FIXTURE_BYTES.to_vec();
    invalid_bool[32] = 2;
    assert!(Fixture::decode(&invalid_bool).is_err());
    let mut missing_field = FIXTURE_BYTES[..24].to_vec();
    missing_field[8..12].copy_from_slice(&1u32.to_le_bytes());
    assert!(Fixture::decode(&missing_field).is_err());
}

#[test]
fn nested_generic_records_visit_all_references_in_canonical_order() {
    let ids = [
        resource_fixture(5, 100),
        resource_fixture(6, 101),
        resource_fixture(7, 102),
    ];
    let value = Nested {
        name: BoundedString::new("hello 🦀").unwrap(),
        payload: (23u128, Some(BoundedBytes::<8>::new([1, 2, 3]).unwrap())),
        links: Some((ids[0], [ids[1], ids[2]])),
    };
    let bytes = to_bytes(&value).unwrap();
    assert_eq!(Nested::decode(&bytes).unwrap(), value);
    let mut seen = Vec::new();
    value.visit_references(&mut |id| seen.push(id));
    assert_eq!(seen, ids);
    assert_ne!(Nested::<u64>::SCHEMA, Nested::<u32>::SCHEMA);
    assert_eq!(ResourceId::SIZE, 32);
}

#[test]
fn resource_codec_preserves_store_namespace_and_local_identity() {
    let id = resource_fixture(0x0102_0304_0506_0708, 0x1112_1314_1516_1718);
    let bytes = to_bytes(&id).unwrap();
    assert_eq!(bytes.len(), 32);
    assert_eq!(&bytes[..16], &[0x5a; 16]);
    assert_eq!(&bytes[16..24], &0x0102_0304_0506_0708_u64.to_le_bytes());
    assert_eq!(&bytes[24..32], &0x1112_1314_1516_1718_u64.to_le_bytes());
    assert_eq!(id.slot(), 0x0102_0304_0506_0708);
    assert_eq!(id.serial(), 0x1112_1314_1516_1718);
    for end in 0..bytes.len() {
        assert!(ResourceId::decode(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(ResourceId::decode(&trailing).is_err());
}

#[test]
fn bounded_values_enforce_bytes_and_validate_utf8() {
    assert!(BoundedString::<3>::new("🦀").is_err());
    assert!(BoundedString::<4>::new("🦀").is_ok());
    assert!(BoundedString::<8>::decode(&[0xff]).is_err());
    assert!(BoundedBytes::<2>::new([1, 2, 3]).is_err());
    assert!(BoundedBytes::<2>::decode(&[1, 2, 3]).is_err());
    assert_eq!(BoundedBytes::<0>::new([]).unwrap().as_slice(), []);
    assert_ne!(BoundedString::<4>::SCHEMA, BoundedString::<5>::SCHEMA);
}

#[test]
fn fixed_encodings_and_option_tuple_framing_are_exact() {
    assert_eq!(
        to_bytes(&[0x1234u16, 0xabcd]).unwrap(),
        [0x34, 0x12, 0xcd, 0xab]
    );
    assert_eq!(
        <[u16; 2]>::decode(&[0x34, 0x12, 0xcd, 0xab]).unwrap(),
        [0x1234, 0xabcd]
    );
    assert!(<[u16; 2]>::decode(&[0; 3]).is_err());
    assert_eq!(<[(); 3]>::decode(&[]).unwrap(), [(); 3]);
    assert_eq!(<[u64; 0]>::decode(&[]).unwrap(), []);
    assert_eq!(Option::<u32>::decode(&[0]).unwrap(), None);
    assert!(Option::<u32>::decode(&[0, 0]).is_err());
    assert!(Option::<u32>::decode(&[1]).is_err());
    assert!(Option::<u32>::decode(&[2]).is_err());
    let tuple = (BoundedString::<8>::new("a").unwrap(), 99u64, true);
    let bytes = to_bytes(&tuple).unwrap();
    assert_eq!(
        <(BoundedString<8>, u64, bool)>::decode(&bytes).unwrap(),
        tuple
    );
    for end in 0..bytes.len() {
        assert!(<(BoundedString<8>, u64, bool)>::decode(&bytes[..end]).is_err());
    }
    assert_eq!(
        Empty::decode(&to_bytes(&Empty {}).unwrap()).unwrap(),
        Empty {}
    );
}

#[test]
fn to_bytes_enforces_custom_codec_bound() {
    struct Liar;
    impl Codec for Liar {
        const SCHEMA: u64 = 1;
        const MAX_SIZE: usize = 0;
        fn encode(&self, out: &mut Vec<u8>) -> cdk_rsx_store::Result<()> {
            out.push(1);
            Ok(())
        }
        fn decode(_: &[u8]) -> cdk_rsx_store::Result<Self> {
            Ok(Self)
        }
    }
    assert!(to_bytes(&Liar).is_err());
}

#[test]
fn enums_use_dense_wire_ordinals_and_preserve_declaration_reordering() {
    let id = resource_fixture(11, 99);
    let value = Phase::Waiting(id);
    let bytes = to_bytes(&value).unwrap();
    assert_eq!(bytes.len(), 48);
    assert_eq!(Phase::decode(&bytes).unwrap(), value);
    assert_eq!(
        Phase::<ResourceId>::SCHEMA,
        TypeRenamedPhase::<ResourceId>::SCHEMA
    );
    assert_eq!(to_bytes(&TypeRenamedPhase::Waiting(id)).unwrap(), bytes);
    assert_eq!(
        to_bytes(&Phase::<u8>::Ready).unwrap(),
        to_bytes(&TypeRenamedPhase::<u8>::Ready).unwrap()
    );
    let mut references = Vec::new();
    value.visit_references(&mut |reference| references.push(reference));
    assert_eq!(references, [id]);
    let schema = Phase::<ResourceId>::schema();
    assert!(schema.fields.is_empty());
    assert_eq!(
        schema
            .variants
            .iter()
            .map(|variant| variant.tag)
            .collect::<Vec<_>>(),
        [2_045_251_651, 2_893_615_469]
    );
    assert_eq!(schema.variants[0].codec, None);
    assert_eq!(schema.variants[1].codec, Some(ResourceId::SCHEMA));
    assert_eq!(schema.variants[0].name, "Ready");
    assert_eq!(schema.variants[1].name, "Waiting");
    // Sparse logical IDs never become a sparse runtime dispatch table. Ready
    // is wire ordinal 0, Waiting is 1, despite the opposite source ordering.
    assert_eq!(&bytes[8..12], &1u32.to_le_bytes());
    assert_eq!(
        &to_bytes(&Phase::<u8>::Ready).unwrap()[8..12],
        &0u32.to_le_bytes()
    );
    for end in 0..bytes.len() {
        assert!(Phase::<ResourceId>::decode(&bytes[..end]).is_err());
    }
    let mut unknown = bytes.clone();
    unknown[8..12].copy_from_slice(&99u32.to_le_bytes());
    assert!(Phase::<ResourceId>::decode(&unknown).is_err());
    let mut wrong_length = bytes.clone();
    wrong_length[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Phase::<ResourceId>::decode(&wrong_length).is_err());
    let mut unit_with_payload = bytes;
    unit_with_payload[8..12].copy_from_slice(&0u32.to_le_bytes());
    assert!(Phase::<ResourceId>::decode(&unit_with_payload).is_err());
    let mut unit_trailing = to_bytes(&Phase::<ResourceId>::Ready).unwrap();
    unit_trailing.push(0);
    assert!(Phase::<ResourceId>::decode(&unit_trailing).is_err());
    let mut wrong_schema = to_bytes(&value).unwrap();
    wrong_schema[0] ^= 1;
    assert_eq!(
        Phase::<ResourceId>::decode(&wrong_schema),
        Err(Error::SchemaMismatch)
    );
    assert_eq!(Switch::MAX_SIZE, 16);
    for switch in [Switch::Off, Switch::On] {
        assert_eq!(Switch::decode(&to_bytes(&switch).unwrap()).unwrap(), switch);
        switch.visit_references(&mut |_| panic!("unit enum has no references"));
    }
}

#[test]
fn renamed_variants_and_colliding_names_cannot_alias_enum_schemas() {
    assert_ne!(Phase::<u8>::SCHEMA, VariantRenamedPhase::<u8>::SCHEMA);
    for bytes in [
        to_bytes(&Phase::<u8>::Ready).unwrap(),
        to_bytes(&Phase::Waiting(5u8)).unwrap(),
    ] {
        assert_eq!(
            VariantRenamedPhase::<u8>::decode(&bytes),
            Err(Error::SchemaMismatch)
        );
    }

    #[allow(non_camel_case_types)]
    #[derive(Debug, PartialEq, Persistent)]
    enum First {
        f98yy9go29,
    }
    #[allow(non_camel_case_types)]
    #[derive(Debug, PartialEq, Persistent)]
    enum Second {
        f645ptvfom,
    }
    assert_eq!(First::schema().variants[0].tag, 931_747_235);
    assert_eq!(Second::schema().variants[0].tag, 931_747_235);
    assert_ne!(First::SCHEMA, Second::SCHEMA);
    let first = to_bytes(&First::f98yy9go29).unwrap();
    let second = to_bytes(&Second::f645ptvfom).unwrap();
    assert_eq!(&first[8..], &second[8..]);
    assert_eq!(First::decode(&second), Err(Error::SchemaMismatch));
    assert_eq!(Second::decode(&first), Err(Error::SchemaMismatch));
}

#[test]
fn failed_nested_encoder_preserves_existing_output_prefix() {
    struct Fails;
    impl Codec for Fails {
        const SCHEMA: u64 = 45;
        const MAX_SIZE: usize = 8;
        fn encode(&self, out: &mut Vec<u8>) -> cdk_rsx_store::Result<()> {
            out.extend_from_slice(&[0, 0, 0]);
            Err(Error::Codec("intentional failure"))
        }
        fn decode(_: &[u8]) -> cdk_rsx_store::Result<Self> {
            Err(Error::Codec("no values"))
        }
    }
    #[derive(Persistent)]
    struct FailingRecord {
        value: Fails,
    }
    let mut out = vec![3, 2, 1];
    assert!(FailingRecord { value: Fails }.encode(&mut out).is_err());
    assert_eq!(out, [3, 2, 1]);
    assert!(Phase::Waiting(Fails).encode(&mut out).is_err());
    assert_eq!(out, [3, 2, 1]);
}
