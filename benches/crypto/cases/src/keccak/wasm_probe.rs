//! Standalone SIMD differential probe compiled as a test cdylib only.
//! See the 2026-12-13 PQ hash experiment for the isolated build commands.
//! A mismatch traps. These exports never form part of the IC case registry.
#[path = "../keccak.rs"]
mod adapter;
use cdk_rsx_crypto_bench_api::{Params, Pattern};
use cdk_rsx_crypto_hash::{baseline, keccak as k};

#[unsafe(no_mangle)]
pub extern "C" fn verify(seed: u32) {
    for n in [
        0, 1, 7, 8, 9, 32, 34, 36, 58, 64, 66, 72, 76, 80, 135, 136, 137, 167, 168, 169, 271, 272,
        273, 335, 336, 337, 4096,
    ] {
        let a: Vec<_> = (0..n).map(|i| seed.wrapping_add(i * 13) as u8).collect();
        let b: Vec<_> = (0..n)
            .map(|i| seed.wrapping_add(i * 11 + 3) as u8)
            .collect();
        let mut hash = k::Keccak256x2::new();
        let mut x = k::Shake128x2::new();
        let mut y = k::Shake256x2::new();
        for (l, r) in a.chunks(13).zip(b.chunks(13)) {
            hash.update([l, r]).unwrap();
            x.update([l, r]).unwrap();
            y.update([l, r]).unwrap();
        }
        let digests = [baseline::keccak256(&a), baseline::keccak256(&b)];
        assert_eq!(hash.finalize(), digests);
        assert_eq!(k::keccak256_scalar(&a), digests[0]);
        let mut x = x.finalize();
        let mut y = y.finalize();
        let mut xout = [[0; 847]; 2];
        let mut yout = [[0; 512]; 2];
        // Partial reads, exact boundaries, an empty read, then two full
        // SHAKE128 blocks in a single call and a split past the fifth block.
        let mut start = 0;
        for end in [17, 168, 168, 504, 839, 847] {
            x.squeeze(xout.each_mut().map(|lane| &mut lane[start..end]))
                .unwrap();
            start = end;
        }
        for i in (0..512).step_by(17) {
            let end = (i + 17).min(512);
            y.squeeze(yout.each_mut().map(|lane| &mut lane[i..end]))
                .unwrap();
        }
        for (i, msg) in [&a, &b].into_iter().enumerate() {
            let mut expected = [0; 847];
            baseline::shake128(msg, &mut expected);
            assert_eq!(xout[i], expected);
            let mut expected = [0; 512];
            baseline::shake256(msg, &mut expected);
            assert_eq!(yout[i], expected);
        }
        if n == 34 {
            let mut out = [[0; 840]; 2];
            let inputs = [&a, &b].map(|s| s.as_slice().try_into().unwrap());
            k::shake128x2_fixed::<34, 840>(inputs, &mut out);
            for (lane, stream) in out.iter().zip(&xout) {
                assert_eq!(lane, &stream[..840]);
            }
        }
        if n == 64 {
            let mut out = [[0; 16]; 2];
            let inputs = [&a, &b].map(|s| s.as_slice().try_into().unwrap());
            k::shake256x2_fixed::<64, 16>(inputs, &mut out);
            for (lane, stream) in out.iter().zip(&yout) {
                assert_eq!(lane, &stream[..16]);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn verify_cases() {
    for case in adapter::cases() {
        for (message_len, batch) in [
            (0, 1),
            (32, 8),
            (34, 3),
            (36, 3),
            (58, 3),
            (64, 100),
            (66, 3),
            (72, 3),
            (76, 3),
            (80, 3),
            (136, 3),
            (168, 3),
            (257, 3),
        ] {
            let mut op = (case.prepare)(&Params {
                message_len,
                batch,
                seed: 1,
                distinct: true,
                pattern: Pattern::Valid,
            })
            .unwrap();
            assert_eq!(op.operations_per_run(), batch);
            op.run(0);
            op.check().unwrap();
        }
    }
}
