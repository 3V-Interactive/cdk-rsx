//! Candidate fixtures; reusable algorithms contain no IC or benchmark code.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_symmetric::{self as s, ChaChaBackend as Backend};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Kind {
    Xor(Backend, bool),
    HChaCha,
    Poly(bool),
    Verify,
    Aead {
        x: bool,
        backend: Backend,
        open: bool,
        records: bool,
    },
}
enum Prepared {
    ChaCha(s::ChaCha20Key),
    Poly(s::Poly1305WideKey),
    Cipher(s::ChaCha20Poly1305Wide),
    XCipher(s::XChaCha20Poly1305Wide),
}
struct Item {
    key: [u8; 32],
    nonce: [u8; 24],
    aad: [u8; 32],
    plain: Vec<u8>,
    ciphertext: Vec<u8>,
    body: Vec<u8>,
    expected: Vec<u8>,
    tag: [u8; 16],
    output: [u8; 32],
    expected_output: [u8; 32],
    success: bool,
    expected_success: bool,
    prepared: Option<Prepared>,
}
struct Fixture {
    kind: Kind,
    items: Vec<Item>,
    shared: Option<Prepared>,
    ran: bool,
}
fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut v = seed;
    (0..n)
        .map(|_| {
            v ^= v << 13;
            v ^= v >> 7;
            v ^= v << 17;
            v as u8
        })
        .collect()
}
fn counter(iteration: u64, count: usize, index: usize) -> [u8; 12] {
    let value = iteration as u128 * count as u128 + index as u128;
    value.to_be_bytes()[4..]
        .try_into()
        .expect("bounded 96-bit record counter")
}
fn reference_seal(
    x: bool,
    key: &[u8; 32],
    nonce: &[u8; 24],
    aad: &[u8],
    body: &mut [u8],
) -> [u8; 16] {
    if x {
        s::XChaCha20Poly1305::new(key)
            .seal(nonce, aad, body)
            .expect("fixture length")
    } else {
        s::ChaCha20Poly1305::new(key)
            .seal(nonce[..12].try_into().expect("nonce"), aad, body)
            .expect("fixture length")
    }
}
fn prepare(p: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("ChaCha candidate fixture exceeds bounded bytes/batch".into());
    }
    // Setup-only probes run the selected backend, including actual Wasm SIMD,
    // at final counters that the upstream stream wrapper cannot represent.
    // They are outside the timed body and remain in setup trace accounting.
    match kind {
        Kind::Xor(backend, _) | Kind::Aead { backend, .. } => counter_probe(backend)?,
        _ => {}
    }
    let records = matches!(kind, Kind::Aead { records: true, .. });
    if records && p.distinct {
        return Err("prepared record cases require distinct=false; input/AAD and nonces still vary per record".into());
    }
    let mut items = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let seed = p.seed.wrapping_add(if p.distinct { i as u64 } else { 0 });
        let record_seed = seed.wrapping_add(if records { i as u64 + 1 } else { 0 });
        let key: [u8; 32] = bytes(seed ^ 0x834df3871, 32).try_into().expect("key");
        let mut nonce: [u8; 24] = bytes(record_seed ^ 0xf138daf27, 24)
            .try_into()
            .expect("nonce");
        if records {
            nonce[..12].copy_from_slice(&counter(0, p.batch, i));
        }
        let aad: [u8; 32] = bytes(record_seed ^ 0xc9a781e, 32).try_into().expect("aad");
        let plain = bytes(record_seed, p.message_len);
        let mut ciphertext = plain.clone();
        let mut expected = plain.clone();
        let mut expected_output = [0; 32];
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        let mut expected_success = true;
        match kind {
            Kind::Xor(..) => s::chacha20_xor_reference(
                &key,
                nonce[..12].try_into().expect("nonce"),
                1,
                &mut expected,
            )
            .expect("fixture length"),
            Kind::HChaCha => expected_output
                .copy_from_slice(&s::hchacha20(&key, nonce[..16].try_into().expect("nonce"))),
            Kind::Poly(_) | Kind::Verify => {
                expected_output[..16].copy_from_slice(&s::poly1305_tag(&key, &plain));
                expected_success = !matches!(kind, Kind::Verify) || valid;
            }
            Kind::Aead { x, open, .. } => {
                expected_output[..16].copy_from_slice(&reference_seal(
                    x,
                    &key,
                    &nonce,
                    &aad,
                    &mut ciphertext,
                ));
                if open {
                    expected_success = valid;
                    if !valid {
                        expected.fill(0);
                    }
                } else {
                    expected.copy_from_slice(&ciphertext);
                }
            }
        }
        let mut tag: [u8; 16] = expected_output[..16].try_into().expect("tag");
        if (matches!(kind, Kind::Verify) || matches!(kind, Kind::Aead { open: true, .. })) && !valid
        {
            tag[if i % 2 == 0 { 0 } else { 15 }] ^= 1;
        }
        let prepared = if p.distinct || i == 0 {
            match kind {
                Kind::Xor(_, true) => Some(Prepared::ChaCha(s::ChaCha20Key::new(&key))),
                Kind::Poly(true) | Kind::Verify => {
                    Some(Prepared::Poly(s::Poly1305WideKey::new(&key)))
                }
                Kind::Aead {
                    x: false,
                    backend,
                    records: true,
                    ..
                } => Some(Prepared::Cipher(s::ChaCha20Poly1305Wide::new(
                    &key, backend,
                ))),
                Kind::Aead {
                    x: true,
                    backend,
                    records: true,
                    ..
                } => Some(Prepared::XCipher(s::XChaCha20Poly1305Wide::new(
                    &key, backend,
                ))),
                _ => None,
            }
        } else {
            None
        };
        items.push(Item {
            key,
            nonce,
            aad,
            body: plain.clone(),
            plain,
            ciphertext,
            expected,
            tag,
            output: [0; 32],
            expected_output,
            success: false,
            expected_success,
            prepared,
        });
    }
    let shared = if p.distinct {
        None
    } else {
        items[0].prepared.take()
    };
    Ok(Box::new(Fixture {
        kind,
        items,
        shared,
        ran: false,
    }))
}

fn counter_probe(backend: Backend) -> Result<(), String> {
    let key = s::ChaCha20Key::new(&[0x37; 32]);
    let nonce = [0x91; 12];
    for (start, lengths) in [
        (u32::MAX, &[1usize, 3, 4, 15, 16, 17, 31, 32, 63, 64][..]),
        (u32::MAX - 3, &[192usize, 193, 255, 256][..]),
    ] {
        for &n in lengths {
            let mut actual = vec![0x73; n];
            let mut expected = actual.clone();
            for (i, part) in expected.chunks_mut(64).enumerate() {
                for (byte, stream) in part.iter_mut().zip(key.block(&nonce, start + i as u32)) {
                    *byte ^= stream;
                }
            }
            apply_xor(backend, &key, &nonce, start, &mut actual)
                .map_err(|e| format!("counter probe: {e:?}"))?;
            if actual != expected {
                return Err(format!(
                    "final-counter output differs for {backend:?}, {start}, {n}"
                ));
            }
        }
        let capacity = (u32::MAX as u64 + 1 - start as u64) as usize * 64;
        let mut over = vec![0x73; capacity + 1];
        if apply_xor(backend, &key, &nonce, start, &mut over) != Err(s::Error::MessageTooLong)
            || over.iter().any(|&b| b != 0x73)
        {
            return Err(format!("counter overflow mutated output for {backend:?}"));
        }
    }
    Ok(())
}

fn apply_xor(
    backend: Backend,
    key: &s::ChaCha20Key,
    nonce: &[u8; 12],
    counter: u32,
    body: &mut [u8],
) -> Result<(), s::Error> {
    match backend {
        Backend::Words => key.xor_words(nonce, counter, body),
        Backend::Simd => key.xor_simd(nonce, counter, body),
        Backend::Simd4 => key.xor_simd4(nonce, counter, body),
    }
}
fn xor(backend: Backend, key: &s::ChaCha20Key, nonce: &[u8; 12], body: &mut [u8]) {
    apply_xor(backend, key, nonce, 1, body).expect("bounded fixture");
}
impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }
    fn run(&mut self, iteration: u64) -> u64 {
        let mut sum = 0u64;
        let count = self.items.len();
        for (i, item) in self.items.iter_mut().enumerate() {
            if matches!(self.kind, Kind::Aead { records: true, .. }) {
                item.nonce[..12].copy_from_slice(&counter(iteration, count, i));
            }
            let retained = self.shared.as_ref().or(item.prepared.as_ref());
            let key = black_box(&item.key);
            let nonce = black_box(&item.nonce);
            let aad = black_box(&item.aad);
            item.success = true;
            match self.kind {
                Kind::Xor(backend, prepared) => {
                    item.body.copy_from_slice(black_box(&item.plain));
                    if prepared {
                        let Some(Prepared::ChaCha(k)) = retained else {
                            unreachable!()
                        };
                        xor(
                            backend,
                            k,
                            nonce[..12].try_into().expect("nonce"),
                            &mut item.body,
                        );
                    } else {
                        xor(
                            backend,
                            &s::ChaCha20Key::new(key),
                            nonce[..12].try_into().expect("nonce"),
                            &mut item.body,
                        );
                    }
                }
                Kind::HChaCha => item.output.copy_from_slice(&s::hchacha20_simd(
                    key,
                    nonce[..16].try_into().expect("nonce"),
                )),
                Kind::Poly(prepared) => {
                    let tag = if prepared {
                        let Some(Prepared::Poly(k)) = retained else {
                            unreachable!()
                        };
                        k.tag(black_box(&item.plain))
                    } else {
                        s::Poly1305WideKey::new(key).tag(black_box(&item.plain))
                    };
                    item.output[..16].copy_from_slice(&tag);
                }
                Kind::Verify => {
                    let Some(Prepared::Poly(k)) = retained else {
                        unreachable!()
                    };
                    item.success = k.verify(black_box(&item.plain), black_box(&item.tag));
                }
                Kind::Aead {
                    x,
                    backend,
                    open,
                    records,
                } => {
                    item.body.copy_from_slice(black_box(if open {
                        &item.ciphertext
                    } else {
                        &item.plain
                    }));
                    macro_rules! perform {
                        ($cipher:expr, $nonce:expr) => {{
                            if open {
                                item.success = $cipher
                                    .open($nonce, aad, &mut item.body, black_box(&item.tag))
                                    .is_ok();
                            } else {
                                item.output[..16].copy_from_slice(
                                    &$cipher
                                        .seal($nonce, aad, &mut item.body)
                                        .expect("fixture length"),
                                );
                            }
                        }};
                    }
                    if records {
                        match retained {
                            Some(Prepared::Cipher(c)) => {
                                perform!(c, nonce[..12].try_into().expect("nonce"))
                            }
                            Some(Prepared::XCipher(c)) => perform!(c, nonce),
                            _ => unreachable!(),
                        }
                    } else if x {
                        perform!(s::XChaCha20Poly1305Wide::new(key, backend), nonce);
                    } else {
                        perform!(
                            s::ChaCha20Poly1305Wide::new(key, backend),
                            nonce[..12].try_into().expect("nonce")
                        );
                    }
                }
            }
            black_box(item.body.as_slice());
            black_box(item.output);
            black_box(item.success);
            sum = sum.rotate_left(7)
                ^ u64::from_le_bytes(item.output[..8].try_into().expect("sum"))
                ^ item.success as u64;
            if let Some(byte) = item.body.first() {
                sum ^= *byte as u64;
            }
        }
        self.ran = true;
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("candidate operation has not run".into());
        }
        for (i, item) in self.items.iter_mut().enumerate() {
            if let Kind::Aead {
                x, records: true, ..
            } = self.kind
            {
                item.expected.copy_from_slice(&item.plain);
                item.expected_output[..16].copy_from_slice(&reference_seal(
                    x,
                    &item.key,
                    &item.nonce,
                    &item.aad,
                    &mut item.expected,
                ));
            }
            let correct = match self.kind {
                Kind::Xor(..) => item.body == item.expected,
                Kind::HChaCha | Kind::Poly(_) => item.output == item.expected_output,
                Kind::Verify => item.success == item.expected_success,
                Kind::Aead { open: true, .. } => {
                    item.body == item.expected && item.success == item.expected_success
                }
                Kind::Aead { open: false, .. } => {
                    item.body == item.expected && item.output == item.expected_output
                }
            };
            if !correct {
                return Err(format!("complete ChaCha candidate output mismatch at {i}"));
            }
        }
        Ok(())
    }
}
pub(crate) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "chacha20-words-fresh",
            description: "Scalar word XOR candidate with fresh key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Words, false)),
        },
        Case {
            id: "chacha20-words-prepared",
            description: "Scalar word XOR candidate with retained key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Words, true)),
        },
        Case {
            id: "chacha20-simd-fresh",
            description: "One-block SIMD candidate with fresh key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Simd, false)),
        },
        Case {
            id: "chacha20-simd-prepared",
            description: "One-block SIMD candidate with retained key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Simd, true)),
        },
        Case {
            id: "chacha20-simd4-fresh",
            description: "Four-block SIMD candidate with fresh key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Simd4, false)),
        },
        Case {
            id: "chacha20-simd4-prepared",
            description: "Four-block SIMD candidate with retained key words and restore",
            prepare: |p| prepare(p, Kind::Xor(Backend::Simd4, true)),
        },
        Case {
            id: "hchacha20-simd",
            description: "One-block SIMD HChaCha20 candidate including fresh key words",
            prepare: |p| prepare(p, Kind::HChaCha),
        },
        Case {
            id: "poly1305-wide-fresh",
            description: "Widened 26-bit limbs candidate including fresh one-time key setup",
            prepare: |p| prepare(p, Kind::Poly(false)),
        },
        Case {
            id: "poly1305-wide-prepared",
            description: "Widened limbs with retained public one-time test key only",
            prepare: |p| prepare(p, Kind::Poly(true)),
        },
        Case {
            id: "poly1305-wide-verify",
            description: "Widened limbs with constant-time complete tag comparison",
            prepare: |p| prepare(p, Kind::Verify),
        },
        Case {
            id: "chachapoly-wide-words-seal-fresh",
            description: "chachapoly widened Poly1305/words seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Words,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-words-open-fresh",
            description: "chachapoly widened Poly1305/words open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Words,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-words-seal-records",
            description: "chachapoly widened Poly1305/words, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Words,
                        open: false,
                        records: true,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-words-seal-fresh",
            description: "xchachapoly widened Poly1305/words seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Words,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-words-open-fresh",
            description: "xchachapoly widened Poly1305/words open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Words,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-words-seal-records",
            description: "xchachapoly widened Poly1305/words, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Words,
                        open: false,
                        records: true,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd-seal-fresh",
            description: "chachapoly widened Poly1305/simd seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd-open-fresh",
            description: "chachapoly widened Poly1305/simd open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd-seal-records",
            description: "chachapoly widened Poly1305/simd, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd,
                        open: false,
                        records: true,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd-seal-fresh",
            description: "xchachapoly widened Poly1305/simd seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd-open-fresh",
            description: "xchachapoly widened Poly1305/simd open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd-seal-records",
            description: "xchachapoly widened Poly1305/simd, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd,
                        open: false,
                        records: true,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd4-seal-fresh",
            description: "chachapoly widened Poly1305/simd4 seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd4,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd4-open-fresh",
            description: "chachapoly widened Poly1305/simd4 open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd4,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "chachapoly-wide-simd4-seal-records",
            description: "chachapoly widened Poly1305/simd4, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: false,
                        backend: Backend::Simd4,
                        open: false,
                        records: true,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd4-seal-fresh",
            description: "xchachapoly widened Poly1305/simd4 seal, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd4,
                        open: false,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd4-open-fresh",
            description: "xchachapoly widened Poly1305/simd4 open with complete failure wipe, fresh key setup and restore",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd4,
                        open: true,
                        records: false,
                    },
                )
            },
        },
        Case {
            id: "xchachapoly-wide-simd4-seal-records",
            description: "xchachapoly widened Poly1305/simd4, one retained key, distinct records and advancing nonces",
            prepare: |p| {
                prepare(
                    p,
                    Kind::Aead {
                        x: true,
                        backend: Backend::Simd4,
                        open: false,
                        records: true,
                    },
                )
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_candidates_execute_exact_100_and_check_all_outputs() {
        for case in cases() {
            for n in [32, 128, 512, 2048] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let p = Params {
                        batch: 100,
                        message_len: n,
                        pattern,
                        distinct: !case.id.ends_with("-records"),
                        seed: 73,
                    };
                    let mut operation = (case.prepare)(&p).unwrap();
                    assert_eq!(operation.operations_per_run(), 100);
                    for iteration in [0, 1, 17, u64::MAX] {
                        black_box(operation.run(iteration));
                        operation.check().unwrap();
                    }
                }
            }
        }
    }
}
