//! Benchmark fixtures kept separate from reusable algorithms.
mod aes_candidates;
mod batch;
mod blake;
mod curves;
#[cfg(feature = "x25519-simd128")]
mod curves_simd128;
mod fourq;
mod hash;
mod hpke;
mod keccak;
mod lean_sphincs;
mod mldsa;
mod mlkem;
mod mlkem_simd;
mod pq_verify;
mod rsa;
mod saber;
mod secp256k1;
mod sha256_simd4;
mod symmetric;
mod user_kdf_blake3;
mod user_kdf_blake3_simd;
mod xwing;

pub fn cases() -> Vec<cdk_rsx_crypto_bench_api::Case> {
    let mut out = Vec::new();
    out.extend(hash::cases());
    out.extend(keccak::cases());
    out.extend(blake::cases());
    out.extend(sha256_simd4::cases());
    out.extend(user_kdf_blake3::cases());
    out.extend(user_kdf_blake3_simd::cases());
    out.extend(symmetric::cases());
    out.extend(symmetric::chacha_candidate_cases());
    out.extend(symmetric::chacha_cohort_cases());
    out.extend(aes_candidates::cases());
    out.extend(secp256k1::cases());
    out.extend(secp256k1::fresh_tables::cases());
    out.extend(secp256k1::fresh_qwindow::cases());
    out.extend(curves::cases());
    #[cfg(feature = "x25519-simd128")]
    out.extend(curves_simd128::cases());
    out.extend(hpke::cases());
    out.extend(rsa::cases());
    out.extend(lean_sphincs::cases());
    out.extend(mldsa::cases());
    out.extend(mlkem::cases());
    out.extend(xwing::cases());
    #[cfg(feature = "mlkem-simd128")]
    out.extend(mlkem_simd::cases());
    out.extend(saber::cases());
    out.extend(fourq::cases());
    out.extend(batch::cases());
    out.extend(pq_verify::cases());
    out
}
