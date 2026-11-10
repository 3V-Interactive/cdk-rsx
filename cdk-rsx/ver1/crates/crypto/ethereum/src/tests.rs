use super::*;
use hex_literal::hex;

const KEY1: [u8; 33] = hex!("0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
const ADDRESS1: Address = hex!("7e5f4552091a69125d5dfcb7b8c2659029395bdf");
const MAIL_DIGEST: Word = hex!("be609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2");
const MAIL_SIGNATURE: [u8; 64] = hex!(
    "25ee9afa55806b99c9709a93ab967e487ad3a7cfdc421612e68cef7a737355246
     000f332e3f5e9ca5942275745c8b04523e17b57ef576e8362c74458fc62a623"
);

#[test]
fn eip712_published_mail_example_matches_independent_noble() {
    let contract = hex!("cccccccccccccccccccccccccccccccccccccccc");
    let domain = hash_words(&[
        keccak256(
            b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
        ),
        keccak256(b"Ether Mail"),
        keccak256(b"1"),
        word_u64(1),
        word_address(&contract),
    ]);
    assert_eq!(
        domain,
        hex!("f2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f")
    );
    let person = |name: &[u8], wallet: Address| {
        hash_words(&[
            keccak256(b"Person(string name,address wallet)"),
            keccak256(name),
            word_address(&wallet),
        ])
    };
    let mail = hash_words(&[
        keccak256(b"Mail(Person from,Person to,string contents)Person(string name,address wallet)"),
        person(b"Cow", hex!("cd2a3d9f938e13cd947ec05abc7fe734df8dd826")),
        person(b"Bob", hex!("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
        keccak256(b"Hello, Bob!"),
    ]);
    assert_eq!(
        mail,
        hex!("c52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e")
    );
    assert_eq!(eip712_digest(&domain, &mail), MAIL_DIGEST);
    let mut other_domain = domain;
    other_domain[0] ^= 1;
    assert_ne!(eip712_digest(&other_domain, &mail), MAIL_DIGEST);
    assert_ne!(eip712_digest(&mail, &domain), MAIL_DIGEST);
}

#[test]
fn words_have_exact_abi_padding_and_endianness() {
    let n = word_u64(0x0102_0304_0506_0708);
    assert_eq!(&n[..24], &[0; 24]);
    assert_eq!(&n[24..], &[1, 2, 3, 4, 5, 6, 7, 8]);
    let n = word_u128((1u128 << 127) | 7);
    assert_eq!(&n[..16], &[0; 16]);
    assert_eq!(n[16], 128);
    assert_eq!(n[31], 7);
    assert_eq!(&word_address(&ADDRESS1)[..12], &[0; 12]);
    assert_eq!(&word_address(&ADDRESS1)[12..], &ADDRESS1);
    assert_eq!(word_bool(false), [0; 32]);
    assert_eq!(word_bool(true), word_u64(1));
    assert_eq!(hash_words(&[]), keccak256(b""));
}

#[test]
fn independent_wallet_vectors_validate_addresses_and_signature_equations() {
    // Public deterministic test keys 1, 2 and 17. Signature bytes were produced
    // independently by @noble/curves 2.4.0 with prehash=false and lowS=true.
    let rows = [
        (KEY1, ADDRESS1, MAIL_DIGEST, MAIL_SIGNATURE),
        (
            hex!("02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5"),
            hex!("2b5ad5c4795c026514f8317c7a215e218dccd6cf"),
            hex!("e55554e17fb16e0d6062e89cdf3d4f83fd55352e05f7c9ca62bef78c9d03e409"),
            hex!(
                "cb0d7a6e37cd7b091b6a89107ab7299248d0731876da87bf9ecf54058ee912c7
                  6e668a98dee939788711f8878de34c511d11608c5d81a0dd121d4d848183cf88"
            ),
        ),
        (
            hex!("03defdea4cdb677750a420fee807eacf21eb9898ae79b9768766e4faa04a2d4a34"),
            hex!("252dae0a4b9d9b80f504f6418acd2d364c0c59cd"),
            hex!("eba5c9e0526abaa0d1cbc27ec2d68d2c9391225101844f07d5f0911df0e86c65"),
            hex!(
                "f81fb5cf58f437560ce6e36c5769fcab0470e7f0362e94c8e768e2ae5a53b4b5
                  4f3b205605fc84b3c88b9dc845d80e12c50349bbe366aeeda583afec7533c87e"
            ),
        ),
    ];
    for (key, address, digest, signature) in rows {
        assert_eq!(address_from_public_key(&key), Ok(address));
        assert_eq!(
            verify_prehash_with_public_key(&address, &digest, &key, &signature),
            Ok(true)
        );
        let uncompressed = EcdsaPublicKey::from_sec1(&key).unwrap().to_uncompressed();
        assert_eq!(address_from_public_key(&uncompressed), Ok(address));
        assert_eq!(
            verify_prehash_with_public_key(&address, &digest, &uncompressed, &signature),
            Ok(true)
        );
        let mut wrong_address = address;
        wrong_address[19] ^= 1;
        assert_eq!(
            verify_prehash_with_public_key(&wrong_address, &digest, &key, &signature),
            Ok(false)
        );
        let mut wrong_digest = digest;
        wrong_digest[0] ^= 1;
        assert_eq!(
            verify_prehash_with_public_key(&address, &wrong_digest, &key, &signature),
            Ok(false)
        );
        let mut wrong_signature = signature;
        wrong_signature[63] ^= 1;
        assert_eq!(
            verify_prehash_with_public_key(&address, &digest, &key, &wrong_signature),
            Ok(false)
        );
    }
}

#[test]
fn malformed_or_malleable_signatures_are_not_silently_normalized() {
    let check = |key: &[u8], signature: &[u8]| {
        verify_prehash_with_public_key(&ADDRESS1, &MAIL_DIGEST, key, signature)
    };
    let high_s = Signature::from_bytes(&MAIL_SIGNATURE)
        .unwrap()
        .opposite_s()
        .to_bytes();
    assert_eq!(check(&KEY1, &high_s), Err(Error::HighS));
    assert_eq!(check(&KEY1, &[0; 64]), Err(Error::SignatureScalar));
    assert_eq!(check(&KEY1, &[255; 64]), Err(Error::SignatureScalar));
    assert_eq!(
        check(&KEY1, &MAIL_SIGNATURE[..63]),
        Err(Error::SignatureLength)
    );
    assert_eq!(check(&KEY1, &[1; 65]), Err(Error::SignatureLength));
    assert_eq!(check(&[0; 33], &MAIL_SIGNATURE), Err(Error::PublicKey));
    assert_eq!(check(&[2; 32], &MAIL_SIGNATURE), Err(Error::PublicKey));
    assert_eq!(address_from_public_key(&[4; 65]), Err(Error::PublicKey));
    assert_eq!(address_from_public_key(&[]), Err(Error::PublicKey));
    // A valid hint for a different wallet cannot authenticate this wallet.
    let other = hex!("02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5");
    assert_eq!(check(&other, &MAIL_SIGNATURE), Ok(false));
}

#[test]
fn wallet_rsv_parser_has_explicit_recovery_parity_contract() {
    let mut encoded = [0; 65];
    encoded[..64].copy_from_slice(&MAIL_SIGNATURE);
    for (v, parity) in [(0, 0), (1, 1), (27, 0), (28, 1)] {
        encoded[64] = v;
        let parsed = RsvSignature::from_bytes(&encoded).unwrap();
        assert_eq!(parsed.compact(), &MAIL_SIGNATURE);
        assert_eq!(parsed.recovery_parity(), parity);
    }
    // Parsing does not claim the v equation is checked. The test vector's real
    // parity is 1; parity 0 also parses syntactically, for local recovery to use.
    for v in [2, 3, 26, 29, 35, 36, 255] {
        encoded[64] = v;
        assert_eq!(
            RsvSignature::from_bytes(&encoded),
            Err(Error::RecoveryParity)
        );
    }
    assert_eq!(
        RsvSignature::from_bytes(&encoded[..64]),
        Err(Error::SignatureLength)
    );
    encoded[64] = 28;
    encoded[32..64].fill(0);
    assert_eq!(
        RsvSignature::from_bytes(&encoded),
        Err(Error::SignatureScalar)
    );
    encoded[..64].copy_from_slice(
        &Signature::from_bytes(&MAIL_SIGNATURE)
            .unwrap()
            .opposite_s()
            .to_bytes(),
    );
    assert_eq!(RsvSignature::from_bytes(&encoded), Err(Error::HighS));
}
