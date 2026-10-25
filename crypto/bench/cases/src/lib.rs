//! Benchmark fixtures kept separate from reusable algorithms.
mod hash;
mod symmetric;
mod secp256k1;
mod curves;
mod hpke;
mod rsa;
mod mlkem;
mod fourq;
mod batch;

pub fn cases() -> Vec<cdk_rsx_crypto_bench_api::Case> {
    let mut out = Vec::new();
    out.extend(hash::cases());
    out.extend(symmetric::cases());
    out.extend(secp256k1::cases());
    out.extend(curves::cases());
    out.extend(hpke::cases());
    out.extend(rsa::cases());
    out.extend(mlkem::cases());
    out.extend(fourq::cases());
    out.extend(batch::cases());
    out
}
