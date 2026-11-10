use super::*;
use crate::{ChaCha20Poly1305, Poly1305WideKey};
use hex_literal::hex;
use std::{vec, vec::Vec};
fn bytes(mut seed: u64, n: usize) -> Vec<u8> {
    (0..n)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
        .collect()
}
fn exercise(
    count: usize,
    n: usize,
    shared: bool,
    pattern: u8,
    ragged: bool,
    backend: ChaChaCohortBackend,
) {
    let keys: Vec<[u8; 32]> = (0..if shared { 1 } else { count })
        .map(|i| bytes(i as u64 + 3, 32).try_into().unwrap())
        .collect();
    let nonces: Vec<[u8; 12]> = (0..count)
        .map(|i| (i as u128 + 0x93716).to_be_bytes()[4..].try_into().unwrap())
        .collect();
    let aads: Vec<Vec<u8>> = (0..count)
        .map(|i| bytes(i as u64 + 31, if ragged { i % 34 } else { 32 }))
        .collect();
    let plain: Vec<Vec<u8>> = (0..count)
        .map(|i| {
            bytes(
                i as u64 + 73,
                if ragged {
                    [0, 1, 31, 128, 513][i % 5]
                } else {
                    n
                },
            )
        })
        .collect();
    let mut bodies = plain.clone();
    let mut tags = vec![[0; 16]; count];
    for i in 0..count {
        tags[i] = ChaCha20Poly1305::new(&keys[if shared { 0 } else { i }])
            .seal(&nonces[i], &aads[i], &mut bodies[i])
            .unwrap();
        if pattern == 1 || (pattern == 2 && i % 2 != 0) {
            tags[i][i % 16] ^= 1 << (i % 8);
        }
    }
    let mut records: Vec<_> = bodies
        .iter_mut()
        .enumerate()
        .map(|(i, body)| ChaChaOpenRecord {
            nonce: &nonces[i],
            aad: &aads[i],
            body,
            tag: &tags[i],
        })
        .collect();
    let mut verdicts = vec![Err(Error::MessageTooLong); count];
    let key_set = if shared {
        ChaChaKeySet::Shared(&keys[0])
    } else {
        ChaChaKeySet::Distinct(&keys)
    };
    chachapoly_open_cohort(key_set, &mut records, &mut verdicts, backend).unwrap();
    drop(records);
    assert_eq!(verdicts.len(), count);
    for i in 0..count {
        let valid = pattern == 0 || (pattern == 2 && i % 2 == 0);
        assert_eq!(
            verdicts[i],
            if valid {
                Ok(())
            } else {
                Err(Error::Authentication)
            }
        );
        if valid {
            assert_eq!(bodies[i], plain[i]);
        } else {
            assert!(bodies[i].iter().all(|&b| b == 0));
        }
    }
}
#[test]
fn exact100_distinct_and_one_key_open_every_byte_and_verdict() {
    for backend in [ChaChaCohortBackend::Simd4, ChaChaCohortBackend::Simd4Poly2] {
        for shared in [false, true] {
            for n in [
                0, 1, 15, 16, 17, 32, 63, 64, 65, 128, 129, 255, 256, 257, 511, 512, 513, 2048,
                2049,
            ] {
                for pattern in 0..3 {
                    exercise(100, n, shared, pattern, false, backend);
                }
            }
            for pattern in 0..3 {
                exercise(100, 0, shared, pattern, true, backend);
            }
        }
    }
}
#[test]
fn cohort_tails_and_admission_counts() {
    for backend in [ChaChaCohortBackend::Simd4, ChaChaCohortBackend::Simd4Poly2] {
        for count in [0, 1, 2, 3, 4, 5, 7, 8, 99, 100, 101, 500] {
            for shared in [false, true] {
                exercise(count, 32, shared, 2, false, backend);
            }
        }
    }
    let key = [0; 32];
    let nonce = [0; 12];
    let tag = [0; 16];
    let mut body = [0x73; 17];
    let mut records = [ChaChaOpenRecord {
        nonce: &nonce,
        aad: &[],
        body: &mut body,
        tag: &tag,
    }];
    let mut results = [Err(Error::InvalidCustomization)];
    assert_eq!(
        chachapoly_open_cohort(
            ChaChaKeySet::Distinct(&[]),
            &mut records,
            &mut results,
            ChaChaCohortBackend::Simd4Poly2
        ),
        Err(ChaChaCohortError::RecordCount)
    );
    assert_eq!(records[0].body, &[0x73; 17]);
    assert_eq!(results, [Err(Error::InvalidCustomization)]);
    assert_eq!(
        chachapoly_open_cohort(
            ChaChaKeySet::Shared(&key),
            &mut records,
            &mut [],
            ChaChaCohortBackend::Simd4Poly2
        ),
        Err(ChaChaCohortError::RecordCount)
    );
    assert_eq!(records[0].body, &[0x73; 17]);
}
#[test]
fn paired26bit_arithmetic_matches_independent_poly1305() {
    for seed in 0..20 {
        let keys = if seed == 0 {
            [[0xff; 32]; 2]
        } else {
            [
                bytes(seed, 32).try_into().unwrap(),
                bytes(seed + 37, 32).try_into().unwrap(),
            ]
        };
        for aad_len in [0, 1, 15, 16, 17, 32, 33] {
            let a = [bytes(seed + 3, aad_len), bytes(seed + 53, aad_len)];
            for n in [0, 1, 15, 16, 17, 32, 63, 64, 65, 128, 256, 512, 2048] {
                let bodies = [bytes(seed + 71, n), bytes(seed + 117, n)];
                let actual = poly2::tags(&keys, [&a[0], &a[1]], [&bodies[0], &bodies[1]]);
                for lane in 0..2 {
                    assert_eq!(
                        actual[lane],
                        Poly1305WideKey::new(&keys[lane]).aead_tag(&a[lane], &bodies[lane])
                    );
                }
            }
        }
    }
    let keys = [[0xff; 32]; 2];
    let bodies = [vec![0xff; 65537], vec![0xff; 65537]];
    let actual = poly2::tags(&keys, [&[], &[]], [&bodies[0], &bodies[1]]);
    assert_eq!(
        actual[0],
        Poly1305WideKey::new(&keys[0]).aead_tag(&[], &bodies[0])
    );
    assert_eq!(actual[0], actual[1]);
}
#[test]
fn rfc8439_quad_and_independent_lane_failure_wiping() {
    let key = hex!("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
    let nonce = hex!("070000004041424344454647");
    let aad = hex!("50515253c0c1c2c3c4c5c6c7");
    let cipher = hex!(
        "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116"
    );
    let plain=b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    let good = hex!("1ae10b594f09e26a7e902ecbd0600691");
    for backend in [ChaChaCohortBackend::Simd4, ChaChaCohortBackend::Simd4Poly2] {
        for damaged in [false, true] {
            let mut bodies = [cipher; 4];
            let mut tags = [good; 4];
            let mut aads = [aad; 4];
            if damaged {
                tags[1][0] ^= 1;
                bodies[2][17] ^= 1;
                aads[3][0] ^= 1;
            }
            let mut records: Vec<_> = bodies
                .iter_mut()
                .enumerate()
                .map(|(i, b)| ChaChaOpenRecord {
                    nonce: &nonce,
                    aad: &aads[i],
                    body: b,
                    tag: &tags[i],
                })
                .collect();
            let mut results = [Err(Error::MessageTooLong); 4];
            chachapoly_open_cohort(
                ChaChaKeySet::Shared(&key),
                &mut records,
                &mut results,
                backend,
            )
            .unwrap();
            drop(records);
            for i in 0..4 {
                if !damaged || i == 0 {
                    assert_eq!(results[i], Ok(()));
                    assert_eq!(&bodies[i], plain);
                } else {
                    assert_eq!(results[i], Err(Error::Authentication));
                    assert!(bodies[i].iter().all(|&b| b == 0));
                }
            }
        }
        for bit in 0..128 {
            let mut bodies = [cipher; 4];
            let mut tags = [good; 4];
            for lane in 0..4 {
                tags[lane][bit / 8] ^= 1 << (bit % 8);
            }
            let mut records: Vec<_> = bodies
                .iter_mut()
                .enumerate()
                .map(|(i, body)| ChaChaOpenRecord {
                    nonce: &nonce,
                    aad: &aad,
                    body,
                    tag: &tags[i],
                })
                .collect();
            let mut results = [Ok(()); 4];
            chachapoly_open_cohort(
                ChaChaKeySet::Shared(&key),
                &mut records,
                &mut results,
                backend,
            )
            .unwrap();
            drop(records);
            assert_eq!(results, [Err(Error::Authentication); 4]);
            assert!(bodies.iter().flatten().all(|&b| b == 0));
        }
    }
}
