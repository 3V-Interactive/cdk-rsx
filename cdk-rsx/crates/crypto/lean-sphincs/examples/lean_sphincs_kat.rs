//! No IC dependencies. Exercise all exported byte paths in a Wasm engine.
use cdk_rsx_crypto_lean_sphincs::{verify_bytes, verify_bytes_fixed, verify_bytes_paired};
use std::hint::black_box;

#[unsafe(no_mangle)]
pub extern "C" fn verify_kat() -> bool {
    let kat = black_box(include_bytes!("../tests/vectors/known.kat"));
    let (pk, msg, sig) = (&kat[..36], &kat[36..72], &kat[72..]);
    let mut bad = *kat;
    bad[5717] ^= 1;
    for verify in [verify_bytes, verify_bytes_fixed, verify_bytes_paired] {
        if !verify(pk, msg, sig) || verify(pk, msg, &bad[72..]) || verify(pk, msg, &sig[..5645]) {
            return false;
        }
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn sign_kat() -> bool {
    use cdk_rsx_crypto_lean_sphincs::{SIGNATURE_SIZE, SecretKey, SigningScratch};
    let kat = black_box(include_bytes!("../tests/vectors/known.kat"));
    let seed = black_box(core::array::from_fn(|i| (37 * i + 11) as u8));
    let sk = SecretKey::from_seed(&seed);
    let mut scratch = SigningScratch::new();
    let prepared = sk.prepare(&mut scratch);
    let mut sig = [0; SIGNATURE_SIZE];
    let message = kat[36..72].try_into().unwrap();
    prepared.public_key().as_bytes() == &kat[..36]
        && prepared.sign(message, &mut sig).is_ok()
        && sig == kat[72..]
        && verify_bytes(&kat[..36], message, &sig)
}
