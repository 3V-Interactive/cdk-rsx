//! One invocation hashes the whole cohort. Staging owns all message and
//! output storage. Each timed call constructs fresh states and writes every
//! output, including the scalar tail of an odd paired cohort.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash::{baseline, keccak as k};
use std::hint::black_box;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backend {
    Baseline,
    Scalar,
    Fixed,
    Simd2,
    Simd2Fixed,
}

trait Hash<const M: usize> {
    fn baseline(input: &[u8], out: &mut [u8; M]);
    fn scalar(input: &[u8], out: &mut [u8; M]);
    fn fixed<const N: usize>(input: &[u8; N], out: &mut [u8; M]);
    fn pair(inputs: [&[u8]; 2], out: &mut [[u8; M]; 2]);
    fn pair_fixed<const N: usize>(inputs: [&[u8; N]; 2], out: &mut [[u8; M]; 2]);
}

struct Ethereum;

impl Hash<32> for Ethereum {
    fn baseline(input: &[u8], out: &mut [u8; 32]) {
        *out = baseline::keccak256(input);
    }

    fn scalar(input: &[u8], out: &mut [u8; 32]) {
        *out = k::keccak256_scalar(input);
    }

    fn fixed<const N: usize>(input: &[u8; N], out: &mut [u8; 32]) {
        *out = k::keccak256_fixed(input);
    }

    fn pair(inputs: [&[u8]; 2], out: &mut [[u8; 32]; 2]) {
        let mut state = k::Keccak256x2::new();
        state.update(inputs).unwrap();
        *out = state.finalize();
    }

    fn pair_fixed<const N: usize>(inputs: [&[u8; N]; 2], out: &mut [[u8; 32]; 2]) {
        *out = k::keccak256x2_fixed(inputs);
    }
}

macro_rules! xof {
    ($name:ident, $one:ident, $fixed:ident, $pair:ident, $pair_fixed:ident) => {
        struct $name;

        impl<const M: usize> Hash<M> for $name {
            fn baseline(input: &[u8], out: &mut [u8; M]) {
                baseline::$one(input, out);
            }

            fn scalar(input: &[u8], out: &mut [u8; M]) {
                k::$one(input, out);
            }

            fn fixed<const N: usize>(input: &[u8; N], out: &mut [u8; M]) {
                k::$fixed(input, out);
            }

            fn pair(inputs: [&[u8]; 2], out: &mut [[u8; M]; 2]) {
                let mut state = k::$pair::new();
                state.update(inputs).unwrap();
                state
                    .finalize()
                    .squeeze(out.each_mut().map(|s| s.as_mut_slice()))
                    .unwrap();
            }

            fn pair_fixed<const N: usize>(inputs: [&[u8; N]; 2], out: &mut [[u8; M]; 2]) {
                k::$pair_fixed(inputs, out);
            }
        }
    };
}

xof!(
    Shake128,
    shake128,
    shake128_fixed,
    Shake128x2,
    shake128x2_fixed
);
xof!(
    Shake256,
    shake256,
    shake256_fixed,
    Shake256x2,
    shake256x2_fixed
);

struct Fixture<H, const M: usize> {
    hash: std::marker::PhantomData<H>,
    backend: Backend,
    inputs: Vec<Vec<u8>>,
    outputs: Vec<[u8; M]>,
    expected: Vec<[u8; M]>,
    ran: bool,
}

// The first word makes record IDs distinct even for consecutive seeds. The
// generator supplies public benchmark data only, never key or signing entropy.
fn message(mut seed: u64, size: usize) -> Vec<u8> {
    let mut bytes = vec![0; size];
    for chunk in bytes.chunks_mut(8) {
        chunk.copy_from_slice(&seed.to_le_bytes()[..chunk.len()]);
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    }
    bytes
}

impl<H: Hash<M>, const M: usize> Fixture<H, M> {
    fn prepare(params: &Params, backend: Backend) -> Result<Self, String> {
        if !(1..=500).contains(&params.batch)
            || params.message_len > 1024 * 1024
            || params
                .message_len
                .checked_mul(params.batch)
                .is_none_or(|n| n > 64 * 1024 * 1024)
        {
            return Err("Keccak cohort exceeds benchmark bounds".into());
        }
        if params.distinct
            && ((params.message_len == 0 && params.batch > 1)
                || (params.message_len == 1 && params.batch > 256))
        {
            return Err("too few distinct messages at this length".into());
        }
        let mut inputs = Vec::with_capacity(params.batch);
        let mut expected = vec![[0; M]; params.batch];
        for (i, out) in expected.iter_mut().enumerate() {
            let index = if params.distinct { i as u64 } else { 0 };
            let msg = message(params.seed.wrapping_add(index), params.message_len);
            // Cross-check the timed control with the local scalar and every
            // candidate with RustCrypto. No state survives setup.
            if backend == Backend::Baseline {
                H::scalar(&msg, out);
            } else {
                H::baseline(&msg, out);
            }
            inputs.push(msg);
        }
        Ok(Self {
            hash: std::marker::PhantomData,
            backend,
            inputs,
            outputs: vec![[0; M]; params.batch],
            expected,
            ran: false,
        })
    }

    fn single(&mut self, i: usize) {
        let msg = black_box(self.inputs[i].as_slice());
        let out = black_box(&mut self.outputs[i]);
        if self.backend == Backend::Baseline {
            H::baseline(msg, out);
        } else if matches!(self.backend, Backend::Fixed | Backend::Simd2Fixed) {
            fixed_size!(
                msg.len(),
                N,
                H::fixed::<N>(msg.try_into().unwrap(), out),
                H::scalar(msg, out)
            );
        } else {
            H::scalar(msg, out);
        }
    }
}

// "fixed" dispatches only the listed short sizes. Other lengths use exactly
// the generic API, so every default harness size still does its requested work.
macro_rules! fixed_size {
    ($len:expr, $n:ident, $fixed:expr, $general:expr) => {
        match $len {
            32 => {
                const $n: usize = 32;
                $fixed
            }
            34 => {
                const $n: usize = 34;
                $fixed
            }
            36 => {
                const $n: usize = 36;
                $fixed
            }
            58 => {
                const $n: usize = 58;
                $fixed
            }
            64 => {
                const $n: usize = 64;
                $fixed
            }
            66 => {
                const $n: usize = 66;
                $fixed
            }
            72 => {
                const $n: usize = 72;
                $fixed
            }
            76 => {
                const $n: usize = 76;
                $fixed
            }
            80 => {
                const $n: usize = 80;
                $fixed
            }
            _ => $general,
        }
    };
}
use fixed_size;

impl<H: Hash<M>, const M: usize> Operation for Fixture<H, M> {
    fn operations_per_run(&self) -> usize {
        self.inputs.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        let mut i = 0;
        if matches!(self.backend, Backend::Simd2 | Backend::Simd2Fixed) {
            while i + 1 < self.inputs.len() {
                let msgs = black_box([self.inputs[i].as_slice(), self.inputs[i + 1].as_slice()]);
                let out: &mut [[u8; M]; 2] =
                    black_box(&mut self.outputs[i..i + 2]).try_into().unwrap();
                if self.backend == Backend::Simd2Fixed {
                    fixed_size!(
                        msgs[0].len(),
                        N,
                        H::pair_fixed::<N>(msgs.map(|s| s.try_into().unwrap()), out),
                        H::pair(msgs, out)
                    );
                } else {
                    H::pair(msgs, out);
                }
                i += 2;
            }
        }
        while i < self.inputs.len() {
            self.single(i);
            i += 1;
        }
        self.ran = true;
        self.outputs.iter().fold(0u64, |sum, out| {
            sum.rotate_left(7) ^ u64::from_le_bytes(black_box(out)[..8].try_into().unwrap())
        })
    }

    fn check(&mut self) -> Result<(), String> {
        if !std::mem::take(&mut self.ran) {
            return Err("Keccak cohort has no new results".into());
        }
        for (i, (out, expected)) in self.outputs.iter_mut().zip(&self.expected).enumerate() {
            if out != expected {
                return Err(format!("Keccak/SHAKE output mismatch at item {i}"));
            }
            // Avoid accepting stale outputs on a second sample or after warmup.
            out.fill(0);
        }
        Ok(())
    }
}

pub fn cases() -> Vec<Case> {
    let mut result = Vec::new();
    macro_rules! family {
        ($hash:ident, $m:literal, $prefix:literal, $name:literal) => {{
            macro_rules! case {
                ($backend:ident, $suffix:literal, $detail:literal) => {
                    result.push(Case {
                        id: concat!($prefix, "-", $suffix),
                        description: concat!(
                            $name,
                            ", ",
                            stringify!($m),
                            " output bytes, ",
                            $detail,
                            ", full cohort checked"
                        ),
                        prepare: |p| {
                            Ok(Box::new(Fixture::<$hash, $m>::prepare(
                                p,
                                Backend::$backend,
                            )?))
                        },
                    });
                };
            }
            case!(Baseline, "baseline", "RustCrypto");
            case!(Scalar, "scalar", "scalar");
            case!(
                Fixed,
                "fixed",
                "scalar fixed at 32/34/36/58/64/66/72/76/80 B, generic elsewhere"
            );
            case!(Simd2, "simd2", "paired SIMD128 with scalar tail");
            case!(
                Simd2Fixed,
                "simd2-fixed",
                "paired SIMD128 with scalar tail, fixed at 32/34/36/58/64/66/72/76/80 B, generic elsewhere"
            );
        }};
    }
    family!(Ethereum, 32, "keccak256", "Ethereum Keccak-256");
    family!(Shake128, 840, "shake128-840", "SHAKE128");
    family!(Shake256, 64, "shake256-64", "SHAKE256");
    family!(Shake256, 16, "shake256-16", "SHAKE256");
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;

    fn params(message_len: usize, batch: usize, distinct: bool) -> Params {
        Params {
            message_len,
            batch,
            seed: u64::MAX,
            pattern: Pattern::Valid,
            distinct,
        }
    }

    #[test]
    fn all_backends_hash_identical_complete_cohorts() {
        let cases = cases();
        assert_eq!(cases.len(), 20);
        assert_eq!(
            cases
                .iter()
                .map(|case| case.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            cases.len()
        );
        for group in cases.chunks_exact(5) {
            for (size, count, distinct) in [
                (0, 1, true),
                (32, 8, false),
                (34, 3, true),
                (36, 3, true),
                (58, 3, true),
                (64, 100, true),
                (66, 3, true),
                (72, 3, true),
                (76, 3, true),
                (80, 3, true),
                (136, 3, true),
                (168, 3, true),
                (257, 3, true),
            ] {
                let mut reference = None;
                for case in group {
                    let mut op = (case.prepare)(&params(size, count, distinct)).unwrap();
                    assert_eq!(op.operations_per_run(), count);
                    assert!(op.check().is_err());
                    for sample in 0..2 {
                        let checksum = op.run(sample);
                        op.check().unwrap();
                        assert_eq!(*reference.get_or_insert(checksum), checksum, "{}", case.id);
                    }
                }
            }
        }
    }

    #[test]
    fn check_rejects_last_byte_of_either_lane_and_tail() {
        let mut op =
            Fixture::<Shake128, 840>::prepare(&params(34, 3, true), Backend::Simd2Fixed).unwrap();
        for row in 0..3 {
            op.run(row as u64);
            op.outputs[row][839] ^= 1;
            assert!(op.check().is_err());
        }
        op.run(3);
        op.check().unwrap();
    }

    #[test]
    fn bounded_and_distinct_before_allocation() {
        let prepare = |p| Fixture::<Ethereum, 32>::prepare(&p, Backend::Simd2);
        for p in [
            params(1, 0, true),
            params(1, 501, false),
            params(usize::MAX, 2, true),
            params(1024 * 1024, 65, false),
            params(0, 2, true),
            params(1, 257, true),
        ] {
            assert!(prepare(p).is_err());
        }
        let mut op = prepare(params(32, 500, true)).unwrap();
        assert_eq!(
            op.inputs
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            500
        );
        op.run(1);
        op.check().unwrap();
        let repeated = prepare(params(32, 85, false)).unwrap();
        assert!(repeated.inputs.iter().all(|m| m == &repeated.inputs[0]));
    }
}
