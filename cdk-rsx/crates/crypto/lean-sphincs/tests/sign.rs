use cdk_rsx_crypto_lean_sphincs::*;

const KAT: &[u8; 5718] = include_bytes!("vectors/known.kat");

#[test]
fn known_answer_key_and_signature() {
    let seed = core::array::from_fn(|i| (37 * i + 11) as u8);
    let sk = SecretKey::from_seed(&seed);
    let mut scratch = SigningScratch::new();
    let mut sig = [0; SIGNATURE_SIZE];
    let message = KAT[36..72].try_into().unwrap();
    let key = sk.prepare(&mut scratch);
    assert_eq!(key.public_key().as_bytes(), &KAT[..36]);
    key.sign(message, &mut sig).unwrap();
    assert_eq!(sig, KAT[72..]);
    assert!(verify_bytes(key.public_key().as_bytes(), message, &sig));
    key.sign(&[0xa5; MESSAGE_SIZE], &mut sig).unwrap();
    assert!(verify_bytes_fixed(
        key.public_key().as_bytes(),
        &[0xa5; MESSAGE_SIZE],
        &sig
    ));
    assert!(!verify_bytes(key.public_key().as_bytes(), message, &sig));
    key.sign(message, &mut sig).unwrap();
    assert_eq!(sig, KAT[72..]);
    drop(key);
    sk.sign(&mut scratch, message, &mut sig).unwrap();
    assert_eq!(sig, KAT[72..]);
}
