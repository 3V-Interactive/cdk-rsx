//! Protocol adaptation of official SABER f7f39e4d (public domain).
use crate::polynomial::{self, Backend, Polynomial};
use sha3::{Digest, Sha3_256, Sha3_512};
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
mod sponge;

fn xof(seed: &[u8; 32]) -> sponge::Shake128 {
    sponge::Shake128::from_seed(seed)
}
fn pack(poly: &Polynomial, bits: usize, out: &mut [u8]) {
    // Every protocol width has a fixed, byte-aligned group. Overlapping word
    // stores below cover the same bytes and never extend beyond that group.
    match bits {
        13 => {
            for (c, b) in poly.chunks_exact(8).zip(out.chunks_exact_mut(13)) {
                let lo = (c[0] & 8191) as u64
                    | ((c[1] & 8191) as u64) << 13
                    | ((c[2] & 8191) as u64) << 26
                    | ((c[3] & 8191) as u64) << 39;
                let hi = (c[4] & 8191) as u64
                    | ((c[5] & 8191) as u64) << 13
                    | ((c[6] & 8191) as u64) << 26
                    | ((c[7] & 8191) as u64) << 39;
                b[..8].copy_from_slice(&(lo | hi << 52).to_le_bytes());
                b[5..].copy_from_slice(&(lo >> 40 | hi << 12).to_le_bytes());
            }
        }
        10 => {
            for (c, b) in poly.chunks_exact(8).zip(out.chunks_exact_mut(10)) {
                let lo = (c[0] & 1023) as u64
                    | ((c[1] & 1023) as u64) << 10
                    | ((c[2] & 1023) as u64) << 20
                    | ((c[3] & 1023) as u64) << 30;
                let hi = (c[4] & 1023) as u64
                    | ((c[5] & 1023) as u64) << 10
                    | ((c[6] & 1023) as u64) << 20
                    | ((c[7] & 1023) as u64) << 30;
                b[..8].copy_from_slice(&(lo | hi << 40).to_le_bytes());
                b[2..].copy_from_slice(&(lo >> 16 | hi << 24).to_le_bytes());
            }
        }
        3 => {
            for (c, b) in poly.chunks_exact(8).zip(out.chunks_exact_mut(3)) {
                let word = (c[0] & 7) as u32
                    | ((c[1] & 7) as u32) << 3
                    | ((c[2] & 7) as u32) << 6
                    | ((c[3] & 7) as u32) << 9
                    | ((c[4] & 7) as u32) << 12
                    | ((c[5] & 7) as u32) << 15
                    | ((c[6] & 7) as u32) << 18
                    | ((c[7] & 7) as u32) << 21;
                b[..2].copy_from_slice(&(word as u16).to_le_bytes());
                b[2] = (word >> 16) as u8;
            }
        }
        4 => {
            for (c, b) in poly.chunks_exact(2).zip(out) {
                *b = (c[0] & 15) as u8 | ((c[1] & 15) as u8) << 4;
            }
        }
        _ => unreachable!("SABER packing width"),
    }
}
fn unpack(bytes: &[u8], bits: usize, out: &mut Polynomial) {
    // The selected fixed-width decoders overwrite every coefficient. Decode
    // directly into the caller's existing buffer, avoiding an additional
    // zeroed 512-byte return value and its copy into secret vector storage.
    debug_assert_eq!(bytes.len(), bits * 32);
    match bits {
        13 => {
            for (b, c) in bytes.chunks_exact(13).zip(out.chunks_exact_mut(8)) {
                let lo = u64::from_le_bytes(b[..8].try_into().expect("word"));
                let hi = u64::from_le_bytes(b[5..].try_into().expect("word"));
                c[0] = lo as u16 & 8191;
                c[1] = (lo >> 13) as u16 & 8191;
                c[2] = (lo >> 26) as u16 & 8191;
                c[3] = (lo >> 39) as u16 & 8191;
                c[4] = (hi >> 12) as u16 & 8191;
                c[5] = (hi >> 25) as u16 & 8191;
                c[6] = (hi >> 38) as u16 & 8191;
                c[7] = (hi >> 51) as u16;
            }
        }
        10 => {
            for (b, c) in bytes.chunks_exact(10).zip(out.chunks_exact_mut(8)) {
                let lo = u64::from_le_bytes(b[..8].try_into().expect("word"));
                let hi = u32::from_le_bytes(b[6..].try_into().expect("word"));
                c[0] = lo as u16 & 1023;
                c[1] = (lo >> 10) as u16 & 1023;
                c[2] = (lo >> 20) as u16 & 1023;
                c[3] = (lo >> 30) as u16 & 1023;
                c[4] = (lo >> 40) as u16 & 1023;
                c[5] = (lo >> 50) as u16 & 1023;
                c[6] = (hi >> 12) as u16 & 1023;
                c[7] = (hi >> 22) as u16;
            }
        }
        3 => {
            for (b, c) in bytes.chunks_exact(3).zip(out.chunks_exact_mut(8)) {
                let word = u16::from_le_bytes([b[0], b[1]]) as u32 | (b[2] as u32) << 16;
                c[0] = word as u16 & 7;
                c[1] = (word >> 3) as u16 & 7;
                c[2] = (word >> 6) as u16 & 7;
                c[3] = (word >> 9) as u16 & 7;
                c[4] = (word >> 12) as u16 & 7;
                c[5] = (word >> 15) as u16 & 7;
                c[6] = (word >> 18) as u16 & 7;
                c[7] = (word >> 21) as u16;
            }
        }
        4 => {
            for (b, c) in bytes.iter().zip(out.chunks_exact_mut(2)) {
                c[0] = (b & 15) as u16;
                c[1] = (b >> 4) as u16;
            }
        }
        _ => unreachable!("SABER packing width"),
    }
}
#[inline(always)]
fn cbd10(word: u32) -> u16 {
    (word & 31)
        .count_ones()
        .wrapping_sub(((word >> 5) & 31).count_ones()) as u16
        & 8191
}
fn secret(seed: &[u8; 32], p: Params) -> Zeroizing<[Polynomial; 3]> {
    let mut out = Zeroizing::new([[0; 256]; 3]);
    let mut stream = xof(seed);
    let mut buf = Zeroizing::new([0u8; 320]);
    for poly in &mut out[..p.l] {
        stream.read(&mut buf[..p.mu * 32]);
        if p.mu == 10 {
            for (b, c) in buf[..320].chunks_exact(5).zip(poly.chunks_exact_mut(4)) {
                let word = u32::from_le_bytes(b[..4].try_into().expect("word")) as u64
                    | (b[4] as u64) << 32;
                c[0] = cbd10(word as u32);
                c[1] = cbd10((word >> 10) as u32);
                c[2] = cbd10((word >> 20) as u32);
                c[3] = cbd10((word >> 30) as u32);
            }
        } else {
            for (&b, c) in buf[..256].iter().zip(poly.iter_mut()) {
                *c = (b & 15).count_ones().wrapping_sub((b >> 4).count_ones()) as u16 & 8191;
            }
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
            let mut a = [0u16; 256];
            unpack(&buf, 13, &mut a);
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
        unpack(&bytes[i * width..(i + 1) * width], bits, &mut out[i]);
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
    let mut cm = [0u16; 256];
    unpack(&ct[p.l * 320..], p.et, &mut cm);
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

#[cfg(test)]
mod tests;
