// SPDX-License-Identifier: Apache-2.0

use k256::elliptic_curve::{bigint::U256, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::Scalar;

#[path = "../src/arithmetic/prepared/generator_wide_recode.rs"]
mod generator_wide;
#[path = "../src/arithmetic/prepared/fresh_qwindow_recode.rs"]
mod qwindow;
#[path = "../src/arithmetic/prepared/window8_recode.rs"]
mod window8;

fn sha256(input: &[u8]) -> [u8; 32] {
    Sha256::digest(input).into()
}

fn component_scalar(low: u64, high: u64) -> Scalar {
    let mut bytes = [0; 32];
    bytes[16..24].copy_from_slice(&high.to_be_bytes());
    bytes[24..].copy_from_slice(&low.to_be_bytes());
    <Scalar as Reduce<U256>>::reduce_bytes(&bytes.into())
}

#[test]
fn recoder_reconstructs_carry_boundaries_and_both_signs() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        (127, 0),
        (128, 0),
        (255, 0),
        (256, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
        (0xaaaaaaaaaaaaaaaa, 0x5555555555555555),
    ];
    for index in 0..64 {
        let bytes = sha256(&[index]);
        cases.push((
            u64::from_be_bytes(bytes[..8].try_into().unwrap()),
            u64::from_be_bytes(bytes[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut digits = [42; 129];
            window8::recode(lo, hi, negative, &mut digits);
            let value = component_scalar(lo, hi);
            let mut reconstructed = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut previous = None;
            for (position, &digit) in digits.iter().enumerate() {
                if digit != 0 {
                    assert_ne!(digit & 1, 0);
                    assert!(digit.unsigned_abs() <= 127);
                    if let Some(previous) = previous {
                        assert!(position - previous >= 8);
                    }
                    previous = Some(position);
                    let absolute = Scalar::from(digit.unsigned_abs() as u64);
                    reconstructed += (if digit < 0 { -absolute } else { absolute }) * power;
                }
                power += power;
            }
            assert_eq!(reconstructed, if negative { -value } else { value });
            // This input executes the 255+1 window before a carry reaches bit128.
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(digits[0], if negative { 1 } else { -1 });
                assert_eq!(digits[128], if negative { -1 } else { 1 });
                assert!(digits[1..128].iter().all(|&digit| digit == 0));
            }
        }
    }
}

fn boundary<const W: usize>() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        (63, 0),
        (64, 0),
        (127, 0),
        (128, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
    ];
    for i in 0..64 {
        let h = sha256(&[i]);
        cases.push((
            u64::from_be_bytes(h[..8].try_into().unwrap()),
            u64::from_be_bytes(h[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut ds = [0; 129];
            qwindow::recode::<W>(lo, hi, negative, &mut ds);
            let input = component_scalar(lo, hi);
            let mut got = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut last = None;
            for (i, &d) in ds.iter().enumerate() {
                if d != 0 {
                    assert!(d.unsigned_abs() < (1 << (W - 1)));
                    assert_eq!(d & 1, 1);
                    if let Some(last) = last {
                        assert!(i - last >= W);
                    }
                    last = Some(i);
                    let mag = Scalar::from(d.unsigned_abs() as u64);
                    got += (if d < 0 { -mag } else { mag }) * power;
                }
                power += power;
            }
            assert_eq!(got, if negative { -input } else { input });
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(ds[0], if negative { 1 } else { -1 });
                assert_eq!(ds[128], if negative { -1 } else { 1 });
                assert!(ds[1..128].iter().all(|&d| d == 0));
            }
        }
    }
}
#[test]
fn exact_private_recoder_reconstructs_all_widths_and_128_bit_signed_carries() {
    boundary::<3>();
    boundary::<4>();
    boundary::<5>();
    boundary::<6>();
}

fn check_recode<const W: usize>() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        ((1u64 << (W - 1)) - 1, 0),
        (1u64 << (W - 1), 0),
        ((1u64 << W) - 1, 0),
        (1u64 << W, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
        (0xaaaaaaaaaaaaaaaa, 0x5555555555555555),
    ];
    for i in 0..128u64 {
        let h = sha256(&i.to_be_bytes());
        cases.push((
            u64::from_be_bytes(h[..8].try_into().unwrap()),
            u64::from_be_bytes(h[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut out = [222i16; 129];
            generator_wide::recode::<W>(lo, hi, negative, &mut out);
            let expected = component_scalar(lo, hi);
            let mut actual = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut prev = None;
            for (index, &digit) in out.iter().enumerate() {
                if digit != 0 {
                    assert_eq!(digit & 1, 1);
                    assert!(usize::from(digit.unsigned_abs()) < (1 << (W - 1)));
                    if let Some(prev) = prev {
                        assert!(index - prev >= W)
                    }
                    prev = Some(index);
                    let d = Scalar::from(u64::from(digit.unsigned_abs()));
                    actual += (if digit < 0 { -d } else { d }) * power;
                }
                power += power;
            }
            assert_eq!(actual, if negative { -expected } else { expected });
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(out[0], if negative { 1 } else { -1 });
                assert_eq!(out[128], if negative { -1 } else { 1 });
                assert!(out[1..128].iter().all(|&d| d == 0));
            }
        }
    }
}
#[test]
fn signed_wide_recoders_reconstruct_every_width_carry_sign_and_glv_edge() {
    check_recode::<8>();
    check_recode::<10>();
    check_recode::<12>();
    check_recode::<14>();
}
