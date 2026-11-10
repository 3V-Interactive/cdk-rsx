extern crate std;
use super::*;
use std::{vec, vec::Vec};

struct Buffers {
    public: Vec<[u8; 32]>,
    shared: Vec<[u8; 32]>,
    valid: Vec<bool>,
    public_scratch: Vec<PublicScratch>,
    agreement_scratch: Vec<AgreementScratch>,
}
impl Buffers {
    fn new(n: usize) -> Self {
        Self {
            public: vec![[0; 32]; n],
            shared: vec![[0; 32]; n],
            valid: vec![false; n],
            public_scratch: (0..n).map(|_| PublicScratch::default()).collect(),
            agreement_scratch: (0..dh::scratch_len(n, dh::Inversion::Global))
                .map(|_| AgreementScratch::default())
                .collect(),
        }
    }
    fn workspace(&mut self) -> Workspace<'_> {
        Workspace::new(
            &mut self.public,
            &mut self.shared,
            &mut self.valid,
            &mut self.public_scratch,
            &mut self.agreement_scratch,
        )
        .unwrap()
    }
}

#[test]
fn rfc9180_base_vector_and_public_derivation() {
    use hex_literal::hex;
    const ENC: [u8; 32] = hex!("1afa08d3dec047a643885163f1180476fa7ddb54c6a8029ea33f95796bf2ac4a");
    const IKM_E: [u8; 32] =
        hex!("909a9b35d3dc4713a5e72a4da274b55d3d3821a37e5d099e74a647db583a904b");
    const PK_R: [u8; 32] = hex!("4310ee97d88cc1f088a5576c77ab0cf5c3ac797f3d95139c6c84b5429c59662a");
    const SK_R: [u8; 32] = hex!("8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb");
    const INFO: &[u8] = b"Ode on a Grecian Urn";
    const PT: &[u8] = b"Beauty is truth, truth beauty";
    let mut b = Buffers::new(1);
    let mut ephemeral = [[0xa5; 32]];
    let mut enc = [[0; 32]];
    let mut shared = [Err(Error::Bounds)];
    encap_with_ikm_batch(
        &[PK_R],
        &[IKM_E],
        &mut enc,
        &mut shared,
        &mut ephemeral,
        &mut b.workspace(),
    )
    .unwrap();
    assert_eq!(enc, [ENC]);
    assert_eq!(
        shared[0].as_ref().unwrap().as_bytes(),
        &hex!("0bbe78490412b4bbea4812666f7916932b828bba79942424abb65244930d69a7")
    );
    assert_eq!(ephemeral, [[0; 32]]);
    assert!(b.shared.iter().all(|x| *x == [0; 32]));
    let mut senders = [Err(Error::Bounds)];
    setup_senders_with_ikm_batch(
        &[PK_R],
        &[IKM_E],
        INFO,
        &mut enc,
        &mut senders,
        &mut ephemeral,
        &mut b.workspace(),
    )
    .unwrap();
    let mut receivers = [Err(Error::Bounds)];
    setup_receivers_batch(&[SK_R], &enc, INFO, &mut receivers, &mut b.workspace()).unwrap();
    assert_eq!(b.public, [PK_R]);
    let sender = senders[0].as_mut().unwrap();
    let receiver = receivers[0].as_mut().unwrap();
    assert_eq!(sender.0.base_nonce, hex!("5c4d98150661b848853b547f"));
    let mut body = [0; 29];
    body.copy_from_slice(PT);
    let tag = sender.seal_in_place(b"Count-0", &mut body).unwrap();
    assert_eq!(
        body,
        hex!("1c5250d8034ec2b784ba2cfd69dbdb8af406cfe3ff938e131f0def8c8b")
    );
    assert_eq!(tag, hex!("60b4db21993c62ce81883d2dd1b51a28"));
    receiver.open_in_place(b"Count-0", &mut body, &tag).unwrap();
    assert_eq!(&body[..], PT);
    let mut exported = [0; 32];
    sender.exporter().export(b"", &mut exported).unwrap();
    assert_eq!(
        exported,
        hex!("4bbd6243b8bb54cec311fac9df81841b6fd61f56538a775e7c80a9f40160606e")
    );
}

#[test]
fn every_fresh_context_matches_scalar_and_independent_upstream() {
    use hpke::{
        Deserializable, Kem, OpModeR,
        aead::{AeadTag, ChaCha20Poly1305 as A},
        kdf::HkdfSha256 as K,
    };
    type C = hpke::kem::X25519HkdfSha256;
    for n in [0, 1, 5, 100, 500] {
        let private: Vec<_> = (0..n)
            .map(|i| cdk_rsx_crypto_hash::sha256(&(i as u64).to_be_bytes()))
            .collect();
        let public: Vec<_> = private
            .iter()
            .map(|sk| *PreparedRecipient::from_secret_bytes(*sk).public_key())
            .collect();
        let ikm: Vec<_> = (0..n)
            .map(|i| cdk_rsx_crypto_hash::sha256(&(i as u64 + 9000).to_be_bytes()))
            .collect();
        let mut b = Buffers::new(n);
        let mut ephemeral = vec![[0xa5; 32]; n];
        let mut enc = vec![[0; 32]; n];
        let mut senders: Vec<_> = (0..n).map(|_| Err(Error::Bounds)).collect();
        let mut receivers: Vec<_> = (0..n).map(|_| Err(Error::Bounds)).collect();
        setup_senders_with_ikm_batch(
            &public,
            &ikm,
            b"fresh-bulk",
            &mut enc,
            &mut senders,
            &mut ephemeral,
            &mut b.workspace(),
        )
        .unwrap();
        assert!(ephemeral.iter().all(|x| *x == [0; 32]));
        assert!(b.shared.iter().all(|x| *x == [0; 32]));
        setup_receivers_batch(
            &private,
            &enc,
            b"fresh-bulk",
            &mut receivers,
            &mut b.workspace(),
        )
        .unwrap();
        assert_eq!(b.public, public);
        assert!(b.shared.iter().all(|x| *x == [0; 32]));
        let info = PreparedBaseInfo::new(b"fresh-bulk").unwrap();
        for i in 0..n {
            let (expected_enc, mut scalar) =
                setup_sender_with_ikm(&public[i], &info, &ikm[i]).unwrap();
            assert_eq!(enc[i], expected_enc);
            let mut actual_export = [0; 32];
            let mut expected_export = [0; 32];
            scalar
                .exporter()
                .export(b"export", &mut expected_export)
                .unwrap();
            senders[i]
                .as_ref()
                .unwrap()
                .exporter()
                .export(b"export", &mut actual_export)
                .unwrap();
            assert_eq!(actual_export, expected_export);
            receivers[i]
                .as_ref()
                .unwrap()
                .exporter()
                .export(b"export", &mut actual_export)
                .unwrap();
            assert_eq!(actual_export, expected_export);
            let sk = <C as Kem>::PrivateKey::from_bytes(&private[i]).unwrap();
            let ep = <C as Kem>::EncappedKey::from_bytes(&enc[i]).unwrap();
            let mut upstream =
                hpke::setup_receiver::<A, K, C>(&OpModeR::Base, &sk, &ep, b"fresh-bulk").unwrap();
            upstream.export(b"export", &mut actual_export).unwrap();
            assert_eq!(actual_export, expected_export);
            for sequence in 0..2 {
                let plain = [i as u8; 65];
                let mut body = plain;
                let mut expected = plain;
                let sender = senders[i].as_mut().unwrap();
                let receiver = receivers[i].as_mut().unwrap();
                assert_eq!(sender.sequence(), sequence);
                assert_eq!(receiver.sequence(), sequence);
                let tag = sender.seal_in_place(b"aad", &mut body).unwrap();
                assert_eq!(tag, scalar.seal_in_place(b"aad", &mut expected).unwrap());
                assert_eq!(body, expected);
                let mut rejected = body;
                let mut bad = tag;
                bad[0] ^= 1;
                assert_eq!(
                    receiver.open_in_place(b"aad", &mut rejected, &bad),
                    Err(Error::Authentication)
                );
                assert_eq!(rejected, [0; 65]);
                assert_eq!(receiver.sequence(), sequence);
                upstream
                    .open_in_place_detached(
                        &mut expected,
                        b"aad",
                        &AeadTag::<A>::from_bytes(&tag).unwrap(),
                    )
                    .unwrap();
                assert_eq!(expected, plain);
                receiver.open_in_place(b"aad", &mut body, &tag).unwrap();
                assert_eq!(body, plain);
            }
        }
    }
}

#[test]
fn c_agreement_oracles_preserve_exact_encodings_and_every_lane() {
    // Independent OpenSSL C X25519 answers: RFC aliases, twist coordinates,
    // noncanonical u values and all-zero rejections, copied locally from the pinned curves test fixture.
    let vectors = include_bytes!("../../tests/vectors/openssl-x25519.dat");
    let private: Vec<[u8; 32]> = vectors
        .chunks_exact(97)
        .map(|r| r[..32].try_into().unwrap())
        .collect();
    let enc: Vec<[u8; 32]> = vectors
        .chunks_exact(97)
        .map(|r| r[32..64].try_into().unwrap())
        .collect();
    let mut b = Buffers::new(private.len());
    let mut results: Vec<_> = private.iter().map(|_| Err(Error::Bounds)).collect();
    decap_batch(&private, &enc, &mut results, &mut b.workspace()).unwrap();
    for (i, row) in vectors.chunks_exact(97).enumerate() {
        if row[96] == 0 {
            assert!(matches!(results[i], Err(Error::NonContributory)));
        } else {
            let expected =
                extract_dh(row[64..96].try_into().unwrap(), &enc[i], &b.public[i]).unwrap();
            assert_eq!(results[i].as_ref().unwrap().as_bytes(), expected.as_bytes());
        }
    }
    assert!(b.shared.iter().all(|x| *x == [0; 32]));
}

#[test]
fn mixed_zero_peers_do_not_skip_neighbors_and_bounds_are_atomic() {
    const N: usize = 5;
    let private = [[77; 32]; N];
    let ikm = [[88; 32]; N];
    let public = *PreparedRecipient::from_secret_bytes(private[0]).public_key();
    let mut peers = [public; N];
    peers[1] = [0; 32];
    peers[3] = [0; 32];
    peers[3][0] = 1;
    let mut b = Buffers::new(N);
    let mut enc = [[0; 32]; N];
    let mut ephemeral = [[0xa5; 32]; N];
    let mut output: [_; N] = core::array::from_fn(|_| Err(Error::Bounds));
    encap_with_ikm_batch(
        &peers,
        &ikm,
        &mut enc,
        &mut output,
        &mut ephemeral,
        &mut b.workspace(),
    )
    .unwrap();
    for i in 0..N {
        match (&output[i], encap_with_ikm(&peers[i], &ikm[i])) {
            (Ok(actual), Ok((expected_enc, expected))) => {
                assert_eq!(enc[i], expected_enc);
                assert_eq!(actual.as_bytes(), expected.as_bytes());
            }
            (Err(actual), Err(expected)) => assert_eq!(*actual, expected),
            _ => panic!("per-record rejection differs at {i}"),
        }
    }
    assert_eq!(ephemeral, [[0; 32]; N]);
    // Top-bit aliases change the exact KEM context even though DH is equal.
    let mut aliased = enc;
    aliased[0][31] ^= 0x80;
    aliased[1] = [0; 32];
    decap_batch(&private, &aliased, &mut output, &mut b.workspace()).unwrap();
    for i in 0..N {
        let expected = PreparedRecipient::from_secret_bytes(private[i]).decap(&aliased[i]);
        match (&output[i], expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual.as_bytes(), expected.as_bytes()),
            (Err(actual), Err(expected)) => assert_eq!(*actual, expected),
            _ => panic!("exact-byte transcript differs at {i}"),
        }
    }
    ephemeral.fill([0xa5; 32]);
    enc.fill([0x5a; 32]);
    b.shared.fill([0x33; 32]);
    let mut workspace = b.workspace();
    assert_eq!(
        encap_with_ikm_batch(
            &peers,
            &ikm[..N - 1],
            &mut enc,
            &mut output,
            &mut ephemeral,
            &mut workspace
        ),
        Err(Error::Bounds)
    );
    assert_eq!(ephemeral, [[0xa5; 32]; N]);
    assert_eq!(enc, [[0x5a; 32]; N]);
    assert!(workspace.shared.iter().all(|x| *x == [0x33; 32]));
    drop(workspace);
    assert!(b.shared.iter().all(|x| *x == [0; 32]));
}
