use cdk_rsx_crypto_xwing::*;
use sha3::{
    Sha3_256, Shake256,
    digest::{Digest, ExtendableOutput, Update},
};

const KAT: &[u8; 3 * 2464] = include_bytes!("vectors/draft11.kat");

#[test]
fn appendix_c_and_prepared() {
    for row in KAT.as_chunks::<2464>().0 {
        let pair = keygen_from_seed(row[..32].try_into().unwrap());
        assert_eq!(pair.public.to_bytes(), row[32..1248]);
        let imported = EncapsulationKey::from_bytes(&row[32..1248]).unwrap();
        let (ct, ss) = imported.encapsulate_from_seed(row[1248..1312].try_into().unwrap());
        assert_eq!(ct.to_bytes(), row[1312..2432]);
        assert_eq!(ss.as_bytes(), &row[2432..]);
        let parsed = Ciphertext::from_bytes(&row[1312..2432]).unwrap();
        assert_eq!(
            pair.secret.decapsulate(&parsed).unwrap().as_bytes(),
            ss.as_bytes()
        );
        assert_eq!(
            pair.secret
                .prepare()
                .decapsulate(&parsed)
                .unwrap()
                .as_bytes(),
            ss.as_bytes()
        );
    }
}

#[test]
fn check_lengths_and_public_modulus() {
    for len in [0, PUBLIC_KEY_BYTES - 1, PUBLIC_KEY_BYTES + 1] {
        assert!(matches!(
            EncapsulationKey::from_bytes(&KAT[..len]),
            Err(Error::Length)
        ));
    }
    for len in [0, CIPHERTEXT_BYTES - 1, CIPHERTEXT_BYTES + 1] {
        assert!(matches!(
            Ciphertext::from_bytes(&KAT[..len]),
            Err(Error::Length)
        ));
    }
    for i in [0, 3 * 383] {
        let mut pk = [0; PUBLIC_KEY_BYTES];
        for value in [3328u16, 3329, 4095] {
            pk[i..i + 2].copy_from_slice(&value.to_le_bytes());
            assert_eq!(EncapsulationKey::from_bytes(&pk).is_ok(), value < 3329);
            pk[i..i + 3].fill(0);
            pk[i + 1..i + 3].copy_from_slice(&(value << 4).to_le_bytes());
            assert_eq!(EncapsulationKey::from_bytes(&pk).is_ok(), value < 3329);
            pk[i..i + 3].fill(0);
        }
    }
}

#[test]
fn component_binding_and_implicit_rejection() {
    let seed: &[u8; 32] = KAT[..32].try_into().unwrap();
    let coins: &[u8; 64] = KAT[1248..1312].try_into().unwrap();
    let pair = keygen_from_seed(seed);
    let pk = pair.public.to_bytes();
    let (ciphertext, ss) = pair.public.encapsulate_from_seed(coins);
    let ct = ciphertext.to_bytes();
    let prepared = pair.secret.prepare();

    // Reconstruct FIPS 203 J(z || c) and the hybrid transcript directly.
    let mut expanded = [0; 96];
    Shake256::default()
        .chain(seed)
        .finalize_xof_into(&mut expanded);
    let x = x25519_dalek::x25519(
        expanded[64..].try_into().unwrap(),
        ct[1088..].try_into().unwrap(),
    );
    for offset in [0, 1087] {
        let mut corrupt = ct;
        corrupt[offset] ^= 1;
        let mut implicit = [0; 32];
        Shake256::default()
            .chain(&expanded[32..64])
            .chain(&corrupt[..1088])
            .finalize_xof_into(&mut implicit);
        let expected = Sha3_256::digest(
            [
                &implicit[..],
                &x,
                &ct[1088..],
                &pk[1184..],
                &[92, 46, 47, 47, 94, 92],
            ]
            .concat(),
        );
        let parsed = Ciphertext::from_bytes(&corrupt).unwrap();
        let rejected = pair.secret.decapsulate(&parsed).unwrap();
        assert_ne!(ss.as_bytes(), rejected.as_bytes());
        assert_eq!(&expected[..], rejected.as_bytes());
        assert_eq!(
            prepared.decapsulate(&parsed).unwrap().as_bytes(),
            rejected.as_bytes()
        );
    }

    // RFC 7748 masks this bit in the ladder. The transcript still binds it.
    let mut alias = pk;
    alias[1215] ^= 0x80;
    let (same, different) = EncapsulationKey::from_bytes(&alias)
        .unwrap()
        .encapsulate_from_seed(coins);
    assert_eq!(same.to_bytes(), ct);
    assert_ne!(ss.as_bytes(), different.as_bytes());
    let mut alias_ct = ct;
    alias_ct[1119] ^= 0x80;
    let alias_ct = Ciphertext::from_bytes(&alias_ct).unwrap();
    assert_ne!(
        ss.as_bytes(),
        prepared.decapsulate(&alias_ct).unwrap().as_bytes()
    );

    let mut low = ct;
    low[1088..].fill(0);
    let low = Ciphertext::from_bytes(&low).unwrap();
    let a = pair.secret.decapsulate(&low).unwrap();
    assert_eq!(a.as_bytes(), prepared.decapsulate(&low).unwrap().as_bytes());
    assert_ne!(a.as_bytes(), ss.as_bytes());
    assert_eq!(
        prepared.decapsulate(&ciphertext).unwrap().as_bytes(),
        ss.as_bytes()
    );
}
