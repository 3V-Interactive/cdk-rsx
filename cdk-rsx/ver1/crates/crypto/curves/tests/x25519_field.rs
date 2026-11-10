//! Exercises the actual X-only kernel source with the actual checked native
//! lane primitives and an independent direct u128 100-term field convolution.
#![cfg(all(
    feature = "x25519-simd128",
    not(any(target_arch = "wasm32", target_arch = "wasm64"))
))]

mod backend {
    pub mod serial {
        pub mod wasm_simd128 {
            pub mod lanes {
                include!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../vendor/curve25519-dalek/src/backend/serial/wasm_simd128/lanes.rs"
                ));
            }
            pub mod field {
                #[derive(Clone, Copy)]
                pub struct Fe(pub [super::lanes::V; 10]);
            }
        }
    }
}
mod kernel {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../vendor/curve25519-dalek/src/montgomery/simd128/field.rs"
    ));
}
use backend::serial::wasm_simd128::field::Fe;
const BITS: [usize; 10] = [26, 25, 26, 25, 26, 25, 26, 25, 26, 25];

fn reduce(mut z: [u128; 10]) -> [u32; 10] {
    for i in [0, 4, 1, 5, 2, 6, 3, 7, 4, 8] {
        z[i + 1] += z[i] >> BITS[i];
        z[i] &= (1 << BITS[i]) - 1;
    }
    z[0] += 19 * (z[9] >> 25);
    z[9] &= (1 << 25) - 1;
    z[1] += z[0] >> 26;
    z[0] &= (1 << 26) - 1;
    core::array::from_fn(|i| {
        assert!(z[i] <= (1u128 << BITS[i]) - 1 + 65536);
        u32::try_from(z[i]).unwrap()
    })
}
fn product(x: [u32; 10], y: [u32; 10]) -> [u32; 10] {
    let mut z = [0u128; 10];
    for i in 0..10 {
        for j in 0..10 {
            let c =
                (if i % 2 == 1 && j % 2 == 1 { 2 } else { 1 }) * if i + j >= 10 { 19 } else { 1 };
            z[(i + j) % 10] += x[i] as u128 * y[j] as u128 * c;
        }
    }
    reduce(z)
}
// Independent canonical base2^51 integer oracle. The kernel keeps the
// alternating representation; compare field values when carry order differs.
fn canonical(x: [u32; 10]) -> [u64; 5] {
    let mask = (1u128 << 51) - 1;
    let mut words: [u128; 5] =
        core::array::from_fn(|i| x[2 * i] as u128 + ((x[2 * i + 1] as u128) << 26));
    for _ in 0..3 {
        for i in 0..4 {
            words[i + 1] += words[i] >> 51;
            words[i] &= mask;
        }
        let top = words[4] >> 51;
        words[4] &= mask;
        words[0] += 19 * top;
    }
    assert!(words.iter().all(|w| *w <= mask));
    if words[1..].iter().all(|w| *w == mask) && words[0] >= mask - 18 {
        words[0] -= mask - 18;
        words[1..].fill(0);
    }
    words.map(|w| u64::try_from(w).unwrap())
}
fn assert_field_eq(actual: [u32; 10], expected: [u32; 10]) {
    for i in 0..10 {
        assert!(actual[i] <= (1u32 << BITS[i]) - 1 + 65536);
    }
    assert_eq!(canonical(actual), canonical(expected));
}
#[test]
fn independent_canonical_oracle_checks_prime_boundaries() {
    let prime = core::array::from_fn(|i| (1u32 << BITS[i]) - if i == 0 { 19 } else { 1 });
    assert_eq!(canonical(prime), [0; 5]);
    assert_eq!(canonical(prime.map(|x| 2 * x)), [0; 5]);
    let mut next = prime;
    next[0] += 1;
    assert_eq!(canonical(next), [1, 0, 0, 0, 0]);
    let mut prior = prime;
    prior[0] -= 1;
    assert_eq!(
        canonical(prior),
        [
            (1u64 << 51) - 20,
            (1u64 << 51) - 1,
            (1u64 << 51) - 1,
            (1u64 << 51) - 1,
            (1u64 << 51) - 1
        ]
    );
}
fn lane(x: &Fe, j: usize) -> [u32; 10] {
    core::array::from_fn(|i| x.0[i][j])
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
}
#[test]
fn every_kernel_matches_direct_coefficients_at_reachable_bounds() {
    let mut rng = Rng(0x25519_932_7000);
    let mut out = Fe([[0; 4]; 10]);
    for trial in 0..2056 {
        let x = Fe(core::array::from_fn(|i| {
            core::array::from_fn(|lane| {
                let max = 2 * ((1u32 << BITS[i]) - 1 + 65536);
                if trial < 8 {
                    if (trial + lane + i) % 3 == 0 { max } else { 0 }
                } else {
                    rng.next() % (max + 1)
                }
            })
        }));
        let y = Fe(core::array::from_fn(|i| {
            core::array::from_fn(|lane| {
                let max = 2 * ((1u32 << BITS[i]) - 1 + 65536);
                if trial < 8 {
                    if (trial + lane + i) % 2 == 0 { max } else { 0 }
                } else {
                    rng.next() % (max + 1)
                }
            })
        }));
        kernel::mul_into(&mut out, &x, &y);
        for j in 0..4 {
            assert_field_eq(lane(&out, j), product(lane(&x, j), lane(&y, j)));
        }
        kernel::square_into(&mut out, &x);
        for j in 0..4 {
            assert_field_eq(lane(&out, j), product(lane(&x, j), lane(&x, j)));
        }
        kernel::a24_into(&mut out, &x);
        for j in 0..4 {
            assert_field_eq(
                lane(&out, j),
                product(lane(&x, j), [121665, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            );
        }
        kernel::add_into(&mut out, &x, &y);
        for j in 0..4 {
            for i in 0..10 {
                assert_eq!(out.0[i][j], x.0[i][j] + y.0[i][j]);
            }
        }
    }
}
#[test]
fn subtraction_keeps_full_advertised_unsigned_envelope() {
    let mut rng = Rng(0x25519_932_0017);
    let mut out = Fe([[0; 4]; 10]);
    for trial in 0..2056 {
        let x = Fe(core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let max = ((1u32 << BITS[i]) * 7) / 2 - 1;
                if trial < 8 {
                    if (trial + i + j) % 2 == 0 { max } else { 0 }
                } else {
                    rng.next() % (max + 1)
                }
            })
        }));
        let y = Fe(core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let max = ((1u32 << BITS[i]) * 7) / 2 - 1;
                if trial < 8 {
                    if (trial + i + j) % 3 == 0 { max } else { 0 }
                } else {
                    rng.next() % (max + 1)
                }
            })
        }));
        kernel::sub_into(&mut out, &x, &y);
        for j in 0..4 {
            let z = core::array::from_fn(|i| {
                x.0[i][j] as u128 + 16 * ((1u128 << BITS[i]) - if i == 0 { 19 } else { 1 })
                    - y.0[i][j] as u128
            });
            assert_field_eq(lane(&out, j), reduce(z));
        }
    }
}
