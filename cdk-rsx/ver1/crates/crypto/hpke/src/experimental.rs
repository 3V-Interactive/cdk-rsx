//! Caller-scratch cohorts of independent RFC 9180 establishments. The only
//! shared secret arithmetic is projective-to-affine inversion; keys, KEM
//! transcripts, key schedules and nonce sequences remain per record.

use super::*;
use cdk_rsx_crypto_curves::x25519::{self as x, BatchScratch};

/// Transient caller-owned ephemeral secret slot. A successful call and every
/// non-bounds error clear each slot. No preparation is retained between calls.
#[derive(Default)]
pub struct SenderSecretScratch(Option<SecretKey>);

fn bounds(length: usize, lengths: &[usize]) -> Result<(), Error> {
    if lengths.iter().any(|&other| other != length) {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}

fn encap_batch(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    encapsulated: &mut [[u8; 32]],
    secrets: &mut [SenderSecretScratch],
    scratch: &mut [BatchScratch],
    mut consume: impl FnMut(usize, Result<SharedSecret, Error>),
) -> Result<(), Error> {
    bounds(
        recipients.len(),
        &[ikms.len(), encapsulated.len(), secrets.len(), scratch.len()],
    )?;
    let result = (|| {
        for (ikm, secret) in ikms.iter().zip(secrets.iter_mut()) {
            secret.0 = Some(derive_secret(ikm)?);
        }
        x::public_keys_batch_experimental(
            secrets.iter().map(|secret| secret.0.as_ref().unwrap()),
            encapsulated,
            scratch,
        )
        .map_err(|_| Error::Bounds)?;
        x::agree_batch_independent_experimental(
            secrets.iter().zip(recipients).map(|(secret, public)| {
                (secret.0.as_ref().unwrap(), PublicKey::from_bytes(*public))
            }),
            scratch,
            |i, shared| {
                consume(
                    i,
                    shared
                        .map_err(|_| Error::NonContributory)
                        .and_then(|dh| extract_dh(dh.as_bytes(), &encapsulated[i], &recipients[i])),
                );
            },
        )
        .map_err(|_| Error::Bounds)
    })();
    for secret in secrets {
        secret.0 = None;
    }
    result
}

/// Complete independent DHKEM encapsulations. IKM derivation, public-key
/// generation, DH and labeled ExtractAndExpand all execute in this call.
/// Bounds errors leave every caller buffer untouched. Item errors do not stop
/// other items; an invalid peer still receives its derived public encapsulation.
pub fn encap_with_ikm_batch(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    encapsulated: &mut [[u8; 32]],
    output: &mut [Result<SharedSecret, Error>],
    secrets: &mut [SenderSecretScratch],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    bounds(recipients.len(), &[output.len()])?;
    encap_batch(
        recipients,
        ikms,
        encapsulated,
        secrets,
        scratch,
        |i, shared| {
            output[i] = shared;
        },
    )
}

/// Complete independent sender setups. Public info may be prepared once within
/// the call; each result starts at sequence zero and cannot clone its context.
pub fn setup_senders_with_ikm_batch(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    info: &PreparedBaseInfo,
    encapsulated: &mut [[u8; 32]],
    output: &mut [Result<Sender, Error>],
    secrets: &mut [SenderSecretScratch],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    bounds(recipients.len(), &[output.len()])?;
    encap_batch(
        recipients,
        ikms,
        encapsulated,
        secrets,
        scratch,
        |i, shared| {
            output[i] = shared.and_then(|shared| Context::from_shared(shared, info).map(Sender));
        },
    )
}

/// Fresh recipient imports and their matching public derivations. The caller
/// supplies only raw secret bytes; no unverified secret/public association is
/// admitted. The public scratch contains no secret and is overwritten fully.
pub fn import_recipients_batch(
    secrets: &[[u8; 32]],
    output: &mut [Option<PreparedRecipient>],
    public: &mut [[u8; 32]],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    bounds(secrets.len(), &[output.len(), public.len(), scratch.len()])?;
    for (secret, out) in secrets.iter().zip(output.iter_mut()) {
        *out = Some(PreparedRecipient {
            secret: SecretKey::from_bytes(*secret),
            public: [0; 32],
        });
    }
    x::public_keys_batch_experimental(
        output.iter().map(|out| &out.as_ref().unwrap().secret),
        public,
        scratch,
    )
    .map_err(|_| Error::Bounds)?;
    for (out, public) in output.iter_mut().zip(public) {
        out.as_mut().unwrap().public = *public;
    }
    Ok(())
}

/// Independent receiver setups with an exact matched recipient per record.
/// A shared epoch recipient can be repeated in the borrowed reference slice.
/// Every remote encoding remains byte-for-byte in its own KEM transcript.
pub fn setup_receivers_batch(
    recipients: &[&PreparedRecipient],
    encapsulated: &[[u8; 32]],
    info: &PreparedBaseInfo,
    output: &mut [Result<Receiver, Error>],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    bounds(
        recipients.len(),
        &[encapsulated.len(), output.len(), scratch.len()],
    )?;
    x::agree_batch_independent_experimental(
        recipients
            .iter()
            .zip(encapsulated)
            .map(|(recipient, enc)| (&recipient.secret, PublicKey::from_bytes(*enc))),
        scratch,
        |i, shared| {
            output[i] = shared
                .map_err(|_| Error::NonContributory)
                .and_then(|dh| extract_dh(dh.as_bytes(), &encapsulated[i], &recipients[i].public))
                .and_then(|shared| Context::from_shared(shared, info).map(Receiver));
        },
    )
    .map_err(|_| Error::Bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hundred_fresh_establishments_match_scalar_and_preserve_record_sequences() {
        const N: usize = 100;
        let raw: [[u8; 32]; N] = core::array::from_fn(|i| [i as u8; 32]);
        let ikms: [[u8; 32]; N] = core::array::from_fn(|i| [i as u8 + 101; 32]);
        let info = PreparedBaseInfo::new(b"independent-batch-test").unwrap();
        let mut scratch: [BatchScratch; N] = core::array::from_fn(|_| BatchScratch::default());
        let mut recipients: [Option<PreparedRecipient>; N] = core::array::from_fn(|_| None);
        let mut public = [[0; 32]; N];
        import_recipients_batch(&raw, &mut recipients, &mut public, &mut scratch).unwrap();
        for i in 0..N {
            assert_eq!(
                &public[i],
                PreparedRecipient::from_secret_bytes(raw[i]).public_key()
            );
            assert_eq!(recipients[i].as_ref().unwrap().public_key(), &public[i]);
        }
        let mut secrets: [SenderSecretScratch; N] =
            core::array::from_fn(|_| SenderSecretScratch::default());
        let mut enc = [[0; 32]; N];
        let mut senders: [Result<Sender, Error>; N] = core::array::from_fn(|_| Err(Error::Bounds));
        setup_senders_with_ikm_batch(
            &public,
            &ikms,
            &info,
            &mut enc,
            &mut senders,
            &mut secrets,
            &mut scratch,
        )
        .unwrap();
        assert!(secrets.iter().all(|secret| secret.0.is_none()));
        let references: [&PreparedRecipient; N] =
            core::array::from_fn(|i| recipients[i].as_ref().unwrap());
        let mut receivers: [Result<Receiver, Error>; N] =
            core::array::from_fn(|_| Err(Error::Bounds));
        setup_receivers_batch(&references, &enc, &info, &mut receivers, &mut scratch).unwrap();
        for i in 0..N {
            let (scalar_enc, mut scalar) =
                setup_sender_with_ikm(&public[i], &info, &ikms[i]).unwrap();
            assert_eq!(scalar_enc, enc[i]);
            let sender = senders[i].as_mut().unwrap();
            let receiver = receivers[i].as_mut().unwrap();
            for sequence in 0..3 {
                assert_eq!(sender.sequence(), sequence);
                assert_eq!(receiver.sequence(), sequence);
                let plain = [i as u8; 65];
                let mut actual = plain;
                let mut expected = plain;
                let tag = sender.seal_in_place(b"aad", &mut actual).unwrap();
                assert_eq!(tag, scalar.seal_in_place(b"aad", &mut expected).unwrap());
                assert_eq!(actual, expected);
                let mut rejected = actual;
                let mut bad = tag;
                bad[0] ^= 1;
                assert_eq!(
                    receiver.open_in_place(b"aad", &mut rejected, &bad),
                    Err(Error::Authentication)
                );
                assert_eq!(rejected, [0; 65]);
                assert_eq!(receiver.sequence(), sequence);
                receiver.open_in_place(b"aad", &mut actual, &tag).unwrap();
                assert_eq!(actual, plain);
            }
        }
        // One zero output must not invalidate its neighbors. High-bit aliases
        // retain their exact bytes in the KEM transcript, as scalar decap does.
        enc[0] = [0; 32];
        enc[1] = [0; 32];
        enc[1][0] = 1;
        enc[7][31] ^= 0x80;
        setup_receivers_batch(&references, &enc, &info, &mut receivers, &mut scratch).unwrap();
        for i in 0..N {
            let scalar = references[i].setup_receiver(&enc[i], &info);
            match (&receivers[i], scalar) {
                (Ok(batch), Ok(single)) => {
                    let mut a = [0; 32];
                    let mut b = [0; 32];
                    batch.exporter().export(b"test", &mut a).unwrap();
                    single.exporter().export(b"test", &mut b).unwrap();
                    assert_eq!(a, b);
                }
                (Err(a), Err(b)) => assert_eq!(*a, b),
                _ => panic!("receiver acceptance differs at {i}"),
            }
        }
        public[17] = [0; 32];
        public[63] = [0; 32];
        public[63][0] = 1;
        let mut shared: [Result<SharedSecret, Error>; N] =
            core::array::from_fn(|_| Err(Error::Bounds));
        encap_with_ikm_batch(
            &public,
            &ikms,
            &mut enc,
            &mut shared,
            &mut secrets,
            &mut scratch,
        )
        .unwrap();
        for i in 0..N {
            match (&shared[i], encap_with_ikm(&public[i], &ikms[i])) {
                (Ok(batch), Ok((single_enc, single))) => {
                    assert_eq!(batch.as_bytes(), single.as_bytes());
                    assert_eq!(enc[i], single_enc);
                }
                (Err(a), Err(b)) => assert_eq!(*a, b),
                _ => panic!("sender acceptance differs at {i}"),
            }
        }
        assert!(secrets.iter().all(|secret| secret.0.is_none()));
        // Checked lengths fail before overwriting an encapsulation or result.
        let saved = enc;
        assert_eq!(
            setup_senders_with_ikm_batch(
                &public[..N - 1],
                &ikms,
                &info,
                &mut enc,
                &mut senders,
                &mut secrets,
                &mut scratch
            ),
            Err(Error::Bounds)
        );
        assert_eq!(enc, saved);
        assert!(senders.iter().all(Result::is_ok));
        setup_senders_with_ikm_batch(&[], &[], &info, &mut [], &mut [], &mut [], &mut []).unwrap();
        setup_receivers_batch(&[], &[], &info, &mut [], &mut []).unwrap();
        import_recipients_batch(&[], &mut [], &mut [], &mut []).unwrap();
    }
}
