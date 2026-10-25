use cdk_rsx_crypto_mlkem::{CryptoRng, Error, RngCore, RngError};

fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn complete_supported_nist_keygen_encapsulation_and_decapsulation_groups() {
    let kg: serde_json::Value = serde_json::from_str(include_str!("vectors/keygen.json")).unwrap();
    let ed: serde_json::Value =
        serde_json::from_str(include_str!("vectors/encap-decap.json")).unwrap();
    let mut count = 0;
    macro_rules! group {
        ($module:ident, $g:ident, $keygen:expr) => {{
            use cdk_rsx_crypto_mlkem::$module as kem;
            for case in $g["tests"].as_array().unwrap() {
                count += 1;
                if $keygen {
                    let d: [u8; 32] = hex(case["d"].as_str().unwrap()).try_into().unwrap();
                    let z: [u8; 32] = hex(case["z"].as_str().unwrap()).try_into().unwrap();
                    let pair = kem::keygen_from_seeds(&d, &z);
                    assert_eq!(
                        pair.public.to_bytes().as_slice(),
                        hex(case["ek"].as_str().unwrap())
                    );
                    assert_eq!(
                        pair.secret.to_bytes().as_slice(),
                        hex(case["dk"].as_str().unwrap())
                    );
                } else if $g["function"] == "encapsulation" {
                    let ek = kem::EncapsulationKey::from_bytes(&hex(case["ek"].as_str().unwrap()))
                        .unwrap();
                    let m: [u8; 32] = hex(case["m"].as_str().unwrap()).try_into().unwrap();
                    let (ct, ss) = ek.encapsulate_from_seed(&m);
                    assert_eq!(ct.to_bytes().as_slice(), hex(case["c"].as_str().unwrap()));
                    assert_eq!(ss.as_bytes().as_slice(), hex(case["k"].as_str().unwrap()));
                    let (expanded_ct, expanded_ss) = ek.prepare().encapsulate_from_seed(&m);
                    assert_eq!(expanded_ct.as_bytes(), ct.as_bytes());
                    assert_eq!(expanded_ss.as_bytes(), ss.as_bytes());
                } else {
                    let dk = kem::DecapsulationKey::from_bytes(&hex($g["dk"].as_str().unwrap()))
                        .unwrap();
                    let ct =
                        kem::Ciphertext::from_bytes(&hex(case["c"].as_str().unwrap())).unwrap();
                    assert_eq!(
                        dk.prepare().decapsulate(&ct).unwrap().as_bytes(),
                        dk.decapsulate(&ct).unwrap().as_bytes()
                    );
                    assert_eq!(
                        dk.decapsulate(&ct).unwrap().as_bytes().as_slice(),
                        hex(case["k"].as_str().unwrap()),
                        "{}",
                        case["tcId"]
                    );
                }
            }
        }};
    }
    for (doc, keygen) in [(&kg, true), (&ed, false)] {
        for g in doc["testGroups"].as_array().unwrap() {
            match g["parameterSet"].as_str().unwrap() {
                "ML-KEM-512" => group!(mlkem512, g, keygen),
                "ML-KEM-768" => group!(mlkem768, g, keygen),
                _ => panic!("unexpected vector group"),
            }
        }
    }
    assert!(
        count >= 120,
        "full supported groups were not loaded: {count}"
    );
}

macro_rules! vector {
    ($name:ident, $module:ident, $prefix:literal) => {
        #[test]
        fn $name() {
            use cdk_rsx_crypto_mlkem::$module as kem;
            let public = include_bytes!(concat!("vectors/", $prefix, "-ek.bin"));
            let secret = include_bytes!(concat!("vectors/", $prefix, "-dk.bin"));
            let ciphertext = include_bytes!(concat!("vectors/", $prefix, "-c.bin"));
            let expected = include_bytes!(concat!("vectors/", $prefix, "-k.bin"));
            let m = include_bytes!(concat!("vectors/", $prefix, "-m.bin"));
            let public_key = kem::EncapsulationKey::from_bytes(public).unwrap();
            let secret_key = kem::DecapsulationKey::from_bytes(secret).unwrap();
            let (ct, ss) = public_key.encapsulate_from_seed(m);
            assert_eq!(&ct.to_bytes(), ciphertext);
            assert_eq!(ss.as_bytes(), expected);
            assert_eq!(secret_key.decapsulate(&ct).unwrap().as_bytes(), expected);
            for offset in [0, ciphertext.len() / 2, ciphertext.len() - 1] {
                let mut changed = *ciphertext;
                changed[offset] ^= 1;
                let changed = kem::Ciphertext::from_bytes(&changed).unwrap();
                let implicit_rejection = secret_key.decapsulate(&changed).unwrap();
                assert_ne!(implicit_rejection.as_bytes(), expected);
                assert_eq!(
                    implicit_rejection.as_bytes(),
                    secret_key.decapsulate(&changed).unwrap().as_bytes()
                );
            }
            assert_eq!(
                kem::EncapsulationKey::from_bytes(&public[..public.len() - 1]).err(),
                Some(Error::Length)
            );
            assert_eq!(
                kem::DecapsulationKey::from_bytes(&secret[..secret.len() - 1]).err(),
                Some(Error::Length)
            );
            assert!(kem::EncapsulationKey::from_bytes(&[255; kem::PUBLIC_KEY_BYTES]).is_err());
            let mut bad_secret = *secret;
            bad_secret[0] = 255;
            bad_secret[1] |= 15; // first coefficient >= q
            assert!(kem::DecapsulationKey::from_bytes(&bad_secret).is_err());
            let pair = kem::keygen_from_seeds(&[17; 32], &[23; 32]);
            let again = kem::keygen_from_seeds(&[17; 32], &[23; 32]);
            assert_eq!(pair.public.to_bytes(), again.public.to_bytes());
            assert_eq!(&*pair.secret.to_bytes(), &*again.secret.to_bytes());
            let (ct, ss) = pair.public.encapsulate_from_seed(&[31; 32]);
            assert_eq!(
                pair.secret.decapsulate(&ct).unwrap().as_bytes(),
                ss.as_bytes()
            );
            assert_eq!(
                kem::keygen(&mut FailedRng).err().map(|e| e),
                Some(Error::Randomness)
            );
            assert_eq!(
                pair.public.prepare().encapsulate(&mut FailedRng).err(),
                Some(Error::Randomness)
            );
            assert_eq!(
                pair.public.encapsulate(&mut FailedRng).err().map(|e| e),
                Some(Error::Randomness)
            );
        }
    };
}
vector!(nist512_and_boundaries, mlkem512, "mlkem512");
vector!(nist768_and_boundaries, mlkem768, "mlkem768");

struct FailedRng;
impl CryptoRng for FailedRng {}
impl RngCore for FailedRng {
    fn next_u32(&mut self) -> u32 {
        panic!("unused")
    }
    fn next_u64(&mut self) -> u64 {
        panic!("unused")
    }
    fn fill_bytes(&mut self, _: &mut [u8]) {
        panic!("unused")
    }
    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), RngError> {
        Err(RngError::from(
            core::num::NonZeroU32::new(RngError::CUSTOM_START).unwrap(),
        ))
    }
}
