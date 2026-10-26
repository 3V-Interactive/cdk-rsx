//! Compare the locally changed implementation with the untouched registry pin.
use fips203_reference::traits::{Decaps, Encaps, KeyGen, SerDes};

fn seed(mut x: u64) -> [u8; 32] {
    let mut bytes = [0; 32];
    for chunk in bytes.chunks_exact_mut(8) {
        x = x.wrapping_add(0x9e3779b97f4a7c15);
        let mut v = x;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
        chunk.copy_from_slice(&(v ^ (v >> 31)).to_le_bytes());
    }
    bytes
}

macro_rules! compare {
    ($test:ident, $local:ident, $reference:ident) => {
        #[test]
        fn $test() {
            use cdk_rsx_crypto_mlkem::$local as local;
            use fips203_reference::$reference as reference;
            for i in 0..100 {
                let (d, z, m) = (seed(3 * i), seed(3 * i + 1), seed(3 * i + 2));
                let local_pair = local::keygen_from_seeds(&d, &z);
                let (ref_public, ref_secret) = reference::KG::keygen_from_seed(d, z);
                let public_bytes = ref_public.clone().into_bytes();
                let secret_bytes = ref_secret.clone().into_bytes();
                assert_eq!(local_pair.public.as_bytes(), &public_bytes);
                assert_eq!(&*local_pair.secret.to_bytes(), &secret_bytes);
                assert_eq!(local_pair.public.to_bytes(), public_bytes);
                let imported_public = local::EncapsulationKey::from_bytes(&public_bytes).unwrap();
                let imported_secret = local::DecapsulationKey::from_bytes(&secret_bytes).unwrap();
                let prepared_public = imported_public.prepare();
                let prepared_secret = imported_secret.prepare();
                let (local_ct, local_ss) = imported_public.encapsulate_from_seed(&m);
                let (prepared_ct, prepared_ss) = prepared_public.encapsulate_from_seed(&m);
                assert_eq!(prepared_ct.as_bytes(), local_ct.as_bytes());
                assert_eq!(prepared_ss.as_bytes(), local_ss.as_bytes());
                assert_eq!(
                    prepared_secret.decapsulate(&local_ct).unwrap().as_bytes(),
                    local_ss.as_bytes()
                );
                let (ref_ss, ref_ct) = ref_public.encaps_from_seed(&m);
                let ct_bytes = ref_ct.into_bytes();
                assert_eq!(local_ct.as_bytes(), &ct_bytes);
                assert_eq!(local_ct.to_bytes(), ct_bytes);
                assert_eq!(local_ss.as_bytes(), &ref_ss.into_bytes());
                assert_eq!(
                    imported_secret.decapsulate(&local_ct).unwrap().as_bytes(),
                    local_ss.as_bytes()
                );
                // Valid, byte-flipped at each end and the center, and arbitrary
                // ciphertexts must produce the exact same implicit-rejection key.
                for offset in [0, local::CIPHERTEXT_BYTES / 2, local::CIPHERTEXT_BYTES - 1] {
                    let mut changed = ct_bytes;
                    changed[offset] ^= 1;
                    let ct = local::Ciphertext::from_bytes(&changed).unwrap();
                    let ref_ct = reference::CipherText::try_from_bytes(changed).unwrap();
                    let expected = ref_secret.try_decaps(&ref_ct).unwrap().into_bytes();
                    let actual = imported_secret.decapsulate(&ct).unwrap();
                    assert_eq!(actual.as_bytes(), &expected);
                    assert_eq!(
                        prepared_secret.decapsulate(&ct).unwrap().as_bytes(),
                        &expected
                    );
                    assert_ne!(actual.as_bytes(), local_ss.as_bytes());
                }
                let arbitrary = [i as u8; local::CIPHERTEXT_BYTES];
                assert_eq!(
                    imported_secret
                        .decapsulate(&local::Ciphertext::from_bytes(&arbitrary).unwrap())
                        .unwrap()
                        .as_bytes(),
                    &ref_secret
                        .try_decaps(&reference::CipherText::try_from_bytes(arbitrary).unwrap())
                        .unwrap()
                        .into_bytes()
                );
                let arbitrary_ct = local::Ciphertext::from_bytes(&arbitrary).unwrap();
                assert_eq!(
                    prepared_secret
                        .decapsulate(&arbitrary_ct)
                        .unwrap()
                        .as_bytes(),
                    imported_secret
                        .decapsulate(&arbitrary_ct)
                        .unwrap()
                        .as_bytes()
                );
                // A non-canonical coefficient in any position must be rejected,
                // including the final polynomial and either packed nibble.
                if i == 0 {
                    for coefficient in 0..((local::PUBLIC_KEY_BYTES - 32) * 2 / 3) {
                        let mut bad = public_bytes;
                        let offset = (coefficient / 2) * 3;
                        if coefficient % 2 == 0 {
                            bad[offset] = 0xff;
                            bad[offset + 1] |= 0x0f;
                        } else {
                            bad[offset + 1] |= 0xf0;
                            bad[offset + 2] = 0xff;
                        }
                        assert!(local::EncapsulationKey::from_bytes(&bad).is_err());
                        assert!(reference::EncapsKey::try_from_bytes(bad).is_err());
                    }
                }
                // Every imported key still runs upstream consistency checks.
                for offset in [0, local::PUBLIC_KEY_BYTES / 2, local::PUBLIC_KEY_BYTES - 1] {
                    let mut changed = public_bytes;
                    changed[offset] ^= 0xff;
                    assert_eq!(
                        local::EncapsulationKey::from_bytes(&changed).is_ok(),
                        reference::EncapsKey::try_from_bytes(changed).is_ok()
                    );
                }
                for offset in [
                    0,
                    local::SECRET_KEY_BYTES / 2,
                    local::SECRET_KEY_BYTES - 64,
                    local::SECRET_KEY_BYTES - 1,
                ] {
                    let mut changed = secret_bytes;
                    changed[offset] ^= 0xff;
                    assert_eq!(
                        local::DecapsulationKey::from_bytes(&changed).is_ok(),
                        reference::DecapsKey::try_from_bytes(changed).is_ok()
                    );
                }
            }
        }
    };
}
compare!(mlkem512_matches_registry_pin, mlkem512, ml_kem_512);
compare!(mlkem768_matches_registry_pin, mlkem768, ml_kem_768);
