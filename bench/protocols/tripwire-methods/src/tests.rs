use super::*;

#[test]
fn native_layout_has_the_compiled_population_and_unique_ordered_carriers() {
    let manifest = layout_manifest();
    let methods = manifest["methods"].as_array().unwrap();
    assert_eq!(methods.len(), METHOD_COUNT);
    let mut layouts = std::collections::BTreeSet::new();
    for (index, method) in methods.iter().enumerate() {
        assert_eq!(method["method"], format!("method{:03}", index + 1));
        let descriptor: serde_json::Value =
            serde_json::from_str(method["request"]["descriptor"].as_str().unwrap()).unwrap();
        let signature = descriptor["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| (field["kind"].clone(), field["bound"].clone()))
            .collect::<Vec<_>>();
        assert!(layouts.insert(serde_json::to_string(&signature).unwrap()));
    }
}

#[cfg(feature = "methods-1")]
#[test]
fn first_compact_scalar_request_and_generated_reply_have_a_golden_checksum() {
    let input = Request001Args { field00: 0xa5 }.encode().unwrap();
    assert_eq!(input, [0xa5]);
    let output = Request001::with_slice(&input, REQUEST_LIMIT, method001).unwrap();
    Reply001::with_slice(&output, REQUEST_LIMIT, |reply| {
        assert_eq!(reply.checksum(), 0xaf64_194c_8602_5433);
        assert_eq!(reply.code(), 1);
        assert_eq!(reply.marker(), [0]);
    })
    .unwrap();
}

#[cfg(feature = "methods-10")]
#[test]
fn mixed_compact_golden_bytes_cover_every_field_family_and_borrowed_payloads() {
    use cdk_rsx::tripwire::{Error, Source};
    use std::{cell::RefCell, ops::Range};
    struct Borrowed<'a> {
        bytes: &'a [u8],
        copies: RefCell<Vec<Range<usize>>>,
    }
    impl Source for Borrowed<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
            let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
            destination.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
            self.copies.borrow_mut().push(offset..end);
            Ok(())
        }
        fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
            self.bytes.get(offset..offset.checked_add(length)?)
        }
    }
    let args = Request010Args {
        field00: u64::MAX,
        field01: true,
        field02: "hé🦀",
        field03: 0xdead_beef,
        field04: -42,
        field05: &[0, 255, 127],
        field06: u16::MAX,
        field07: u128::MAX,
        field08: [17; 20],
        field09: 0xa5,
    };
    let encoded = args.encode().unwrap();
    let mut storage = [0; 256];
    assert_eq!(args.encode_into(&mut storage).unwrap(), encoded);
    let mut expected = Vec::new();
    expected.extend_from_slice(&u64::MAX.to_le_bytes());
    expected.push(1);
    expected.extend_from_slice(&7_u32.to_le_bytes());
    expected.extend_from_slice(&0xdead_beef_u32.to_le_bytes());
    expected.extend_from_slice(&(-42_i64).to_le_bytes());
    expected.extend_from_slice(&u16::MAX.to_le_bytes());
    expected.extend_from_slice(&u128::MAX.to_le_bytes());
    expected.extend_from_slice(&[17; 20]);
    expected.push(0xa5);
    expected.extend_from_slice("hé🦀".as_bytes());
    expected.extend_from_slice(&[0, 255, 127]);
    assert_eq!(encoded, expected);
    let source = Borrowed {
        bytes: &encoded,
        copies: RefCell::new(Vec::new()),
    };
    let output = Request010::with_source(&source, REQUEST_LIMIT, method010).unwrap();
    assert_eq!(source.copies.borrow().as_slice(), &[0..64, 64..71]);
    Reply010::with_slice(&output, REQUEST_LIMIT, |reply| {
        assert_eq!(reply.checksum(), 0x81ea_5584_71a1_cd21);
        assert!(!reply.accepted().unwrap());
        assert_eq!(
            reply.sample().unwrap().as_slice(),
            Some(&0x81ea_5584_71a1_cd21_u64.to_le_bytes()[..])
        );
        let mut scratch = [0; 16];
        assert_eq!(
            reply.label().unwrap().read_into(&mut scratch).unwrap(),
            "81ea558471a1cd21"
        );
    })
    .unwrap();
    source.copies.borrow_mut().clear();
    assert_eq!(
        Request010::with_source(&source, REQUEST_LIMIT, |request| request.field00()),
        Ok(u64::MAX)
    );
    assert_eq!(source.copies.borrow().as_slice(), &[0..64]);
}

#[test]
fn explicit_selected_payloads_avoid_always_carried_value_slots() {
    #[cdk_rsx::tripwire::message]
    struct Flagged {
        present: bool,
        value: u64,
    }
    #[cdk_rsx::tripwire::message]
    struct Selected {
        kind: u8,
        payload: Bytes<8>,
    }
    assert_eq!(
        FlaggedArgs {
            present: false,
            value: 0
        }
        .encode()
        .unwrap(),
        [0; 9]
    );
    assert_eq!(
        SelectedArgs {
            kind: 0,
            payload: &[]
        }
        .encode()
        .unwrap(),
        [0]
    );
    let payload = u64::MAX.to_le_bytes();
    let present = SelectedArgs {
        kind: 1,
        payload: &payload,
    }
    .encode()
    .unwrap();
    assert_eq!(present, [1, 255, 255, 255, 255, 255, 255, 255, 255]);
    Selected::with_slice(&present, REQUEST_LIMIT, |request| {
        assert_eq!(request.kind(), 1);
        assert_eq!(request.payload().unwrap().as_slice(), Some(&payload[..]));
    })
    .unwrap();
}
