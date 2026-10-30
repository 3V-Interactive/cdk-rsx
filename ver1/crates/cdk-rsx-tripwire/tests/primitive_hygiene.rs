//! Primitive names in message declarations are fixed wire kinds, even when
//! the consuming module shadows Rust's primitive names with aliases.
use cdk_rsx_tripwire::{Error, message};

#[allow(non_camel_case_types)]
mod shadowed {
    use super::*;
    type u8 = ::core::primitive::u16;
    type u32 = ::core::primitive::u8;
    type u64 = ::core::primitive::u8;
    type u128 = ::core::primitive::u8;
    type i64 = ::core::primitive::u8;
    type bool = ::core::primitive::u8;
    type usize = ::core::primitive::u8;
    type str = [::core::primitive::u8];

    #[message]
    struct Record {
        byte: u8,
        count: u64,
        wide: u128,
        signed: i64,
        flag: bool,
        inline: [u8; 3],
        body: Bytes<1024>,
        title: Text<8>,
    }

    #[test]
    fn primitive_shadowing_cannot_change_domains_or_bytes() {
        // These really are different caller bindings; generated contracts must
        // not resolve through them, including metadata and slice signatures.
        assert_eq!(::core::mem::size_of::<u8>(), 2);
        assert_eq!(::core::mem::size_of::<u32>(), 1);
        assert_eq!(::core::mem::size_of::<u64>(), 1);
        assert_eq!(::core::mem::size_of::<u128>(), 1);
        assert_eq!(::core::mem::size_of::<i64>(), 1);
        assert_eq!(::core::mem::size_of::<bool>(), 1);
        assert_eq!(::core::mem::size_of::<usize>(), 1);
        let _: &str = b"caller alias";
        let _: [::core::primitive::u8; 16] = Record::SCHEMA;
        let _: ::core::primitive::usize = Record::FIXED_LEN;
        let _: &[(
            &::core::primitive::str,
            &::core::primitive::str,
            Option<::core::primitive::u32>,
            Option<::core::primitive::u32>,
            ::core::primitive::u32,
        )] = Record::FIELDS;
        let descriptor: &::core::primitive::str = Record::DESCRIPTOR;
        assert!(descriptor.contains("\"fixed_len\":41"));

        let body = vec![0x95; 512];
        let args = RecordArgs {
            byte: ::core::primitive::u8::MAX,
            count: ::core::primitive::u64::MAX,
            wide: ::core::primitive::u128::MAX,
            signed: ::core::primitive::i64::MIN,
            flag: true,
            inline: [0, 128, 255],
            body: &body,
            title: "é",
        };
        let encoded = args.encode().unwrap();
        let mut expected = vec![255];
        expected.extend_from_slice(&::core::primitive::u64::MAX.to_le_bytes());
        expected.extend_from_slice(&::core::primitive::u128::MAX.to_le_bytes());
        expected.extend_from_slice(&::core::primitive::i64::MIN.to_le_bytes());
        expected.push(1);
        expected.extend_from_slice(&[0, 128, 255]);
        expected.extend_from_slice(&512_u32.to_le_bytes());
        expected.extend_from_slice(&body);
        expected.extend_from_slice("é".as_bytes());
        assert_eq!(Record::FIXED_LEN, 41);
        assert_eq!(args.encoded_len(), Ok(expected.len()));
        assert_eq!(encoded, expected);
        let stack = args.encode_stack::<1024>().unwrap();
        assert_eq!(stack.as_ref(), expected);
        let mut storage = vec![0xa5; encoded.len() + 1];
        assert_eq!(args.encode_into(&mut storage).unwrap(), expected);
        assert_eq!(storage[encoded.len()], 0xa5);
        Record::with_slice(&encoded, encoded.len(), |record| {
            let byte: ::core::primitive::u8 = record.byte();
            let count: ::core::primitive::u64 = record.count();
            let wide: ::core::primitive::u128 = record.wide();
            let signed: ::core::primitive::i64 = record.signed();
            let flag: ::core::primitive::bool = record.flag().unwrap();
            let inline: [::core::primitive::u8; 3] = record.inline();
            assert_eq!(byte, ::core::primitive::u8::MAX);
            assert_eq!(count, ::core::primitive::u64::MAX);
            assert_eq!(wide, ::core::primitive::u128::MAX);
            assert_eq!(signed, ::core::primitive::i64::MIN);
            assert!(flag);
            assert_eq!(inline, [0, 128, 255]);
            assert_eq!(record.body().unwrap().as_slice(), Some(body.as_slice()));
            let mut text = [0; 8];
            assert_eq!(record.title().unwrap().read_into(&mut text), Ok("é"));
        })
        .unwrap();
    }

    #[test]
    fn bool_shadowing_cannot_bypass_invalid_representation() {
        let mut encoded = RecordArgs {
            byte: 0,
            count: 0,
            wide: 0,
            signed: 0,
            flag: false,
            inline: [0; 3],
            body: b"",
            title: "",
        }
        .encode()
        .unwrap();
        encoded[33] = 2;
        Record::with_slice(&encoded, encoded.len(), |record| {
            assert_eq!(record.flag(), Err(Error::InvalidBool));
        })
        .unwrap();
    }
}
