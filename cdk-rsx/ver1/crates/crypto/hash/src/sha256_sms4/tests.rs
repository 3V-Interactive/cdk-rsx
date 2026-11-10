use super::*;
use std::{vec, vec::Vec};

fn input(length: usize, seed: u64) -> Vec<u8> {
    let mut x = seed;
    (0..length)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

fn expected_hex(text: &str) -> [u8; 32] {
    core::array::from_fn(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).unwrap())
}

#[test]
fn nist_published_known_answers() {
    let million = vec![b'a'; 1_000_000];
    for (message, expected) in [
        (
            &b""[..],
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            &b"abc"[..],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            &million[..],
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
        ),
    ] {
        let expected = expected_hex(expected);
        assert_eq!(sha256_sms4(message), expected);
        let mut stream = Sha256Sms4::new();
        for part in message.chunks(257) {
            stream.update(part).unwrap();
        }
        assert_eq!(stream.finalize(), expected);
    }
}

#[test]
fn every_short_tail_and_long_boundaries_match_independent_hash() {
    let sizes: Vec<_> = (0..=321)
        .chain([
            511, 512, 513, 767, 768, 769, 1023, 1024, 1025, 4095, 4096, 4097, 8192, 65_535,
        ])
        .collect();
    for seed in [1, 0x9312_0312_42ab_037d, u64::MAX] {
        for size in &sizes {
            let message = input(*size, seed);
            let expected = crate::baseline::sha256(&message);
            assert_eq!(sha256_sms4(&message), expected, "SMS4 len={size}");
        }
    }
}

#[test]
fn complete_four_block_compression_preserves_order_and_arbitrary_state() {
    for seed in 1..=128 {
        let message: [u8; 256] = input(256, seed).try_into().unwrap();
        let words = input(32, seed ^ 0x9983_f425_3412_12cd);
        let initial: [u32; 8] = core::array::from_fn(|i| {
            u32::from_le_bytes(words[i * 4..i * 4 + 4].try_into().unwrap())
        });
        let mut expected = initial;
        let mut scalar = initial;
        for block in message.chunks_exact(64) {
            let block: &[u8; 64] = block.try_into().unwrap();
            crate::baseline::compress256(&mut expected, block);
            crate::compress256(&mut scalar, block);
        }
        let mut actual = initial;
        compress256_sms4(&mut actual, &message);
        assert_eq!(actual, expected);
        assert_eq!(scalar, expected);
    }
}

#[test]
fn byte_word_transposition_and_small_sigmas_match_all_lanes() {
    let message: [u8; 256] = input(256, 0x7621_d481).try_into().unwrap();
    macro_rules! group {
        ($offset:literal) => {{
            let (a, b, c, d) = lanes::load::<$offset>(&message);
            for (word, value) in [a, b, c, d].into_iter().enumerate() {
                macro_rules! lane {
                    ($lane:literal) => {{
                        let offset = $lane * 64 + $offset + word * 4;
                        let x = u32::from_be_bytes(message[offset..offset + 4].try_into().unwrap());
                        assert_eq!(value.lane::<$lane>(), x);
                        assert_eq!(
                            value.sigma0().lane::<$lane>(),
                            x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
                        );
                        assert_eq!(
                            value.sigma1().lane::<$lane>(),
                            x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
                        );
                    }};
                }
                lane!(0);
                lane!(1);
                lane!(2);
                lane!(3);
            }
        }};
    }
    group!(0);
    group!(16);
    group!(32);
    group!(48);
}

#[test]
fn streaming_empty_updates_partitions_and_snapshots() {
    let sizes: Vec<_> = (0..=257)
        .chain([511, 512, 513, 767, 768, 769, 1023, 1024, 1025, 4097, 8193])
        .collect();
    for size in sizes {
        let message = input(size, 0x9321_a342_2137);
        let expected = crate::baseline::sha256(&message);
        for chunk in [1, 3, 7, 31, 63, 64, 65, 127, 255, 256, 257, 1024] {
            let mut stream = Sha256Sms4::new();
            stream.update(&[]).unwrap();
            for part in message.chunks(chunk) {
                stream.update(part).unwrap();
                stream.update(&[]).unwrap();
            }
            assert_eq!(
                stream.digest(),
                expected,
                "snapshot len={size} chunk={chunk}"
            );
            assert_eq!(
                stream.finalize(),
                expected,
                "finalize len={size} chunk={chunk}"
            );
        }
    }
}

#[test]
fn snapshot_continuation_and_reset_are_independent() {
    let message = input(1025, 0x1234_5039_720a_3421);
    for split in [0, 1, 17, 55, 56, 63, 64, 65, 255, 256, 257, 1024, 1025] {
        let mut stream = Sha256Sms4::new();
        stream.update(&message[..split]).unwrap();
        let mut branch = stream.clone();
        assert_eq!(stream.digest(), crate::baseline::sha256(&message[..split]));
        stream.update(&message[split..]).unwrap();
        assert_eq!(stream.digest(), crate::baseline::sha256(&message));
        branch.update(&[0x55, 0xaa]).unwrap();
        let mut expected = message[..split].to_vec();
        expected.extend_from_slice(&[0x55, 0xaa]);
        assert_eq!(branch.finalize(), crate::baseline::sha256(&expected));
        stream.reset();
        assert_eq!(stream.digest(), crate::baseline::sha256(&[]));
        stream.update(b"abc").unwrap();
        assert_eq!(stream.finalize(), crate::baseline::sha256(b"abc"));
    }
}

#[test]
fn length_rejection_does_not_mutate_stream_and_maximum_length_encodes_exactly() {
    let mut stream = Sha256Sms4::new();
    stream.words = [0x9182_7354; 8];
    stream.tail = [0x7a; 64];
    stream.length = u64::MAX / 8;
    let before = stream.clone();
    assert_eq!(stream.update(&[0]), Err(Error::InputTooLong));
    assert_eq!(stream.words, before.words);
    assert_eq!(stream.tail, before.tail);
    assert_eq!(stream.length, before.length);
    stream.update(&[]).unwrap();

    // Model a valid stream at the maximum supported byte count without trying
    // to allocate that message: final padding must carry ffff...fff8 bits.
    let mut expected = stream.words;
    let mut first = [0x7a; 64];
    first[63] = 0x80;
    crate::baseline::compress256(&mut expected, &first);
    let mut second = [0; 64];
    second[56..].copy_from_slice(&(u64::MAX - 7).to_be_bytes());
    crate::baseline::compress256(&mut expected, &second);
    assert_eq!(stream.finalize(), encode(&expected));

    let mut overflow = Sha256Sms4::new();
    overflow.length = u64::MAX;
    let before = overflow.clone();
    assert_eq!(overflow.update(&[0]), Err(Error::InputTooLong));
    assert_eq!(overflow.words, before.words);
    assert_eq!(overflow.tail, before.tail);
    assert_eq!(overflow.length, before.length);
}
