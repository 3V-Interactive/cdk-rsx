use k256::elliptic_curve::point::AffineCoordinates;
use k256::elliptic_curve::{PrimeField, bigint::U256, group::Group, ops::Reduce};
use k256::{
    NativeVerificationTable as Table, ProjectivePoint as P, PublicKey, PublicSimd4Equation as Eqn,
    PublicSimd4Schedule as Schedule, PublicSimd4Workspace, Scalar,
};
fn scalar(v: &[u8; 32]) -> Scalar {
    Option::<Scalar>::from(Scalar::from_repr((*v).into())).unwrap()
}
fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect()
}
fn main() {
    let keys: Vec<_> = (1..=129u64)
        .map(|i| PublicKey::from_affine((P::GENERATOR * Scalar::from(i)).to_affine()).unwrap())
        .collect();
    let tables: Vec<_> = keys.iter().map(Table::from_public_key).collect();
    let refs: Vec<_> = tables.iter().collect();
    let mut state = Box::new(PublicSimd4Workspace::<129>::default());
    let mut checked = 0;
    for n in [
        0usize, 1, 2, 3, 4, 5, 7, 15, 17, 31, 33, 99, 100, 101, 127, 128, 129,
    ] {
        let mut eq = Vec::new();
        let mut expected = Vec::new();
        for i in 0..n {
            let a = secp::sha256(&(i as u64 * 137 + n as u64).to_le_bytes());
            let b = secp::sha256(&a);
            let mut k = <Scalar as Reduce<U256>>::reduce_bytes(&a.into());
            let mut l = <Scalar as Reduce<U256>>::reduce_bytes(&b.into());
            match i % 9 {
                0 => {
                    k = Scalar::ZERO;
                    l = Scalar::ZERO
                }
                1 => {
                    k = -Scalar::from((i + 1) as u64);
                    l = Scalar::ONE
                }
                2 => {
                    k = Scalar::from((i + 1) as u64);
                    l = -Scalar::ONE
                }
                3 => {
                    k = Scalar::ONE;
                    l = Scalar::ZERO
                }
                4 => {
                    k = Scalar::ZERO;
                    l = -Scalar::ONE
                }
                _ => {}
            }
            let p = P::GENERATOR * k + P::from(*keys[i].as_affine()) * l;
            let mut r = <Scalar as Reduce<U256>>::reduce_bytes(&p.to_affine().x());
            let mut valid = !bool::from(p.is_identity());
            if i % 7 == 0 {
                r += Scalar::ONE;
                valid = false;
            }
            let value = if i % 11 == 0 {
                valid = false;
                None
            } else {
                Some(Eqn { k, l, r })
            };
            eq.push(value);
            expected.push(valid);
        }
        for schedule in [Schedule::FixedQuartets, Schedule::DenseMixedAdds] {
            let mut out = vec![true; n + 2];
            assert!(state.verify_with_g12(&refs[..n], &eq, &mut out, schedule));
            assert_eq!(&out[..n], &expected);
            assert_eq!(&out[n..], &[true, true]);
            checked += n;
        }
    }
    let rare=PublicKey::from_sec1_bytes(&hex("04fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd036414336b1aa62eb77c1973025cbcbea9740eed8eacdab8772268b395064453269d1d3")).unwrap();
    let table = Table::from_public_key(&rare);
    let delta = scalar(
        &hex("000000000000000000000000000000014551231950b75fc4402da1722fc9baee")
            .try_into()
            .unwrap(),
    );
    let gx = <Scalar as Reduce<U256>>::reduce_bytes(&P::GENERATOR.to_affine().x());
    for n in [1usize, 2, 3, 4, 5, 7, 9] {
        let eq: Vec<_> = (0..n)
            .map(|i| {
                Some(match i % 4 {
                    0 => Eqn {
                        k: Scalar::ZERO,
                        l: Scalar::ONE,
                        r: Scalar::from(2u64),
                    },
                    1 => Eqn {
                        k: Scalar::ONE,
                        l: Scalar::ZERO,
                        r: gx + delta,
                    },
                    2 => Eqn {
                        k: Scalar::ZERO,
                        l: Scalar::ZERO,
                        r: Scalar::ONE,
                    },
                    _ => Eqn {
                        k: Scalar::ONE,
                        l: Scalar::ZERO,
                        r: gx,
                    },
                })
            })
            .collect();
        for schedule in [Schedule::FixedQuartets, Schedule::DenseMixedAdds] {
            let mut out = vec![false; n];
            assert!(state.verify_with_g12(&vec![&table; n], &eq, &mut out, schedule));
            for i in 0..n {
                assert_eq!(out[i], i % 4 == 0 || i % 4 == 3);
            }
            checked += n;
        }
    }
    #[derive(Clone)]
    struct Row {
        key: Vec<u8>,
        digest: [u8; 32],
        signature: Vec<u8>,
        hint: Vec<u8>,
    }
    let fixtures=std::fs::read_to_string("/srv/shared/code/newstack/playground/crypto-lanes-20261025-r4/ecdsa_simd/crypto/algo/secp256k1/tests/vectors/fresh-many-keys100.csv").unwrap();
    let base: Vec<_> = fixtures
        .lines()
        .skip(1)
        .map(|l| {
            let v: Vec<_> = l.split(',').collect();
            Row {
                key: hex(v[0]),
                digest: hex(v[1]).try_into().unwrap(),
                signature: hex(v[2]),
                hint: hex(v[3]),
            }
        })
        .collect();
    assert_eq!(base.len(), 100);
    let mut ws = Box::new(secp::Simd4FreshEcdsaWorkspace::<100>::default());
    let mut fresh = 0;
    for schedule in [Schedule::FixedQuartets, Schedule::DenseMixedAdds] {
        for pattern in 0..3 {
            let mut rows = base.clone();
            for (i, r) in rows.iter_mut().enumerate() {
                if pattern == 1 || pattern == 2 && i % 2 == 1 {
                    r.digest[0] ^= 1;
                }
            }
            let items: Vec<_> = rows
                .iter()
                .map(|r| secp::FreshEcdsaItem {
                    public_key: &r.key,
                    digest: &r.digest,
                    signature: &r.signature,
                    inverse_hint: &r.hint,
                })
                .collect();
            let mut out = [true; 101];
            secp::verify_fresh_simd4_batch_prehash_with_hints(
                &items,
                secp::LowSPolicy::RequireLowS,
                &mut ws,
                &mut out,
                schedule,
            )
            .unwrap();
            for (i, r) in rows.iter().enumerate() {
                assert_eq!(
                    out[i],
                    secp::verify_prehash_with_hint(
                        &r.key,
                        &r.digest,
                        &r.signature,
                        &r.hint,
                        secp::LowSPolicy::RequireLowS
                    )
                    .unwrap()
                );
            }
            assert!(out[100]);
            fresh += 100;
        }
        for index in [0usize, 37, 99] {
            let mut rows = base.clone();
            rows[index].hint.fill(0);
            let items: Vec<_> = rows
                .iter()
                .map(|r| secp::FreshEcdsaItem {
                    public_key: &r.key,
                    digest: &r.digest,
                    signature: &r.signature,
                    inverse_hint: &r.hint,
                })
                .collect();
            let mut out = [true; 100];
            let error = secp::verify_fresh_simd4_batch_prehash_with_hints(
                &items,
                secp::LowSPolicy::RequireLowS,
                &mut ws,
                &mut out,
                schedule,
            )
            .unwrap_err();
            assert_eq!(error.index, index);
            assert_eq!(out, [true; 100]);
        }
    }
    println!(
        "ECDSA PASS typed_equations={checked} fresh_record_verdicts={fresh} atomic_error_positions=0,37,99 both_schedules=true tails_through129=true rare_x_and_ineligible_r_plus_n=true"
    );
}
