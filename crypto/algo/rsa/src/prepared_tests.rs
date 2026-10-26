//! Context-layout checks for selecting the existing public conversion helper.
use super::*;

fn same_context(modulus: &[u8]) {
    let key = PublicKey::from_modulus(modulus).unwrap();
    let actual = PreparedPublicKey::new(&key).unwrap();
    let mut expected = [0xa5a5_a5a5u32; PREPARED_BYTES / 4];
    // SAFETY: exactly sized, aligned output and a validated borrowed modulus.
    let written = unsafe {
        rsx_rsa_baseline_prepare(
            key.modulus.as_ptr(),
            MODULUS_BYTES,
            expected.as_mut_ptr().cast(),
        )
    };
    assert_eq!(written, PREPARED_BYTES as i64);
    // The complete u32 array is the complete 824-byte native context: both
    // 102-word fields, the inverse and reserved word, including unused limbs.
    assert_eq!(actual.words, expected);
    assert_eq!(actual.words[205], 0);
    assert_eq!(key.modulus().as_slice(), modulus);
}

#[test]
fn public_preparation_preserves_every_context_byte() {
    assert_eq!(core::mem::size_of::<PreparedPublicKey>(), 824);
    assert_eq!(core::mem::align_of::<PreparedPublicKey>(), 8);
    assert_eq!(core::mem::offset_of!(PreparedPublicKey, words), 0);

    let cohort = include_bytes!("../fixtures/cohort.bin");
    assert_eq!(cohort.len(), 500 * 1056);
    for row in cohort.chunks_exact(1056) {
        same_context(&row[..MODULUS_BYTES]);
    }

    let mut minimum = [0u8; MODULUS_BYTES];
    minimum[0] = 128;
    minimum[MODULUS_BYTES - 1] = 1;
    same_context(&minimum); // Smallest admitted modulus: 2^3071 + 1.
    same_context(&[255; MODULUS_BYTES]); // Largest: 2^3072 - 1.

    // Public deterministic test data, including odd composite moduli admitted
    // by the format contract; this is not an RSA key-strength assertion.
    let mut state = 0x5253_412d_5232_7638u64;
    for _ in 0..128 {
        let mut modulus = [0u8; MODULUS_BYTES];
        for byte in &mut modulus {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = state as u8;
        }
        modulus[0] |= 128;
        modulus[MODULUS_BYTES - 1] |= 1;
        same_context(&modulus);
    }
}
