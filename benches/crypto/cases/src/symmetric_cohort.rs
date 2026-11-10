//! Exact-cohort authenticated open candidates. Setup stages independent
//! ciphertexts. Restore, key setup and temporary borrowed-carrier allocation
//! all stay inside run, including the matched per-record control.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_symmetric as s;
use core::hint::black_box;

#[derive(Clone, Copy)]
enum Backend {
    Reference,
    Simd4,
    Poly2,
}
struct Item {
    nonce: [u8; 12],
    aad: [u8; 32],
    plain: Vec<u8>,
    ciphertext: Vec<u8>,
    body: Vec<u8>,
    tag: [u8; 16],
    valid: bool,
}
struct Fixture {
    keys: Vec<[u8; 32]>,
    items: Vec<Item>,
    verdicts: Vec<Result<(), s::Error>>,
    backend: Backend,
    shared: bool,
    ran: bool,
}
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
fn prepare(p: &Params, backend: Backend, shared: bool) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("cohort needs bounded bytes and 1..=500 records".into());
    }
    if p.distinct == shared {
        return Err(
            "distinct-key case requires distinct=true; one-key records require distinct=false"
                .into(),
        );
    }
    let keys: Vec<[u8; 32]> = (0..if shared { 1 } else { p.batch })
        .map(|i| {
            bytes(p.seed.wrapping_add(i as u64) ^ 0x834df3871, 32)
                .try_into()
                .expect("key")
        })
        .collect();
    let mut items = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let seed = p.seed.wrapping_add(i as u64);
        let nonce = (i as u128 + 1).to_be_bytes()[4..]
            .try_into()
            .expect("nonce");
        let aad: [u8; 32] = bytes(seed ^ 0xc9a781e, 32).try_into().expect("aad");
        let plain = bytes(seed, p.message_len);
        let mut ciphertext = plain.clone();
        let mut tag = s::ChaCha20Poly1305::new(&keys[if shared { 0 } else { i }])
            .seal(&nonce, &aad, &mut ciphertext)
            .expect("bounded");
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        if !valid {
            tag[i % 16] ^= 1 << (i % 8);
        }
        items.push(Item {
            nonce,
            aad,
            body: ciphertext.clone(),
            plain,
            ciphertext,
            tag,
            valid,
        });
    }
    Ok(Box::new(Fixture {
        keys,
        items,
        verdicts: vec![Err(s::Error::MessageTooLong); p.batch],
        backend,
        shared,
        ran: false,
    }))
}
impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }
    fn run(&mut self, _iteration: u64) -> u64 {
        for item in &mut self.items {
            item.body.copy_from_slice(black_box(&item.ciphertext));
        }
        let keys = black_box(self.keys.as_slice());
        let mut records: Vec<_> = self
            .items
            .iter_mut()
            .map(|item| s::ChaChaOpenRecord {
                nonce: black_box(&item.nonce),
                aad: black_box(&item.aad),
                body: black_box(&mut item.body),
                tag: black_box(&item.tag),
            })
            .collect();
        match self.backend {
            Backend::Reference => {
                let common = if self.shared {
                    Some(s::ChaCha20Poly1305Wide::new(
                        &keys[0],
                        s::ChaChaBackend::Simd4,
                    ))
                } else {
                    None
                };
                for (i, (record, result)) in records.iter_mut().zip(&mut self.verdicts).enumerate()
                {
                    *result = match &common {
                        Some(c) => c.open(record.nonce, record.aad, record.body, record.tag),
                        None => s::ChaCha20Poly1305Wide::new(&keys[i], s::ChaChaBackend::Simd4)
                            .open(record.nonce, record.aad, record.body, record.tag),
                    };
                }
            }
            Backend::Simd4 | Backend::Poly2 => {
                let key_set = if self.shared {
                    s::ChaChaKeySet::Shared(&keys[0])
                } else {
                    s::ChaChaKeySet::Distinct(keys)
                };
                let backend = if matches!(self.backend, Backend::Poly2) {
                    s::ChaChaCohortBackend::Simd4Poly2
                } else {
                    s::ChaChaCohortBackend::Simd4
                };
                s::chachapoly_open_cohort(key_set, &mut records, &mut self.verdicts, backend)
                    .expect("admitted cohort");
            }
        }
        drop(records);
        let mut sum = 0u64;
        for (item, result) in self.items.iter().zip(&self.verdicts) {
            black_box(item.body.as_slice());
            black_box(result);
            sum = sum.rotate_left(7) ^ result.is_ok() as u64;
            if let Some(byte) = item.body.first() {
                sum ^= *byte as u64;
            }
            if let Some(byte) = item.body.last() {
                sum ^= (*byte as u64) << 8;
            }
        }
        self.ran = true;
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("cohort has not run".into());
        }
        for (i, (item, result)) in self.items.iter().zip(&self.verdicts).enumerate() {
            if *result
                != if item.valid {
                    Ok(())
                } else {
                    Err(s::Error::Authentication)
                }
                || if item.valid {
                    item.body != item.plain
                } else {
                    item.body.iter().any(|&b| b != 0)
                }
            {
                return Err(format!("complete cohort body/verdict differs at {i}"));
            }
        }
        Ok(())
    }
}
pub(crate) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "chachapoly-open-cohort-reference-distinct",
            description: "100 distinct keys/records: matched per-record SIMD4 Wide control; fresh keys and carrier allocation in call",
            prepare: |p| prepare(p, Backend::Reference, false),
        },
        Case {
            id: "chachapoly-open-cohort-simd4-distinct",
            description: "100 distinct keys/records: parallel block-zero and payload ChaCha; scalar Poly1305; fresh keys/carrier in call",
            prepare: |p| prepare(p, Backend::Simd4, false),
        },
        Case {
            id: "chachapoly-open-cohort-simd4poly2-distinct",
            description: "100 distinct keys/records: parallel block-zero/payload ChaCha plus two-lane Poly1305; fresh keys/carrier in call",
            prepare: |p| prepare(p, Backend::Poly2, false),
        },
        Case {
            id: "chachapoly-open-cohort-reference-one-key",
            description: "100 distinct records, one key constructed within call: matched per-record SIMD4 Wide control",
            prepare: |p| prepare(p, Backend::Reference, true),
        },
        Case {
            id: "chachapoly-open-cohort-simd4-one-key",
            description: "100 distinct records, one key decoded within call: parallel block-zero/payload ChaCha; scalar Poly1305",
            prepare: |p| prepare(p, Backend::Simd4, true),
        },
        Case {
            id: "chachapoly-open-cohort-simd4poly2-one-key",
            description: "100 distinct records, one key decoded within call: parallel block-zero/payload ChaCha plus two-lane Poly1305",
            prepare: |p| prepare(p, Backend::Poly2, true),
        },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_case_checks_exact100_primary_sizes_all_patterns_and_repeated_opens() {
        for case in cases() {
            for message_len in [32, 128, 256, 512, 2048] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let p = Params {
                        batch: 100,
                        message_len,
                        seed: 31,
                        pattern,
                        distinct: case.id.ends_with("-distinct"),
                    };
                    let mut op = (case.prepare)(&p).unwrap();
                    assert_eq!(op.operations_per_run(), 100);
                    for iteration in [0, 1, u64::MAX] {
                        black_box(op.run(iteration));
                        op.check().unwrap();
                    }
                }
            }
        }
    }
}
