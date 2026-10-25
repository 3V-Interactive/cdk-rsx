//! Benchmark fixtures kept separate from reusable algorithms.
mod aes_candidates;
mod batch;
mod blake;
mod curves;
mod fourq;
mod hash;
mod hpke;
mod mlkem;
mod rsa;
mod secp256k1;
mod symmetric;
mod user_kdf_blake3;

pub fn cases() -> Vec<cdk_rsx_crypto_bench_api::Case> {
    let mut out = Vec::new();
    out.extend(hash::cases());
    out.extend(blake::cases());
    out.extend(user_kdf_blake3::cases());
    out.extend(symmetric::cases());
    out.extend(symmetric::chacha_candidate_cases());
    out.extend(symmetric::chacha_cohort_cases());
    out.extend(aes_candidates::cases());
    out.extend(secp256k1::cases());
    out.extend(secp256k1::fresh_tables::cases());
    out.extend(secp256k1::fresh_qwindow::cases());
    out.extend(curves::cases());
    out.extend(hpke::cases());
    out.extend(rsa::cases());
    out.extend(mlkem::cases());
    out.extend(fourq::cases());
    out.extend(batch::cases());
    out
}
