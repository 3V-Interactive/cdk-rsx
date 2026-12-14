//! One public known answer per scheme. Pair hash operations within each
//! signature and import the raw public key on every verification.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_lean_xmss as xmss;
use cdk_rsx_crypto_slhdsa as slh;
use std::hint::black_box;

const XMSS_LEN: usize = xmss::PUBLIC_KEY_BYTES + xmss::MESSAGE_BYTES + xmss::SIGNATURE_BYTES;
const XMSS: &[u8; XMSS_LEN] =
    include_bytes!("../../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat");

// NIST ACVP SLH-DSA sigVer group 25, tcId 337. The 2026-12-14 fixture
// concatenates the decoded pk, message, context and signature from the
// SDK projection. See cdk-rsx/crates/crypto/slhdsa/tests/vectors/LICENSE-NIST.
const SLH_MESSAGE: usize = 6408;
const SLH_CONTEXT: usize = 141;
const SLH_LEN: usize = slh::PUBLIC_KEY_BYTES + SLH_MESSAGE + SLH_CONTEXT + slh::SIGNATURE_BYTES;
const SLH: &[u8; SLH_LEN] = include_bytes!("slhdsa-sigver-337.kat");

pub fn cases() -> [Case; 2] {
    [
        Case {
            id: "lean-xmss.verify.paired",
            description: "leanXMSS paired verification, one known answer, 36-byte message, invalid final path",
            prepare: |p| {
                prepare(p, XMSS, xmss::MESSAGE_BYTES, |row| {
                    let (pk, rest) = row.split_at(xmss::PUBLIC_KEY_BYTES);
                    let (message, signature) = rest.split_at(xmss::MESSAGE_BYTES);
                    xmss::verify_bytes_paired(pk, message, signature)
                })
            },
        },
        Case {
            id: "slhdsa-shake-128s.verify.paired",
            description: "SLH-DSA-SHAKE-128s paired verification, ACVP 337, 6408-byte message, 141-byte context, invalid final path",
            prepare: |p| {
                prepare(p, SLH, SLH_MESSAGE, |row| {
                    let (pk, rest) = row.split_at(slh::PUBLIC_KEY_BYTES);
                    let (message, rest) = rest.split_at(SLH_MESSAGE);
                    let (context, signature) = rest.split_at(SLH_CONTEXT);
                    slh::PublicKey::from_bytes(pk)
                        .expect("fixed-width public key")
                        .verify_paired(message, context, signature)
                })
            },
        },
    ]
}

struct Verify<const N: usize> {
    records: Vec<[u8; N]>,
    verify: fn(&[u8; N]) -> bool,
    expected: Vec<bool>,
    actual: Vec<bool>,
}

fn prepare<const N: usize>(
    p: &Params,
    kat: &[u8; N],
    message_len: usize,
    verify: fn(&[u8; N]) -> bool,
) -> Result<Box<dyn Operation>, String> {
    if p.message_len != message_len || !(1..=500).contains(&p.batch) {
        return Err(format!(
            "expected {message_len}-byte messages and batch 1..=500"
        ));
    }
    if p.distinct && p.batch > 1 {
        return Err("only one known answer available, use repeated inputs for batches".into());
    }
    let mut records = vec![*kat; p.batch];
    let mut expected = Vec::with_capacity(p.batch);
    for (i, row) in records.iter_mut().enumerate() {
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        if !valid {
            // Change the final authentication path node, keeping all lengths intact.
            row[N - 1] ^= 1;
        }
        expected.push(valid);
    }
    Ok(Box::new(Verify {
        records,
        verify,
        expected,
        actual: Vec::with_capacity(p.batch),
    }))
}

impl<const N: usize> Operation for Verify<N> {
    fn operations_per_run(&self) -> usize {
        self.records.len()
    }

    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = iteration;
        for row in black_box(&self.records) {
            let valid = black_box((self.verify)(row));
            self.actual.push(valid);
            checksum = checksum.rotate_left(7) ^ u64::from(valid);
        }
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.actual.drain(..).eq(self.expected.iter().copied()) {
            return Err("missing or incorrect public signature verdict".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slh_fixture_matches_acvp_sigver_337() {
        let source =
            include_str!("../../../../cdk-rsx/crates/crypto/slhdsa/tests/vectors/sigver.json");
        let (_, tail) = source.split_once("\"tcId\": 337,").unwrap();
        let (row, _) = tail.split_once('}').unwrap();
        assert!(row.contains("\"testPassed\": true"));
        let (pk, rest) = SLH.split_at(slh::PUBLIC_KEY_BYTES);
        let (message, rest) = rest.split_at(SLH_MESSAGE);
        let (context, signature) = rest.split_at(SLH_CONTEXT);
        for (field, bytes) in [
            ("pk", pk),
            ("message", message),
            ("context", context),
            ("signature", signature),
        ] {
            let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
            assert!(row.contains(&format!("\"{field}\": \"{hex}\"")), "{field}");
        }
    }

    #[test]
    fn staged_verdicts_and_admission() {
        for (case, message_len) in cases().into_iter().zip([36, 6408]) {
            let mut p = Params {
                message_len,
                batch: 1,
                seed: 1,
                pattern: Pattern::Valid,
                distinct: true,
            };
            for (pattern, verdict) in [(Pattern::Valid, 1), (Pattern::Invalid, 0)] {
                p.pattern = pattern;
                let mut op = (case.prepare)(&p).unwrap();
                assert_eq!(op.operations_per_run(), 1);
                assert!(op.check().is_err());
                assert_eq!(op.run(0), verdict);
                op.check().unwrap();
                assert!(op.check().is_err());
            }
            p.batch = 3;
            assert!((case.prepare)(&p).is_err());
            p.distinct = false;
            p.pattern = Pattern::Mixed;
            let mut op = (case.prepare)(&p).unwrap();
            assert_eq!(op.operations_per_run(), 3);
            for i in 0u64..2 {
                assert_eq!(op.run(i), i.rotate_left(21) ^ (1 << 14) ^ 1);
                op.check().unwrap();
            }
            for batch in [0, 501] {
                assert!((case.prepare)(&Params { batch, ..p }).is_err());
            }
            p.message_len -= 1;
            assert!((case.prepare)(&p).is_err());
        }
    }
}
