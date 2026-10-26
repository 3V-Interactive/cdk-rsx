//! Protocol adaptation of official SABER f7f39e4d (public domain).
use crate::polynomial::{self, Backend, Polynomial};
use sha3::{
    Digest, Sha3_256, Sha3_512, Shake128,
    digest::{ExtendableOutput, Update, XofReader},
};
use subtle::{ConditionallySelectable, ConstantTimeEq};
use zeroize::{Zeroize, Zeroizing};

#[derive(Clone, Copy)]
pub(crate) struct Params {
    l: usize,
    mu: usize,
    et: usize,
}
pub(crate) const LIGHT: Params = Params {
    l: 2,
    mu: 10,
    et: 3,
};
pub(crate) const SABER: Params = Params { l: 3, mu: 8, et: 4 };
fn sha256(data: &[u8]) -> [u8; 32] {
    let mut digest = Sha3_256::digest(data);
    let out = digest[..].try_into().expect("SHA3-256");
    digest[..].zeroize();
    out
}
fn sha512(data: &[u8]) -> [u8; 64] {
    let mut digest = Sha3_512::digest(data);
    let out = digest[..].try_into().expect("SHA3-512");
    digest[..].zeroize();
    out
}
fn xof(seed: &[u8]) -> sha3::Shake128Reader {
    let mut h = Shake128::default();
    h.update(seed);
    h.finalize_xof()
}
fn pack(poly: &Polynomial, bits: usize, out: &mut [u8]) {
    let mut reservoir = 0u32;
    let mut available = 0usize;
    let mut pos = 0;
    let mask = (1u32 << bits) - 1;
    for &coefficient in poly {
        reservoir |= (coefficient as u32 & mask) << available;
        available += bits;
        while available >= 8 {
            out[pos] = reservoir as u8;
            pos += 1;
            reservoir >>= 8;
            available -= 8;
        }
    }
}
fn unpack(bytes: &[u8], bits: usize) -> Polynomial {
    let mut out = [0; 256];
    let mut reservoir = 0u32;
    let mut available = 0usize;
    let mut pos = 0;
    for coefficient in &mut out {
        while available < bits {
            reservoir |= (bytes[pos] as u32) << available;
            pos += 1;
            available += 8;
        }
        *coefficient = (reservoir & ((1 << bits) - 1)) as u16;
        reservoir >>= bits;
        available -= bits;
    }
    out
}
fn secret(seed: &[u8; 32], p: Params) -> Zeroizing<[Polynomial; 3]> {
    let mut out = Zeroizing::new([[0; 256]; 3]);
    let mut stream = xof(seed);
    let mut buf = Zeroizing::new([0u8; 321]);
    let half = p.mu / 2;
    let mask = (1u16 << half) - 1;
    for poly in &mut out[..p.l] {
        stream.read(&mut buf[..p.mu * 32]);
        for (i, c) in poly.iter_mut().enumerate() {
            let bit = i * p.mu;
            let word = u16::from_le_bytes([buf[bit / 8], buf[bit / 8 + 1]]) >> (bit % 8);
            let a = (word & mask).count_ones() as u16;
            let b = ((word >> half) & mask).count_ones() as u16;
            *c = a.wrapping_sub(b) & 8191;
        }
    }
    out
}
fn matrix_vector(
    seed: &[u8; 32],
    s: &[Polynomial; 3],
    p: Params,
    transpose: bool,
    backend: Backend,
) -> Zeroizing<[Polynomial; 3]> {
    let mut out = Zeroizing::new([[0; 256]; 3]);
    let mut stream = xof(seed);
    let mut buf = [0; 416];
    for row in 0..p.l {
        for col in 0..p.l {
            stream.read(&mut buf);
            let mut a = unpack(&buf, 13);
            let (target, index) = if transpose { (col, row) } else { (row, col) };
            polynomial::multiply_accumulate(&a, &s[index], &mut out[target], backend);
            a.zeroize();
        }
    }
    out
}
fn inner(
    b: &[Polynomial; 3],
    s: &[Polynomial; 3],
    p: Params,
    backend: Backend,
) -> Zeroizing<Polynomial> {
    let mut out = Zeroizing::new([0; 256]);
    for i in 0..p.l {
        polynomial::multiply_accumulate(&b[i], &s[i], &mut out, backend);
    }
    out
}
fn decode_vector(bytes: &[u8], p: Params, bits: usize) -> Zeroizing<[Polynomial; 3]> {
    let mut out = Zeroizing::new([[0; 256]; 3]);
    let width = bits * 32;
    for i in 0..p.l {
        out[i] = unpack(&bytes[i * width..(i + 1) * width], bits);
    }
    out
}
fn cpa_keygen(
    p: Params,
    backend: Backend,
    matrix: &[u8; 32],
    noise: &[u8; 32],
    pk: &mut [u8],
    sk: &mut [u8],
) {
    let mut seed = [0; 32];
    xof(matrix).read(&mut seed);
    let s = secret(noise, p);
    let mut b = matrix_vector(&seed, &s, p, true, backend);
    for i in 0..p.l {
        for c in &mut b[i] {
            *c = c.wrapping_add(4) >> 3;
        }
        pack(&s[i], 13, &mut sk[i * 416..(i + 1) * 416]);
        pack(&b[i], 10, &mut pk[i * 320..(i + 1) * 320]);
    }
    pk[p.l * 320..].copy_from_slice(&seed);
}
fn cpa_enc(
    p: Params,
    backend: Backend,
    pk: &[u8],
    message: &[u8; 32],
    coins: &[u8; 32],
    ct: &mut [u8],
) {
    let seed = pk[p.l * 320..].try_into().expect("seed");
    let sp = secret(coins, p);
    let mut bp = matrix_vector(seed, &sp, p, false, backend);
    for i in 0..p.l {
        for c in &mut bp[i] {
            *c = c.wrapping_add(4) >> 3;
        }
        pack(&bp[i], 10, &mut ct[i * 320..(i + 1) * 320]);
    }
    let b = decode_vector(pk, p, 10);
    let mut v = inner(&b, &sp, p, backend);
    for i in 0..256 {
        let m = ((message[i / 8] >> (i % 8)) & 1) as u16;
        v[i] = v[i].wrapping_sub(m << 9).wrapping_add(4) >> (10 - p.et);
    }
    pack(&v, p.et, &mut ct[p.l * 320..]);
}
fn cpa_dec(p: Params, backend: Backend, sk: &[u8], ct: &[u8]) -> Zeroizing<[u8; 32]> {
    let s = decode_vector(sk, p, 13);
    let b = decode_vector(ct, p, 10);
    let mut v = inner(&b, &s, p, backend);
    let mut cm = unpack(&ct[p.l * 320..], p.et);
    let mut message = Zeroizing::new([0; 32]);
    let h2 = (1 << 8) - (1 << (10 - p.et - 1)) + 4;
    for i in 0..256 {
        v[i] = v[i].wrapping_add(h2).wrapping_sub(cm[i] << (10 - p.et)) >> 9;
        message[i / 8] |= ((v[i] & 1) as u8) << (i % 8);
    }
    cm.zeroize();
    message
}
pub(crate) fn keygen(
    p: Params,
    backend: Backend,
    matrix: &[u8; 32],
    noise: &[u8; 32],
    z: &[u8; 32],
    pk: &mut [u8],
    sk: &mut [u8],
) {
    cpa_keygen(p, backend, matrix, noise, pk, &mut sk[..p.l * 416]);
    sk[p.l * 416..p.l * 416 + pk.len()].copy_from_slice(pk);
    let n = sk.len();
    sk[n - 64..n - 32].copy_from_slice(&sha256(pk));
    sk[n - 32..].copy_from_slice(z);
}
pub(crate) fn encapsulate(
    p: Params,
    backend: Backend,
    pk: &[u8],
    entropy: &[u8; 32],
    ct: &mut [u8],
    ss: &mut [u8; 32],
) {
    let mut buf = Zeroizing::new([0; 64]);
    buf[..32].copy_from_slice(&sha256(entropy));
    buf[32..].copy_from_slice(&sha256(pk));
    let mut kr = Zeroizing::new(sha512(&buf[..]));
    cpa_enc(
        p,
        backend,
        pk,
        buf[..32].try_into().expect("message"),
        kr[32..].try_into().expect("coins"),
        ct,
    );
    kr[32..].copy_from_slice(&sha256(ct));
    *ss = sha256(&kr[..]);
}
pub(crate) fn decapsulate(p: Params, backend: Backend, sk: &[u8], ct: &[u8], ss: &mut [u8; 32]) {
    let message = cpa_dec(p, backend, sk, ct);
    let mut buf = Zeroizing::new([0; 64]);
    buf[..32].copy_from_slice(&message[..]);
    buf[32..].copy_from_slice(&sk[sk.len() - 64..sk.len() - 32]);
    let mut kr = Zeroizing::new(sha512(&buf[..]));
    let mut comparison = Zeroizing::new([0; 1088]);
    let comparison = &mut comparison[..ct.len()];
    let pk = &sk[p.l * 416..sk.len() - 64];
    cpa_enc(
        p,
        backend,
        pk,
        &message,
        kr[32..].try_into().expect("coins"),
        comparison,
    );
    let valid = ct.ct_eq(comparison);
    let z = &sk[sk.len() - 32..];
    for i in 0..32 {
        kr[i] = u8::conditional_select(&z[i], &kr[i], valid);
    }
    kr[32..].copy_from_slice(&sha256(ct));
    *ss = sha256(&kr[..]);
}
