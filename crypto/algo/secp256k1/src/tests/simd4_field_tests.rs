use k256::{FieldElement as F, PublicField1, PublicField4 as F4};
fn native(bytes: &[u8; 32]) -> F {
    Option::<F>::from(F::from_bytes(bytes.into())).unwrap()
}
fn equal(actual: F4, expected: [F; 4]) {
    assert_eq!(
        actual.to_canonical_bytes(),
        expected.map(|v| <[u8; 32]>::from(v.to_bytes()))
    );
}
fn random(state: &mut u64) -> [u8; 32] {
    let mut bytes = [0; 32];
    for out in bytes.chunks_mut(8) {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        out.copy_from_slice(&state.to_be_bytes());
    }
    // Almost every 256-bit string is canonical; retain the full limb range.
    let p = [
        255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255, 255, 254, 255, 255, 252, 47,
    ];
    if bytes >= p {
        bytes[0] &= 127;
    }
    bytes
}
#[test]
fn simd4_radix26_scalar_model_matches_k256_all_operations_and_magnitude8() {
    let mut state = 0xa11c_e55a_5128_2626;
    for iteration in 0..1024 {
        let a = core::array::from_fn(|_| random(&mut state));
        let b = core::array::from_fn(|_| random(&mut state));
        let na = a.map(|v| native(&v));
        let nb = b.map(|v| native(&v));
        let va = F4::from_canonical_bytes(&a).unwrap();
        let vb = F4::from_canonical_bytes(&b).unwrap();
        equal(va.mul(&vb), core::array::from_fn(|i| na[i] * nb[i]));
        equal(va.square(), na.map(|v| v.square()));
        equal(va.add(&vb), core::array::from_fn(|i| na[i] + nb[i]));
        equal(va.negate(1), na.map(|v| v.negate(1)));
        let ma = (iteration % 8 + 1) as u32;
        let mb = (iteration / 8 % 8 + 1) as u32;
        equal(
            va.mul_small(ma).mul(&vb.mul_small(mb)),
            core::array::from_fn(|i| na[i].mul_single(ma) * nb[i].mul_single(mb)),
        );
        equal(
            va.mul_small(8).square(),
            na.map(|v| v.mul_single(8).square()),
        );
        let loose = va.negate(1).add(&vb).mul_small(2);
        equal(
            loose.normalize_weak().mul(&va),
            core::array::from_fn(|i| (na[i].negate(1) + nb[i]).mul_single(2) * na[i]),
        );
        let lanes = loose.to_lanes();
        equal(
            F4::from_lanes(&lanes),
            core::array::from_fn(|i| (na[i].negate(1) + nb[i]).mul_single(2)),
        );
        for mask in 0..16 {
            equal(
                F4::select(&va, &vb, mask),
                core::array::from_fn(|i| if mask & (1 << i) != 0 { nb[i] } else { na[i] }),
            );
        }
    }
}

#[test]
fn simd4_paired_convolution_sparse_diagonals_and_signed_cancellation() {
    fn limb(index: usize) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        for bit in 26 * index..(26 * (index + 1)).min(256) {
            bytes[31 - bit / 8] |= 1 << (bit % 8);
        }
        bytes
    }
    for i in 0..10 {
        for j in 0..10 {
            let left = native(&limb(i));
            let left_pair = native(&limb(i ^ 1));
            let right = native(&limb(j));
            let right_pair = native(&limb(j ^ 1));
            let a = [left, left_pair, left, (left + left_pair).normalize()];
            let b = [
                right,
                right_pair,
                right_pair,
                (right + right_pair).normalize(),
            ];
            // These include same-sign, opposite-sign and exact-zero pair
            // differences, with sparse output in every convolution degree.
            // Compare with the complete independent scalar field backend.
            let va = F4::from_canonical_bytes(&a.map(|v| v.to_bytes().into())).unwrap();
            let vb = F4::from_canonical_bytes(&b.map(|v| v.to_bytes().into())).unwrap();
            for magnitude in [1, 8] {
                let x = va.mul_small(magnitude);
                let y = vb.mul_small(magnitude);
                equal(
                    x.mul(&y),
                    core::array::from_fn(|lane| {
                        a[lane].mul_single(magnitude) * b[lane].mul_single(magnitude)
                    }),
                );
                equal(x.square(), a.map(|v| v.mul_single(magnitude).square()));
            }
        }
    }
}
#[test]
fn simd4_field_canonical_boundaries_zero_masks_and_carry_edges() {
    let p = [
        255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255, 255, 254, 255, 255, 252, 47,
    ];
    let mut pm1 = p;
    pm1[31] -= 1;
    let mut one = [0; 32];
    one[31] = 1;
    let values = [[0; 32], one, pm1, [0x7f; 32]];
    let v = F4::from_canonical_bytes(&values).unwrap();
    let n = values.map(|v| native(&v));
    assert_eq!(v.zero_mask(), 1);
    assert!(F4::from_canonical_bytes(&[p; 4]).is_none());
    assert!(PublicField1::from_canonical_bytes(&p).is_none());
    assert!(F4::from_canonical_bytes(&[[255; 32]; 4]).is_none());
    for a in 1..=8 {
        for b in 1..=8 {
            equal(
                v.mul_small(a).mul(&v.mul_small(b)),
                core::array::from_fn(|i| n[i].mul_single(a) * n[i].mul_single(b)),
            );
        }
    }
    assert_eq!(v.add(&v.negate(1)).zero_mask(), 15);
    equal(v.add(&v.negate(1)).normalize(), [F::ZERO; 4]);
    for magnitude in 1..=30 {
        equal(
            v.mul_small(magnitude).negate(magnitude),
            n.map(|f| f.mul_single(magnitude).negate(magnitude)),
        );
    }
    for bit in 0..256 {
        let mut v = [0; 32];
        v[31 - bit / 8] = 1 << (bit % 8);
        let value = F4::from_canonical_bytes(&[v; 4]).unwrap();
        let n = native(&v);
        equal(value.mul_small(8).square(), [n.mul_single(8).square(); 4]);
    }
}
