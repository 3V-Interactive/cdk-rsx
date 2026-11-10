//! Differential tests of the fixed public-profile Montgomery recurrence.
//! Every input is public; this deterministic generator is only a test fixture.
const MASK: u32 = 0x7fff_ffff;
type Words = [u32; 102];
type Multiply = unsafe extern "C" fn(*mut u32, *const u32, *const u32, *const u32, u32);
unsafe extern "C" {
    fn br_i31_montymul(d: *mut u32, x: *const u32, y: *const u32, m: *const u32, inv: u32);
    fn rsx_rsa_public31_montymul(
        d: *mut u32,
        x: *const u32,
        y: *const u32,
        m: *const u32,
        inv: u32,
    );
    fn rsx_rsa_public31_compact_montymul(
        d: *mut u32,
        x: *const u32,
        y: *const u32,
        m: *const u32,
        inv: u32,
    );
    fn br_i31_to_monty(x: *mut u32, m: *const u32);
    fn rsx_rsa_public31_to_monty(x: *mut u32, m: *const u32);
}

fn decode(bytes: &[u8]) -> Words {
    assert_eq!(bytes.len(), 384);
    let mut words = [0; 102];
    words[0] = 3171; // BearSSL's 3072-bit length encoding: 99*32 + 3.
    for (i, &byte) in bytes.iter().rev().enumerate() {
        let limb = i * 8 / 31 + 1;
        let shift = i * 8 % 31;
        words[limb] |= ((byte as u32) << shift) & MASK;
        if shift > 23 {
            words[limb + 1] |= (byte as u32) >> (31 - shift);
        }
    }
    words
}

fn less(a: &Words, b: &Words) -> bool {
    a[1..=100].iter().rev().cmp(b[1..=100].iter().rev()).is_lt()
}

fn subtract(a: &mut Words, b: &Words) {
    let mut borrow = 0;
    for i in 1..=100 {
        let z = a[i].wrapping_sub(b[i]).wrapping_sub(borrow);
        a[i] = z & MASK;
        borrow = z >> 31;
    }
    assert_eq!(borrow, 0);
}

fn previous(mut a: Words, amount: u32) -> Words {
    let mut b = [0; 102];
    b[1] = amount;
    subtract(&mut a, &b);
    a
}

fn random_below(state: &mut u64, m: &Words) -> Words {
    let mut a = [0; 102];
    a[0] = m[0];
    for limb in &mut a[1..=100] {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *limb = *state as u32 & MASK;
    }
    a[100] &= 7;
    if !less(&a, m) {
        subtract(&mut a, m);
    }
    a
}

#[test]
fn fixed_montgomery_matches_reference_at_edges_and_distinct_moduli() {
    // Force the Rust library/native archive into this integration-test link.
    assert_eq!(cdk_rsx_crypto_rsa::MODULUS_BYTES, 384);
    let cohort = include_bytes!("../fixtures/cohort.bin");
    let mut moduli: Vec<Words> = cohort
        .chunks_exact(1056)
        .take(32)
        .map(|row| decode(&row[..384]))
        .collect();
    let mut minimum = [0; 102];
    minimum[0] = 3171;
    minimum[1] = 1;
    minimum[100] = 4; // 2^3071 + 1.
    moduli.push(minimum);
    let mut maximum = [MASK; 102];
    maximum[0] = 3171;
    maximum[100] = 7;
    maximum[101] = 0; // 2^3072 - 1.
    moduli.push(maximum);

    let mut state = 0x734a_92b1_816c_a233;
    for modulus in &moduli {
        let mut inverse = 1u32;
        for _ in 0..5 {
            inverse = inverse.wrapping_mul(2u32.wrapping_sub(modulus[1].wrapping_mul(inverse)));
        }
        let inverse = inverse.wrapping_neg() & MASK;
        let mut zero = [0; 102];
        zero[0] = 3171;
        let mut one = zero;
        one[1] = 1;
        let mut inputs = vec![zero, one, previous(*modulus, 1), previous(*modulus, 2)];
        inputs.extend((0..12).map(|_| random_below(&mut state, modulus)));
        for x in &inputs {
            let mut expected_montgomery = *x;
            let mut actual_montgomery = *x;
            // SAFETY: exact mutable values disjoint from an admitted modulus.
            unsafe {
                br_i31_to_monty(expected_montgomery.as_mut_ptr(), modulus.as_ptr());
                rsx_rsa_public31_to_monty(actual_montgomery.as_mut_ptr(), modulus.as_ptr());
            }
            assert_eq!(actual_montgomery, expected_montgomery);
            for y in &inputs {
                let mut expected = [0; 102];
                // SAFETY: exact, non-overlapping output and public reduced inputs.
                unsafe {
                    br_i31_montymul(
                        expected.as_mut_ptr(),
                        x.as_ptr(),
                        y.as_ptr(),
                        modulus.as_ptr(),
                        inverse,
                    );
                }
                assert!(less(&expected, modulus));
                for multiply in [
                    rsx_rsa_public31_montymul as Multiply,
                    rsx_rsa_public31_compact_montymul as Multiply,
                ] {
                    let mut actual = [0; 102];
                    // SAFETY: the tested profile is exactly 100 limbs/3072 bits.
                    unsafe {
                        multiply(
                            actual.as_mut_ptr(),
                            x.as_ptr(),
                            y.as_ptr(),
                            modulus.as_ptr(),
                            inverse,
                        );
                    }
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}
