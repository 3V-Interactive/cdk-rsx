//! Actual one/two/four-block calls to the separate general-key AES32 primitive.
use crate::{
    api,
    fixture::{byte_checksum, fixture_bytes},
};
use cdk_rsx_crypto_aes::Aes128;
use std::hint::black_box;
pub const PROFILE_ID: &str = cdk_rsx_crypto_aes::PROFILE_ID;
pub const CASES: &[(&str, usize)] = &[("aes32-block", 1), ("aes32-pair", 2), ("aes32-four", 4)];
pub fn width(case_id: &str) -> Option<usize> {
    CASES
        .iter()
        .find_map(|&(name, n)| if name == case_id { Some(n) } else { None })
}
pub struct Work {
    aes: Aes128,
    width: usize,
    input: Vec<[u8; 16]>,
    output: Vec<[u8; 16]>,
    expected: Vec<[u8; 16]>,
}
fn key(seed: u64) -> [u8; 16] {
    fixture_bytes(seed ^ 0x41455333324b4559, 0)
}
fn inputs(seed: u64, count: usize) -> Vec<[u8; 16]> {
    (0..count)
        .map(|i| fixture_bytes(seed ^ 0x41455333324d5347, i as u64))
        .collect()
}
impl Work {
    pub fn new(case_id: &str, batch: u16, seed: u64) -> Option<Self> {
        let width = width(case_id)?;
        let aes = Aes128::new(&key(seed));
        let input = inputs(seed, batch as usize * width);
        let mut expected = vec![[0; 16]; input.len()];
        for (input, output) in input.iter().zip(&mut expected) {
            aes.encrypt_block(input, output)
        }
        Some(Self {
            aes,
            width,
            output: vec![[0; 16]; input.len()],
            input,
            expected,
        })
    }
    #[inline(never)]
    pub fn kernel(&mut self) {
        let aes = black_box(&self.aes);
        match self.width {
            1 => {
                for (input, output) in black_box(&self.input)
                    .iter()
                    .zip(black_box(&mut self.output))
                {
                    aes.encrypt_block(black_box(input), black_box(output))
                }
            }
            2 => {
                for (input, output) in black_box(&self.input)
                    .chunks_exact(2)
                    .zip(black_box(&mut self.output).chunks_exact_mut(2))
                {
                    aes.encrypt_two(
                        black_box(input.try_into().unwrap()),
                        black_box(output.try_into().unwrap()),
                    );
                }
            }
            4 => {
                for (input, output) in black_box(&self.input)
                    .chunks_exact(4)
                    .zip(black_box(&mut self.output).chunks_exact_mut(4))
                {
                    aes.encrypt_four(
                        black_box(input.try_into().unwrap()),
                        black_box(output.try_into().unwrap()),
                    );
                }
            }
            _ => unreachable!(),
        }
        black_box(&self.output);
    }
    pub fn check(&self, checksums: &mut [u64]) -> bool {
        for (blocks, checksum) in self.output.chunks_exact(self.width).zip(checksums) {
            let bytes = blocks.iter().flatten().copied().collect::<Vec<_>>();
            *checksum = byte_checksum(&bytes);
        }
        self.output == self.expected
    }
}
pub fn probe(cases: &[api::AesCase]) -> api::ByteProbe {
    let mut result = api::ByteProbe {
        ok: false,
        error: String::new(),
        outputs: Vec::new(),
    };
    if cases.is_empty()
        || cases.len() > 64
        || cases.iter().any(|case| ![1, 2, 4].contains(&case.blocks))
    {
        result.error = "AES32 probe admits1..64 cases of1/2/4 blocks".into();
        return result;
    }
    for case in cases {
        let aes = Aes128::new(&case.key);
        let mut output = [[0xa5; 16]; 4];
        match case.blocks {
            1 => aes.encrypt_block(&case.input[0], &mut output[0]),
            2 => aes.encrypt_two(
                case.input[..2].try_into().unwrap(),
                (&mut output[..2]).try_into().unwrap(),
            ),
            4 => aes.encrypt_four(&case.input, &mut output),
            _ => unreachable!(),
        }
        #[cfg(feature = "aes-simd")]
        {
            // Target-check the general secret-key SIMD schedule and all eight
            // real lanes against this independently measured AES32 primitive.
            let simd = cdk_rsx_crypto_aes::Aes128Simd::new(&case.key);
            let input: [[u8; 16]; 8] = std::array::from_fn(|i| {
                std::array::from_fn(|j| case.input[i % 4][j] ^ if i < 4 { 0 } else { (i as u8).wrapping_mul(29).wrapping_add(j as u8) })
            });
            let mut encrypted = [[0u8; 16]; 8];
            simd.encrypt_eight(&input, &mut encrypted);
            // Exercise every generic-key narrow typed API against the pinned
            // AES32 oracle. Keep the existing endpoint reply/schema unchanged.
            for i in 0..8 {
                let mut reference = [0u8; 16];
                aes.encrypt_block(&input[i], &mut reference);
                let mut single = [0xa5u8; 16];
                simd.encrypt_block(&input[i], &mut single);
                let mut in_place = input[i];
                simd.encrypt_block_in_place(&mut in_place);
                if single != reference || in_place != reference {
                    result.error = "general-key SIMD AES block output mismatch".into();
                    return result;
                }
            }
            for pair in input.chunks_exact(2) {
                let pair: &[[u8; 16]; 2] = pair.try_into().unwrap();
                let mut reference = [[0u8; 16]; 2];
                aes.encrypt_two(pair, &mut reference);
                let mut output = [[0xa5u8; 16]; 2];
                simd.encrypt_two(pair, &mut output);
                let mut in_place = *pair;
                simd.encrypt_two_in_place(&mut in_place);
                if output != reference || in_place != reference {
                    result.error = "general-key SIMD AES pair output mismatch".into();
                    return result;
                }
            }
            for quartet in input.chunks_exact(4) {
                let quartet: &[[u8; 16]; 4] = quartet.try_into().unwrap();
                let mut reference = [[0u8; 16]; 4];
                aes.encrypt_four(quartet, &mut reference);
                let mut output = [[0xa5u8; 16]; 4];
                simd.encrypt_four(quartet, &mut output);
                let mut in_place = *quartet;
                simd.encrypt_four_in_place(&mut in_place);
                if output != reference || in_place != reference {
                    result.error = "general-key SIMD AES four-block output mismatch".into();
                    return result;
                }
            }
            for i in 0..8 {
                let mut reference = [0; 16];
                aes.encrypt_block(&input[i], &mut reference);
                if encrypted[i] != reference {
                    result.error = "general-key SIMD AES output mismatch".into();
                    return result;
                }
            }
        }
        result.outputs.push(
            output[..case.blocks as usize]
                .iter()
                .flatten()
                .copied()
                .collect::<Vec<_>>()
                .into(),
        );
    }
    result.ok = true;
    result
}
pub fn reference_cases(seed: u64) -> Vec<api::AesCase> {
    let mut cases = (0..32)
        .map(|i| api::AesCase {
            key: fixture_bytes(seed ^ 0x4145534b4154, i),
            input: std::array::from_fn(|j| fixture_bytes(seed ^ 0x414553494e, i * 4 + j as u64)),
            blocks: [1, 2, 4][i as usize % 3],
        })
        .collect::<Vec<_>>();
    cases[0].key = std::array::from_fn(|i| i as u8);
    cases[0].input[0] = std::array::from_fn(|i| (i * 17) as u8);
    cases
}
#[cfg(not(target_family = "wasm"))]
pub fn oracle(key: &[u8; 16], blocks: &[[u8; 16]]) -> Vec<u8> {
    use aes::cipher::{BlockEncrypt, KeyInit};
    let aes = aes::Aes128Enc::new(key.into());
    let mut output = Vec::with_capacity(blocks.len() * 16);
    for input in blocks {
        let mut block = (*input).into();
        aes.encrypt_block(&mut block);
        output.extend_from_slice(&block)
    }
    output
}
#[cfg(not(target_family = "wasm"))]
pub fn oracle_checksums(case_id: &str, batch: u16, seed: u64) -> Option<Vec<u64>> {
    let width = width(case_id)?;
    let input = inputs(seed, batch as usize * width);
    let key = key(seed);
    Some(
        input
            .chunks_exact(width)
            .map(|blocks| byte_checksum(&oracle(&key, blocks)))
            .collect(),
    )
}
