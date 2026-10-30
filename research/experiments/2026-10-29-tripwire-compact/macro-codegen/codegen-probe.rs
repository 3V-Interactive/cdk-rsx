//! Variable-input probe for generated owned and reusable encoders.
use cdk_rsx_tripwire::{Encoded, Error, message};

#[message]
struct Response {
    nonce: u64,
    first: Bytes<4096>,
    flag: bool,
    title: Text<32>,
    last: Bytes<4096>,
}

#[inline(never)]
fn encode_owned(
    nonce: u64,
    first: &[u8],
    flag: bool,
    title: &str,
    last: &[u8],
) -> Result<Encoded, Error> {
    ResponseArgs {
        nonce,
        first,
        flag,
        title,
        last,
    }
    .encode()
}

#[inline(never)]
fn encode_reusable<'out>(
    nonce: u64,
    first: &[u8],
    flag: bool,
    title: &str,
    last: &[u8],
    storage: &'out mut [u8],
) -> Result<&'out [u8], Error> {
    ResponseArgs {
        nonce,
        first,
        flag,
        title,
        last,
    }
    .encode_into(storage)
}

#[test]
fn owned_and_reusable_encoders_match_exact_bytes_for_variable_inputs() {
    for length in [0, 1, 31, 128, 4096] {
        let first = vec![0x95; length];
        let last = vec![0x37; 4096 - length];
        let title = "é🦀";
        let nonce = u64::MAX;
        let encoded =
            encode_owned(std::hint::black_box(nonce), &first, false, title, &last).unwrap();
        let mut expected = nonce.to_le_bytes().to_vec();
        expected.extend_from_slice(&(length as u32).to_le_bytes());
        expected.push(0);
        expected.extend_from_slice(&((length + title.len()) as u32).to_le_bytes());
        expected.extend_from_slice(&first);
        expected.extend_from_slice(title.as_bytes());
        expected.extend_from_slice(&last);
        assert_eq!(encoded, expected);
        let mut storage = vec![0xa5; encoded.len() + 1];
        let output = encode_reusable(nonce, &first, false, title, &last, &mut storage).unwrap();
        assert_eq!(output, expected);
        assert_eq!(storage[encoded.len()], 0xa5);
        storage.fill(0xa5);
        assert_eq!(
            encode_reusable(
                nonce,
                &first,
                false,
                title,
                &last,
                &mut storage[..encoded.len() - 1]
            ),
            Err(Error::BufferTooSmall)
        );
        assert!(storage.iter().all(|byte| *byte == 0xa5));
    }
}
