use super::*;
use hex_literal::hex;
use std::vec::Vec;

#[test]
fn ethereum_keccak_known_answers_are_not_sha3() {
    assert_eq!(
        keccak256(b""),
        hex!("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")
    );
    assert_eq!(
        keccak256(b"abc"),
        hex!("4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45")
    );
    let sha3: [u8; 32] = sha3::Sha3_256::digest(b"abc").into();
    assert_eq!(keccak256_scalar(b"abc"), keccak256(b"abc"));
    assert_eq!(
        keccak256x2_fixed([b"abc", b"xyz"]),
        [keccak256(b"abc"), keccak256(b"xyz")]
    );
    assert_ne!(keccak256(b"abc"), sha3);
}

#[test]
fn streaming_and_parts_preserve_padding_and_continuation() {
    for size in [0, 1, 31, 32, 64, 135, 136, 137, 271, 272, 273, 4096] {
        let input: Vec<u8> = (0..size).map(|i| (i * 83 + 9) as u8).collect();
        let expected = keccak256(&input);
        for chunk in [1, 7, 31, 136, 137, 256, 4096] {
            let mut stream = Keccak256::new();
            for part in input.chunks(chunk) {
                stream.update(part);
                stream.update(&[]);
            }
            assert_eq!(stream.digest(), expected, "size={size}, chunk={chunk}");
            assert_eq!(stream.digest(), expected);
            stream.update(b"tail");
            assert_eq!(stream.finalize(), keccak256_parts(&[&input, b"tail"]));
        }
        let split = size / 2;
        assert_eq!(
            keccak256_parts(&[&input[..split], &input[split..]]),
            expected
        );
    }
}

use crate::baseline;
use std::vec;

fn inputs(n: usize) -> [Vec<u8>; 2] {
    core::array::from_fn(|lane| {
        (0..n)
            .map(|i| (i * (73 + lane) + lane * 93) as u8)
            .collect()
    })
}

#[test]
fn keccak_candidates_preserve_domain_lanes_and_stream_continuation() {
    for size in [
        0, 1, 7, 8, 9, 32, 36, 58, 64, 72, 76, 80, 135, 136, 137, 271, 272, 273, 4096,
    ] {
        let [a, b] = inputs(size);
        let expected = [keccak256(&a), keccak256(&b)];
        assert_eq!(keccak256_scalar(&a), expected[0]);
        for chunk in [1, 7, 8, 13, 135, 136, 137, 4096] {
            let mut first = Keccak256Scalar::new();
            let mut both = Keccak256x2::new();
            for (l, r) in a.chunks(chunk).zip(b.chunks(chunk)) {
                first.update(l);
                first.update(&[]);
                both.update([l, r]).unwrap();
                both.update([&[], &[]]).unwrap();
            }
            assert_eq!(both.update([b"a", b""]), Err(UnequalLengths));
            assert_eq!(both.digest(), expected);
            assert_eq!(first.digest(), expected[0]);
            first.update(b"tail");
            both.update([b"tail", b"also"]).unwrap();
            let next = keccak256_parts(&[&a, b"tail"]);
            assert_eq!(first.finalize(), next);
            assert_eq!(both.finalize(), [next, keccak256_parts(&[&b, b"also"])]);
        }
    }
}

// Complete NIST FIPS 202 sample output fields. Source identities and the
// extraction procedure are in provenance/keccak-shake.json.
fn nist(text: &str) -> [u8; 512] {
    let mut out = [0; 512];
    let mut bytes = text.lines().flat_map(|line| {
        assert_eq!(line.len(), 64);
        (0..64)
            .step_by(2)
            .map(move |i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
    });
    for b in &mut out {
        *b = bytes.next().unwrap();
    }
    assert!(bytes.next().is_none());
    out
}

macro_rules! shake_tests {
    ($name:ident, $state:ident, $pair:ident, $single:ident, $rate:literal, $empty:literal, $long:literal) => {
        #[test]
        fn $name() {
            for (msg, vector) in [
                (&[][..], include_str!($empty)),
                (&[0xa3; 200][..], include_str!($long)),
            ] {
                let expected = nist(vector);
                let mut actual = [0; 512];
                $single(msg, &mut actual);
                assert_eq!(actual, expected);
                baseline::$single(msg, &mut actual);
                assert_eq!(actual, expected);
                let mut both = $pair::new();
                both.update([msg, msg]).unwrap();
                let mut left = [0; 512];
                let mut right = [0; 512];
                both.finalize().squeeze([&mut left, &mut right]).unwrap();
                assert_eq!(left, expected);
                assert_eq!(right, expected);
            }

            const R: usize = $rate;
            for n in [
                0,
                1,
                7,
                8,
                9,
                32,
                34,
                58,
                64,
                66,
                76,
                80,
                R - 1,
                R,
                R + 1,
                2 * R - 1,
                2 * R,
                2 * R + 1,
                4096,
            ] {
                let [a, b] = inputs(n);
                let expected = [&a, &b].map(|input| {
                    let mut out = vec![0; 5 * R + 7];
                    baseline::$single(input, &mut out);
                    out
                });
                for (in_chunk, out_chunk) in [
                    (1, 1),
                    (7, 9),
                    (8, 8),
                    (R - 1, R + 1),
                    (R, R),
                    (13, 2 * R),
                    (R + 1, R - 1),
                    (4096, 4096),
                ] {
                    let mut one = $state::new();
                    let mut two = $pair::new();
                    for (l, r) in a.chunks(in_chunk).zip(b.chunks(in_chunk)) {
                        one.update(l);
                        one.update(b"");
                        two.update([l, r]).unwrap();
                        two.update([b"", b""]).unwrap();
                    }
                    assert_eq!(two.update([b"", b"x"]), Err(UnequalLengths));
                    let mut one = one.finalize();
                    let mut two = two.finalize();
                    let mut single = vec![0; 5 * R + 7];
                    let [mut left, mut right] = [(); 2].map(|_| vec![0x5a; single.len() + 2]);
                    for ((x, y), z) in left[1..single.len() + 1]
                        .chunks_mut(out_chunk)
                        .zip(right[1..single.len() + 1].chunks_mut(out_chunk))
                        .zip(single.chunks_mut(out_chunk))
                    {
                        let mut sentinel = [0xa5; 8];
                        assert_eq!(two.squeeze([&mut sentinel, &mut []]), Err(UnequalLengths));
                        assert_eq!(sentinel, [0xa5; 8]);
                        one.squeeze(&mut []);
                        two.squeeze([&mut [], &mut []]).unwrap();
                        one.squeeze(z);
                        two.squeeze([x, y]).unwrap();
                    }
                    assert_eq!(single, expected[0]);
                    for (lane, out) in [left, right].iter().enumerate() {
                        assert_eq!(&out[1..out.len() - 1], expected[lane]);
                        assert_eq!([out[0], out[out.len() - 1]], [0x5a; 2]);
                    }
                }
            }
        }
    };
}

shake_tests!(
    shake128_nist_and_streams,
    Shake128,
    Shake128x2,
    shake128,
    168,
    "../../tests/vectors/SHAKE128_Msg0.txt",
    "../../tests/vectors/SHAKE128_Msg1600.txt"
);
shake_tests!(
    shake256_nist_and_streams,
    Shake256,
    Shake256x2,
    shake256,
    136,
    "../../tests/vectors/SHAKE256_Msg0.txt",
    "../../tests/vectors/SHAKE256_Msg1600.txt"
);

fn fixed<const N: usize, const M: usize>() {
    let [a, b] = inputs(N);
    let inputs: [&[u8; N]; 2] = [
        a.as_slice().try_into().unwrap(),
        b.as_slice().try_into().unwrap(),
    ];
    let digests = inputs.map(|m| keccak256(m));
    assert_eq!(inputs.map(keccak256_fixed), digests);
    assert_eq!(keccak256x2_fixed(inputs), digests);
    let mut single = [0; M];
    let mut pair = [[0; M]; 2];
    let mut expected = [[0; M]; 2];
    for (input, out) in inputs.iter().zip(&mut expected) {
        baseline::shake128(input.as_slice(), out);
    }
    shake128_fixed(inputs[0], &mut single);
    shake128x2_fixed(inputs, &mut pair);
    assert_eq!(single, expected[0]);
    assert_eq!(pair, expected);
    for (input, out) in inputs.iter().zip(&mut expected) {
        baseline::shake256(input.as_slice(), out);
    }
    shake256_fixed(inputs[0], &mut single);
    shake256x2_fixed(inputs, &mut pair);
    assert_eq!(single, expected[0]);
    assert_eq!(pair, expected);
}

#[test]
fn fixed_one_block_and_general_fallback() {
    fixed::<0, 0>();
    fixed::<0, 32>();
    fixed::<7, 16>();
    fixed::<32, 64>();
    fixed::<34, 839>();
    fixed::<34, 840>();
    fixed::<34, 841>();
    fixed::<36, 16>();
    fixed::<58, 32>();
    fixed::<64, 16>();
    fixed::<66, 64>();
    fixed::<72, 32>();
    fixed::<76, 32>();
    fixed::<79, 32>();
    fixed::<80, 16>();
    fixed::<81, 16>();
    fixed::<135, 136>();
    fixed::<136, 137>();
    fixed::<137, 1>();
    fixed::<167, 168>();
    fixed::<168, 169>();
    fixed::<169, 512>();
    fixed::<272, 64>();
    fixed::<273, 409>();
    fixed::<336, 169>();
    fixed::<832, 32>();
    fixed::<1312, 64>();
}

// Check every capacity word as well as both output streams. Calling the
// paired schedule directly exercises its rotated constants on native hosts.
#[test]
fn full_paired_schedule_matches_two_scalar_states() {
    use super::permutation::{Word, permute, permute_paired};

    let mut scalar: [[u64; 25]; 2] = core::array::from_fn(|lane| {
        core::array::from_fn(|i| {
            let start = 8 * i + 71 * lane;
            u64::from_le_bytes(core::array::from_fn(|j| (start + j) as u8))
        })
    });
    let mut paired = core::array::from_fn(|i| Pair::pack([scalar[0][i], scalar[1][i]]));
    for _ in 0..5 {
        for state in &mut scalar {
            permute(state);
        }
        permute_paired(&mut paired);
        for (i, word) in paired.iter().enumerate() {
            assert_eq!(word.unpack(), [scalar[0][i], scalar[1][i]]);
        }
    }
}

// Exercise both Wasm schedules even on hosts where Pair emulates two words.
// Construct the padded lanes independently of the fixed-array packer.
#[test]
fn short_prefix_schedule_matches_both_domains() {
    use super::permutation::{Word, permute_prefix};

    for n in 0..=80 {
        let messages = inputs(n);
        for suffix in [ETHEREUM, SHAKE] {
            let padded = messages.each_ref().map(|message| {
                let mut bytes = [0; 88];
                bytes[..n].copy_from_slice(message);
                bytes[n] = suffix;
                bytes
            });
            let mut prefix = core::array::from_fn(|i| {
                Pair::pack(
                    padded
                        .each_ref()
                        .map(|s| u64::from_le_bytes(s.as_chunks::<8>().0[i])),
                )
            });
            let mut scalar = prefix.map(|word| word.unpack()[0]);
            permute_prefix(&mut scalar);
            permute_prefix(&mut prefix);
            assert_eq!(scalar[..4], prefix.map(|word| word.unpack()[0])[..4]);
            for (lane, message) in messages.iter().enumerate() {
                let mut expected = [0; 32];
                if suffix == ETHEREUM {
                    expected = baseline::keccak256(message);
                } else {
                    baseline::shake256(message, &mut expected);
                }
                for (word, bytes) in prefix.iter().zip(expected.as_chunks::<8>().0) {
                    assert_eq!(
                        &word.unpack()[lane].to_le_bytes(),
                        bytes,
                        "n={n}, lane={lane}"
                    );
                }
            }
        }
    }
}
