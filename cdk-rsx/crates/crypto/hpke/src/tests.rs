use super::*;
use hex_literal::hex;

const IKM_R: [u8; 32] = hex!("1ac01f181fdf9f352797655161c58b75c656a6cc2716dcb66372da835542e1df");
const IKM_E: [u8; 32] = hex!("909a9b35d3dc4713a5e72a4da274b55d3d3821a37e5d099e74a647db583a904b");
const SK_R: [u8; 32] = hex!("8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb");
const PK_R: [u8; 32] = hex!("4310ee97d88cc1f088a5576c77ab0cf5c3ac797f3d95139c6c84b5429c59662a");
const ENC: [u8; 32] = hex!("1afa08d3dec047a643885163f1180476fa7ddb54c6a8029ea33f95796bf2ac4a");
const INFO: &[u8] = b"Ode on a Grecian Urn";
const PT: &[u8] = b"Beauty is truth, truth beauty";

#[test]
fn rfc9180_base_kem_schedule_seal_open_export() {
    let recipient = PreparedRecipient::from_ikm(&IKM_R).unwrap();
    assert_eq!(recipient.public_key(), &PK_R);
    assert_eq!(
        PreparedRecipient::from_secret_bytes(SK_R).public_key(),
        &PK_R
    );
    assert_eq!(
        recipient.decap(&ENC).unwrap().as_bytes(),
        &hex!("0bbe78490412b4bbea4812666f7916932b828bba79942424abb65244930d69a7")
    );
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let mut rejected_body = [0xa5; 33];
    assert_eq!(
        recipient.open_in_place(&[0; 32], &info, b"", &mut rejected_body, &[0; 16]),
        Err(Error::NonContributory)
    );
    assert_eq!(rejected_body, [0; 33]);
    let (enc, mut sender) = setup_sender_with_ikm(&PK_R, &info, &IKM_E).unwrap();
    assert_eq!(enc, ENC);
    assert_eq!(sender.0.base_nonce, hex!("5c4d98150661b848853b547f"));
    let mut receiver = recipient.setup_receiver(&enc, &info).unwrap();
    let expected = [
        hex!(
            "1c5250d8034ec2b784ba2cfd69dbdb8af406cfe3ff938e131f0def8c8b60b4db21993c62ce81883d2dd1b51a28"
        ),
        hex!(
            "6b53c051e4199c518de79594e1c4ab18b96f081549d45ce015be002090bb119e85285337cc95ba5f59992dc98c"
        ),
        hex!(
            "71146bd6795ccc9c49ce25dda112a48f202ad220559502cef1f34271e0cb4b02b4f10ecac6f48c32f878fae86b"
        ),
    ];
    for (i, expected) in expected.iter().enumerate() {
        let aad = [b'C', b'o', b'u', b'n', b't', b'-', b'0' + i as u8];
        let mut body = [0u8; 29];
        body.copy_from_slice(PT);
        let tag = sender.seal_in_place(&aad, &mut body).unwrap();
        assert_eq!(&body[..], &expected[..29]);
        assert_eq!(&tag[..], &expected[29..]);
        receiver.open_in_place(&aad, &mut body, &tag).unwrap();
        assert_eq!(&body[..], PT);
    }
    let mut exported = [0; 32];
    sender.exporter().export(b"", &mut exported).unwrap();
    assert_eq!(
        exported,
        hex!("4bbd6243b8bb54cec311fac9df81841b6fd61f56538a775e7c80a9f40160606e")
    );
    receiver
        .exporter()
        .export(b"TestContext", &mut exported)
        .unwrap();
    assert_eq!(
        exported,
        hex!("5acb09211139c43b3090489a9da433e8a30ee7188ba8b0a9a1ccf0c229283e53")
    );
    for (seq, nonce) in [
        (255, hex!("5c4d98150661b848853b5480")),
        (256, hex!("5c4d98150661b848853b557f")),
    ] {
        sender.0.sequence = seq;
        assert_eq!(sender.0.nonce().unwrap(), nonce);
    }
}

#[test]
fn independent_upstream_receiver_and_export_match() {
    use hpke::{
        Deserializable, Kem, OpModeR,
        aead::{AeadTag, ChaCha20Poly1305 as A},
        kdf::HkdfSha256 as K,
    };
    type C = hpke::kem::X25519HkdfSha256;
    let sk = <C as Kem>::PrivateKey::from_bytes(&SK_R).unwrap();
    let enc = <C as Kem>::EncappedKey::from_bytes(&ENC).unwrap();
    let mut reference = hpke::setup_receiver::<A, K, C>(&OpModeR::Base, &sk, &enc, INFO).unwrap();
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let (_, mut ours) = setup_sender_with_ikm(&PK_R, &info, &IKM_E).unwrap();
    for i in 0..4 {
        let aad = [i as u8; 7];
        let mut body = [i as u8; 129];
        let tag = ours.seal_in_place(&aad, &mut body).unwrap();
        reference
            .open_in_place_detached(&mut body, &aad, &AeadTag::<A>::from_bytes(&tag).unwrap())
            .unwrap();
        assert_eq!(body, [i as u8; 129]);
    }
    let mut a = [0; 96];
    let mut b = [0; 96];
    ours.exporter().export(b"independent", &mut a).unwrap();
    reference.export(b"independent", &mut b).unwrap();
    assert_eq!(a, b);
}

#[test]
fn alias_transcripts_low_order_and_failure_recovery() {
    let recipient = PreparedRecipient::from_secret_bytes(SK_R);
    let mut alias = ENC;
    alias[31] ^= 0x80;
    assert_ne!(
        recipient.decap(&ENC).unwrap().as_bytes(),
        recipient.decap(&alias).unwrap().as_bytes()
    );
    for u in [0, 1] {
        let mut low = [0; 32];
        low[0] = u;
        assert!(matches!(recipient.decap(&low), Err(Error::NonContributory)));
        assert!(matches!(
            encap_with_ikm(&low, &IKM_E),
            Err(Error::NonContributory)
        ));
    }
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let (enc, mut sender) = setup_sender_with_ikm(&PK_R, &info, &IKM_E).unwrap();
    let mut receiver = recipient.setup_receiver(&enc, &info).unwrap();
    let mut body = [7; 33];
    let tag = sender.seal_in_place(b"aad", &mut body).unwrap();
    let saved = body;
    let mut bad = tag;
    bad[0] ^= 1;
    assert_eq!(
        receiver.open_in_place(b"aad", &mut body, &bad),
        Err(Error::Authentication)
    );
    assert_eq!(body, [0; 33]);
    assert_eq!(receiver.sequence(), 0);
    body = saved;
    receiver.open_in_place(b"aad", &mut body, &tag).unwrap();
    assert_eq!(body, [7; 33]);
    sender.0.exhausted = true;
    assert_eq!(
        sender.seal_in_place(b"", &mut body),
        Err(Error::MessageLimit)
    );
    assert_eq!(body, [0; 33]);
}

#[test]
fn exported_independent_aead_is_separate_and_bounded() {
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let (enc, sender) = setup_sender_with_ikm(&PK_R, &info, &IKM_E).unwrap();
    let receiver = PreparedRecipient::from_secret_bytes(SK_R)
        .setup_receiver(&enc, &info)
        .unwrap();
    let encryptor = sender
        .exporter()
        .exported_aead(b"sender-to-recipient")
        .unwrap();
    let decryptor = receiver
        .exporter()
        .exported_aead(b"sender-to-recipient")
        .unwrap();
    let wrong_direction = receiver
        .exporter()
        .exported_aead(b"recipient-to-sender")
        .unwrap();
    let nonce = [9; 12];
    let mut body = [17; 64];
    let tag = encryptor.seal_in_place(&nonce, b"aad", &mut body).unwrap();
    let saved = body;
    assert_eq!(
        wrong_direction.open_in_place(&nonce, b"aad", &mut body, &tag),
        Err(Error::Authentication)
    );
    assert_eq!(body, [0; 64]);
    body = saved;
    decryptor
        .open_in_place(&nonce, b"aad", &mut body, &tag)
        .unwrap();
    assert_eq!(body, [17; 64]);
    assert_eq!(sender.0.sequence, 0);
    let mut too_long = [0xa5; MAX_EXPORT_BYTES + 1];
    assert_eq!(
        sender.exporter().export(b"", &mut too_long),
        Err(Error::Bounds)
    );
    assert_eq!(too_long, [0xa5; MAX_EXPORT_BYTES + 1]);
}

#[test]
fn aead_length_preflight_rejects_the_backend_panic_window_without_allocation() {
    let body = CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES as u128;
    let aad = u64::MAX as u128;
    assert_eq!(CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES, 274_877_906_816);
    assert_eq!(CHACHAPOLY1305_RFC_MAX_BODY_BYTES, 274_877_906_880);
    assert_eq!(
        CHACHAPOLY1305_RFC_MAX_BODY_BYTES - CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES,
        64
    );
    assert_eq!(validate_aead_lengths(0, 0), Ok(()));
    assert_eq!(validate_aead_lengths(body - 1, aad - 1), Ok(()));
    assert_eq!(validate_aead_lengths(body, aad), Ok(()));
    // The upstream AEAD's quotient check admits these partial final blocks,
    // then its underlying infallible stream operation can panic.
    for extra in 1..=64 {
        assert_eq!(validate_aead_lengths(body + extra, 0), Err(Error::Bounds));
    }
    assert_eq!(validate_aead_lengths(0, aad + 1), Err(Error::Bounds));
    assert_eq!(validate_aead_lengths(u128::MAX, 0), Err(Error::Bounds));
    assert_eq!(validate_aead_lengths(0, u128::MAX), Err(Error::Bounds));
}

// Public deterministic vector entropy only. The production crate never creates
// an ambient RNG, and applications supply their own CSPRNG implementation.
struct VectorEntropy;
impl rand_core::CryptoRng for VectorEntropy {}
impl rand_core::RngCore for VectorEntropy {
    fn next_u32(&mut self) -> u32 {
        u32::from_le_bytes(IKM_E[..4].try_into().unwrap())
    }
    fn next_u64(&mut self) -> u64 {
        u64::from_le_bytes(IKM_E[..8].try_into().unwrap())
    }
    fn fill_bytes(&mut self, destination: &mut [u8]) {
        for (i, byte) in destination.iter_mut().enumerate() {
            *byte = IKM_E[i % IKM_E.len()];
        }
    }
    fn try_fill_bytes(&mut self, destination: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(destination);
        Ok(())
    }
}

#[test]
fn complete_operations_reject_setup_or_authentication_and_wipe_the_body() {
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let recipient = PreparedRecipient::from_secret_bytes(SK_R);
    let mut body = [0xa5; 33];
    assert_eq!(
        seal_in_place(&[0; 32], &info, &mut VectorEntropy, b"aad", &mut body),
        Err(Error::NonContributory)
    );
    assert_eq!(body, [0; 33]);
    body = [0xa5; 33];
    assert_eq!(
        recipient.open_in_place(&[0; 32], &info, b"aad", &mut body, &[0; 16]),
        Err(Error::NonContributory)
    );
    assert_eq!(body, [0; 33]);
    body = [7; 33];
    let (enc, tag) = seal_in_place(
        recipient.public_key(),
        &info,
        &mut VectorEntropy,
        b"aad",
        &mut body,
    )
    .unwrap();
    let saved = body;
    let mut bad = tag;
    bad[0] ^= 1;
    assert_eq!(
        recipient.open_in_place(&enc, &info, b"aad", &mut body, &bad),
        Err(Error::Authentication)
    );
    assert_eq!(body, [0; 33]);
    body = saved;
    recipient
        .open_in_place(&enc, &info, b"aad", &mut body, &tag)
        .unwrap();
    assert_eq!(body, [7; 33]);
}

#[test]
fn last_permitted_sequence_succeeds_then_errors_do_not_advance_it() {
    let info = PreparedBaseInfo::new(INFO).unwrap();
    let (enc, mut sender) = setup_sender_with_ikm(&PK_R, &info, &IKM_E).unwrap();
    let mut receiver = PreparedRecipient::from_secret_bytes(SK_R)
        .setup_receiver(&enc, &info)
        .unwrap();
    sender.0.sequence = u64::MAX;
    receiver.0.sequence = u64::MAX;
    let mut body = [11; 65];
    let tag = sender.seal_in_place(b"aad", &mut body).unwrap();
    let saved = body;
    let mut bad = tag;
    bad[0] ^= 1;
    assert_eq!(
        receiver.open_in_place(b"aad", &mut body, &bad),
        Err(Error::Authentication)
    );
    assert_eq!(body, [0; 65]);
    assert_eq!(receiver.sequence(), u64::MAX);
    assert!(!receiver.0.exhausted);
    body = saved;
    receiver.open_in_place(b"aad", &mut body, &tag).unwrap();
    assert_eq!(body, [11; 65]);
    assert!(sender.0.exhausted);
    assert!(receiver.0.exhausted);
    assert_eq!(
        sender.seal_in_place(b"aad", &mut body),
        Err(Error::MessageLimit)
    );
    assert_eq!(body, [0; 65]);
    assert_eq!(sender.sequence(), u64::MAX);
    body = saved;
    assert_eq!(
        receiver.open_in_place(b"aad", &mut body, &tag),
        Err(Error::MessageLimit)
    );
    assert_eq!(body, [0; 65]);
    assert_eq!(receiver.sequence(), u64::MAX);
}
