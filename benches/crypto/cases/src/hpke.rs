//! Fixed-suite HPKE establishment, established contexts and exported independent
//! AEAD are separate cases. Buffer restoration is included in timed in-place
//! operations; fixture generation and independent cross-checks are setup work.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_hpke as h;
use core::hint::black_box;

#[cfg(feature = "experimental-batch-inversion")]
mod cohort;

const INFO: &[u8] = b"newstack.crypto.hpke.bench.v1";
const AAD: &[u8] = b"newstack.crypto.hpke.record.v1";
fn checksum(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0u64, |a, b| a.rotate_left(5) ^ u64::from(*b))
}
fn invalid(pattern: Pattern, i: usize) -> bool {
    match pattern {
        Pattern::Valid => false,
        Pattern::Invalid => true,
        Pattern::Mixed => i % 2 == 1,
    }
}
fn seed(p: &Params, i: usize, domain: u8, distinct: bool) -> [u8; 32] {
    let mut bytes = [0; 17];
    bytes[..8].copy_from_slice(&p.seed.to_le_bytes());
    bytes[8..16].copy_from_slice(&(if distinct { i as u64 } else { 0 }).to_le_bytes());
    bytes[16] = domain;
    cdk_rsx_crypto_hash::sha256(&bytes)
}

#[derive(Clone, Copy)]
enum Mode {
    RecipientImport,
    RecipientDerive,
    Encap,
    DecapCold,
    Decap,
    SenderSetup,
    ReceiverCold,
    ReceiverCached,
    ReceiverPrepared,
    Seal,
    Open,
    SessionSeal,
    SessionOpen,
    Export,
    ExportedSeal,
    ExportedOpen,
}

pub fn cases() -> Vec<Case> {
    let mut cases = vec![
        Case {
            id: "dhkem.x25519.recipient.import",
            description: "private-byte import plus cached recipient public derivation",
            prepare: |p| prepare(p, Mode::RecipientImport),
        },
        Case {
            id: "dhkem.x25519.keygen",
            description: "RFC9180 DeriveKeyPair from caller-provided IKM",
            prepare: |p| prepare(p, Mode::RecipientDerive),
        },
        Case {
            id: "dhkem.x25519.encap",
            description: "fresh deterministic fixture IKM; ephemeral key generation plus DHKEM",
            prepare: |p| prepare(p, Mode::Encap),
        },
        Case {
            id: "dhkem.x25519.decap.cold",
            description: "recipient public derivation plus independent DHKEM decapsulation",
            prepare: |p| prepare(p, Mode::DecapCold),
        },
        Case {
            id: "dhkem.x25519.decap.cached",
            description: "DHKEM decapsulation reusing matched recipient public key",
            prepare: |p| prepare(p, Mode::Decap),
        },
        Case {
            id: "hpke.base.sender.setup",
            description: "independent Base sender establishment; prepared suite/info",
            prepare: |p| prepare(p, Mode::SenderSetup),
        },
        Case {
            id: "hpke.base.receiver.setup.cold",
            description: "receiver establishment including public derivation and info hashing",
            prepare: |p| prepare(p, Mode::ReceiverCold),
        },
        Case {
            id: "hpke.base.receiver.setup.cached-key",
            description: "receiver establishment with cached key; info hashing remains",
            prepare: |p| prepare(p, Mode::ReceiverCached),
        },
        Case {
            id: "hpke.base.receiver.setup.prepared",
            description: "receiver establishment with cached key and prepared public info",
            prepare: |p| prepare(p, Mode::ReceiverPrepared),
        },
        Case {
            id: "hpke.base.single.seal",
            description: "independent setup plus one in-place ChaCha20Poly1305 seal",
            prepare: |p| prepare(p, Mode::Seal),
        },
        Case {
            id: "hpke.base.single.open",
            description: "independent prepared-key setup plus one authenticated open",
            prepare: |p| prepare(p, Mode::Open),
        },
        Case {
            id: "hpke.base.session.seal",
            description: "independent per-record established senders; setup excluded, sequence advances",
            prepare: |p| prepare(p, Mode::SessionSeal),
        },
        Case {
            id: "hpke.base.session.open",
            description: "independent per-record receivers; next ciphertext generated after timing",
            prepare: |p| prepare(p, Mode::SessionOpen),
        },
        Case {
            id: "hpke.base.export",
            description: "prepared exporter; message is exporter context, output32B",
            prepare: |p| prepare(p, Mode::Export),
        },
        Case {
            id: "hpke.exported-aead.seal",
            description: "independent AEAD from framed HPKE export; explicit unique nonce",
            prepare: |p| prepare(p, Mode::ExportedSeal),
        },
        Case {
            id: "hpke.exported-aead.open",
            description: "independent exported AEAD open; explicit nonce and rejection wipe",
            prepare: |p| prepare(p, Mode::ExportedOpen),
        },
    ];
    cases.push(Case {
        id: "hpke.base.session.seal.single-context",
        description: "one established sender seals the complete cohort in order",
        prepare: |p| prepare_single_session(p, true),
    });
    cases.push(Case {
        id: "hpke.base.session.open.single-context",
        description: "one established receiver opens ordered cohort; valid inputs only",
        prepare: |p| prepare_single_session(p, false),
    });
    #[cfg(feature = "experimental-batch-inversion")]
    cases.extend(cohort::cases());
    cases
}

struct Key {
    secret: [u8; 32],
    recipient: h::PreparedRecipient,
    public: [u8; 32],
    derived_public: [u8; 32],
}
struct Record {
    key: usize,
    ikm: [u8; 32],
    enc: [u8; 32],
    shared: [u8; 32],
    plaintext: Vec<u8>,
    ciphertext: Vec<u8>,
    output: Vec<u8>,
    tag: [u8; 16],
    output_tag: [u8; 16],
    output32: [u8; 32],
    output_enc: [u8; 32],
    export_answer: [u8; 32],
    nonce: [u8; 12],
    sender: Option<h::Sender>,
    receiver: Option<h::Receiver>,
    exported: Option<h::ExportedAead>,
    recipient_output: Option<h::PreparedRecipient>,
    good: bool,
    error: Option<h::Error>,
    ran: bool,
}
struct Fixture {
    mode: Mode,
    keys: Vec<Key>,
    info: h::PreparedBaseInfo,
    records: Vec<Record>,
}

fn prepare(p: &Params, mode: Mode) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(prepare_fixture(p, mode)?))
}

fn prepare_fixture(p: &Params, mode: Mode) -> Result<Fixture, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("HPKE fixture bounds: batch1..500, message<=1MiB, aggregate<=8MiB".into());
    }
    let info = h::PreparedBaseInfo::new(INFO).map_err(|e| format!("info: {e:?}"))?;
    let key_count = if p.distinct { p.batch } else { 1 };
    let keys: Vec<_> = (0..key_count)
        .map(|i| {
            let secret = seed(p, i, 21, p.distinct);
            let recipient = h::PreparedRecipient::from_secret_bytes(secret);
            let public = *recipient.public_key();
            let derived_public = *h::PreparedRecipient::from_ikm(&secret)
                .unwrap()
                .public_key();
            Key {
                secret,
                recipient,
                public,
                derived_public,
            }
        })
        .collect();
    let mut records = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let key = if p.distinct { i } else { 0 };
        // Every record is an independent fixture session, even with one
        // repeatedly used recipient key. This avoids sharing nonce domains.
        let ikm = seed(p, i, 22, true);
        let (enc, mut sender) = h::setup_sender_with_ikm(&keys[key].public, &info, &ikm).unwrap();
        let receiver = keys[key].recipient.setup_receiver(&enc, &info).unwrap();
        let shared = *keys[key].recipient.decap(&enc).unwrap().as_bytes();
        let plaintext: Vec<_> = (0..p.message_len)
            .map(|j| (j as u8).wrapping_add(if p.distinct { i as u8 } else { 0 }))
            .collect();
        let mut ciphertext = plaintext.clone();
        let tag = if matches!(mode, Mode::ExportedOpen) {
            let cipher = sender
                .exporter()
                .exported_aead(b"sender-to-recipient")
                .unwrap();
            cipher
                .seal_in_place(&[0; 12], AAD, &mut ciphertext)
                .unwrap()
        } else {
            sender.seal_in_place(AAD, &mut ciphertext).unwrap()
        };
        let mut export_answer = [0; 32];
        sender
            .exporter()
            .export(&plaintext, &mut export_answer)
            .unwrap();
        let exported = matches!(mode, Mode::ExportedSeal | Mode::ExportedOpen).then(|| {
            sender
                .exporter()
                .exported_aead(b"sender-to-recipient")
                .unwrap()
        });
        // Established seals start before sequence0. Established opens retain
        // the generator after sequence0, ready to create the next input later.
        let sender = match mode {
            Mode::SessionSeal => Some(
                h::setup_sender_with_ikm(&keys[key].public, &info, &ikm)
                    .unwrap()
                    .1,
            ),
            Mode::SessionOpen | Mode::Export => Some(sender),
            _ => None,
        };
        let receiver = matches!(mode, Mode::SessionSeal | Mode::SessionOpen).then_some(receiver);
        records.push(Record {
            key,
            ikm,
            enc,
            shared,
            plaintext,
            output: vec![0; p.message_len],
            ciphertext,
            tag,
            output_tag: [0; 16],
            output32: [0; 32],
            output_enc: [0; 32],
            export_answer,
            nonce: [0; 12],
            sender,
            receiver,
            exported,
            recipient_output: None,
            good: !invalid(p.pattern, i),
            error: None,
            ran: false,
        });
    }
    Ok(Fixture {
        mode,
        keys,
        info,
        records,
    })
}

impl Operation for Fixture {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.records.len();
        let record = &mut self.records[i];
        let key = &self.keys[record.key];
        record.error = None;
        record.ran = true;
        let remote = if record.good { key.public } else { [0; 32] };
        let enc = if record.good { record.enc } else { [0; 32] };
        match self.mode {
            Mode::RecipientImport => {
                record.recipient_output = Some(h::PreparedRecipient::from_secret_bytes(black_box(
                    key.secret,
                )));
                record.output32 = *record.recipient_output.as_ref().unwrap().public_key();
            }
            Mode::RecipientDerive => {
                record.recipient_output =
                    Some(h::PreparedRecipient::from_ikm(black_box(&key.secret)).unwrap());
                record.output32 = *record.recipient_output.as_ref().unwrap().public_key();
            }
            Mode::Encap => match h::encap_with_ikm(black_box(&remote), black_box(&record.ikm)) {
                Ok((enc, shared)) => {
                    record.output32 = *shared.as_bytes();
                    record.output_enc = enc;
                }
                Err(e) => {
                    record.output32 = [0; 32];
                    record.output_enc = [0; 32];
                    record.error = Some(e);
                }
            },
            Mode::Decap | Mode::DecapCold => {
                let result = if matches!(self.mode, Mode::DecapCold) {
                    h::PreparedRecipient::from_secret_bytes(black_box(key.secret))
                        .decap(black_box(&enc))
                } else {
                    key.recipient.decap(black_box(&enc))
                };
                match result {
                    Ok(shared) => record.output32 = *shared.as_bytes(),
                    Err(e) => {
                        record.output32 = [0; 32];
                        record.error = Some(e);
                    }
                }
            }
            Mode::SenderSetup => match h::setup_sender_with_ikm(
                black_box(&remote),
                &self.info,
                black_box(&record.ikm),
            ) {
                Ok((enc, sender)) => {
                    record.output32 = enc;
                    record.sender = Some(sender);
                    black_box(&record.sender);
                }
                Err(e) => {
                    record.error = Some(e);
                    record.output32 = [0; 32];
                    record.sender = None;
                }
            },
            Mode::ReceiverCold | Mode::ReceiverCached | Mode::ReceiverPrepared => {
                let receiver = match self.mode {
                    Mode::ReceiverCold => {
                        h::setup_receiver(black_box(&key.secret), black_box(&enc), black_box(INFO))
                    }
                    Mode::ReceiverCached => key.recipient.setup_receiver(
                        black_box(&enc),
                        &h::PreparedBaseInfo::new(black_box(INFO)).unwrap(),
                    ),
                    _ => key.recipient.setup_receiver(black_box(&enc), &self.info),
                };
                match receiver {
                    Ok(receiver) => {
                        record.receiver = Some(receiver);
                        record.output32 = enc;
                        black_box(&record.receiver);
                    }
                    Err(e) => {
                        record.error = Some(e);
                        record.output32 = [0; 32];
                        record.receiver = None;
                    }
                }
            }
            Mode::Seal | Mode::SessionSeal | Mode::ExportedSeal => {
                record.output.copy_from_slice(black_box(&record.plaintext));
                let result = match self.mode {
                    Mode::Seal => h::setup_sender_with_ikm(
                        black_box(&key.public),
                        &self.info,
                        black_box(&record.ikm),
                    )
                    .unwrap()
                    .1
                    .seal_in_place(black_box(AAD), black_box(&mut record.output)),
                    Mode::SessionSeal => record
                        .sender
                        .as_mut()
                        .unwrap()
                        .seal_in_place(black_box(AAD), black_box(&mut record.output)),
                    _ => {
                        record.nonce[4..].copy_from_slice(&iteration.to_be_bytes());
                        record.exported.as_ref().unwrap().seal_in_place(
                            black_box(&record.nonce),
                            black_box(AAD),
                            black_box(&mut record.output),
                        )
                    }
                };
                match result {
                    Ok(tag) => record.output_tag = tag,
                    Err(e) => record.error = Some(e),
                }
            }
            Mode::Open | Mode::SessionOpen | Mode::ExportedOpen => {
                record.output.copy_from_slice(black_box(&record.ciphertext));
                let mut tag = record.tag;
                if !record.good {
                    tag[0] ^= 1;
                }
                let result = match self.mode {
                    Mode::Open => key
                        .recipient
                        .setup_receiver(black_box(&record.enc), &self.info)
                        .unwrap()
                        .open_in_place(
                            black_box(AAD),
                            black_box(&mut record.output),
                            black_box(&tag),
                        ),
                    Mode::SessionOpen => record.receiver.as_mut().unwrap().open_in_place(
                        black_box(AAD),
                        black_box(&mut record.output),
                        black_box(&tag),
                    ),
                    _ => record.exported.as_ref().unwrap().open_in_place(
                        black_box(&record.nonce),
                        black_box(AAD),
                        black_box(&mut record.output),
                        black_box(&tag),
                    ),
                };
                record.error = result.err();
            }
            Mode::Export => {
                record.error = record
                    .sender
                    .as_ref()
                    .unwrap()
                    .exporter()
                    .export(
                        black_box(&record.plaintext),
                        black_box(&mut record.output32),
                    )
                    .err();
            }
        }
        black_box(&record.output);
        black_box(&record.output32);
        black_box(&record.output_enc);
        black_box(&record.output_tag);
        black_box(record.error);
        let bytes = if matches!(
            self.mode,
            Mode::Seal
                | Mode::SessionSeal
                | Mode::ExportedSeal
                | Mode::Open
                | Mode::SessionOpen
                | Mode::ExportedOpen
        ) {
            checksum(&record.output) ^ checksum(&record.output_tag)
        } else {
            checksum(&record.output32) ^ checksum(&record.output_enc)
        };
        bytes ^ record.error.is_none() as u64
    }

    fn check(&mut self) -> Result<(), String> {
        for (i, r) in self.records.iter_mut().enumerate().filter(|(_, r)| r.ran) {
            let key = &self.keys[r.key];
            let okay = match self.mode {
                Mode::RecipientImport => r.error.is_none() && r.output32 == key.public,
                Mode::RecipientDerive => r.error.is_none() && r.output32 == key.derived_public,
                Mode::Encap => {
                    if r.good {
                        r.error.is_none() && r.output32 == r.shared && r.output_enc == r.enc
                    } else {
                        r.error == Some(h::Error::NonContributory)
                            && r.output32 == [0; 32]
                            && r.output_enc == [0; 32]
                    }
                }
                Mode::Decap | Mode::DecapCold => {
                    if r.good {
                        r.error.is_none() && r.output32 == r.shared
                    } else {
                        r.error == Some(h::Error::NonContributory) && r.output32 == [0; 32]
                    }
                }
                Mode::SenderSetup => {
                    if r.good {
                        let mut out = [0; 32];
                        r.sender
                            .as_ref()
                            .unwrap()
                            .exporter()
                            .export(&r.plaintext, &mut out)
                            .unwrap();
                        r.error.is_none() && r.output32 == r.enc && out == r.export_answer
                    } else {
                        r.error == Some(h::Error::NonContributory) && r.sender.is_none()
                    }
                }
                Mode::ReceiverCold | Mode::ReceiverCached | Mode::ReceiverPrepared => {
                    if r.good {
                        let mut out = [0; 32];
                        r.receiver
                            .as_ref()
                            .unwrap()
                            .exporter()
                            .export(&r.plaintext, &mut out)
                            .unwrap();
                        r.error.is_none() && out == r.export_answer
                    } else {
                        r.error == Some(h::Error::NonContributory) && r.receiver.is_none()
                    }
                }
                Mode::Seal => {
                    r.error.is_none() && r.output == r.ciphertext && r.output_tag == r.tag
                }
                Mode::SessionSeal => {
                    let result = r.receiver.as_mut().unwrap().open_in_place(
                        AAD,
                        &mut r.output,
                        &r.output_tag,
                    );
                    r.error.is_none() && result.is_ok() && r.output == r.plaintext
                }
                Mode::Open | Mode::SessionOpen | Mode::ExportedOpen => {
                    if r.good {
                        r.error.is_none() && r.output == r.plaintext
                    } else {
                        r.error == Some(h::Error::Authentication)
                            && r.output.iter().all(|b| *b == 0)
                    }
                }
                Mode::Export => r.error.is_none() && r.output32 == r.export_answer,
                Mode::ExportedSeal => {
                    let result = r.exported.as_ref().unwrap().open_in_place(
                        &r.nonce,
                        AAD,
                        &mut r.output,
                        &r.output_tag,
                    );
                    r.error.is_none() && result.is_ok() && r.output == r.plaintext
                }
            };
            if !okay {
                return Err(format!(
                    "HPKE complete output or rejection differs at record{i}"
                ));
            }
            if matches!(self.mode, Mode::SessionOpen) && r.good {
                // The next input is generated outside the timer with the
                // matching sender, after checking the preceding plaintext.
                r.ciphertext.copy_from_slice(&r.plaintext);
                r.tag = r
                    .sender
                    .as_mut()
                    .unwrap()
                    .seal_in_place(AAD, &mut r.ciphertext)
                    .unwrap();
            }
            r.ran = false;
        }
        Ok(())
    }
}

struct SessionRecord {
    plain: Vec<u8>,
    cipher: Vec<u8>,
    output: Vec<u8>,
    tag: [u8; 16],
    output_tag: [u8; 16],
}
struct SingleSession {
    seal: bool,
    sender: h::Sender,
    receiver: h::Receiver,
    records: Vec<SessionRecord>,
    error: Option<h::Error>,
}

fn prepare_single_session(p: &Params, seal: bool) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("single-session fixture bounds exceeded".into());
    }
    if !seal && p.pattern != Pattern::Valid {
        return Err("ordered single-context opens require valid fixtures; corrupt independent records use session.open".into());
    }
    let info = h::PreparedBaseInfo::new(INFO).unwrap();
    let recipient = h::PreparedRecipient::from_secret_bytes(seed(p, 0, 31, false));
    let (enc, mut sender) =
        h::setup_sender_with_ikm(recipient.public_key(), &info, &seed(p, 0, 32, false)).unwrap();
    let receiver = recipient.setup_receiver(&enc, &info).unwrap();
    let mut records = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let plain: Vec<_> = (0..p.message_len)
            .map(|j| (j as u8).wrapping_add(if p.distinct { i as u8 } else { 0 }))
            .collect();
        let mut cipher = plain.clone();
        let tag = if seal {
            [0; 16]
        } else {
            sender.seal_in_place(AAD, &mut cipher).unwrap()
        };
        records.push(SessionRecord {
            plain,
            cipher,
            output: vec![0; p.message_len],
            tag,
            output_tag: [0; 16],
        });
    }
    Ok(Box::new(SingleSession {
        seal,
        sender,
        receiver,
        records,
        error: None,
    }))
}

impl Operation for SingleSession {
    fn operations_per_run(&self) -> usize {
        self.records.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        self.error = None;
        let mut sum = 0u64;
        for r in &mut self.records {
            if self.seal {
                r.output.copy_from_slice(black_box(&r.plain));
                match self
                    .sender
                    .seal_in_place(black_box(AAD), black_box(&mut r.output))
                {
                    Ok(tag) => r.output_tag = tag,
                    Err(e) => self.error = Some(e),
                }
            } else {
                r.output.copy_from_slice(black_box(&r.cipher));
                if let Err(e) = self.receiver.open_in_place(
                    black_box(AAD),
                    black_box(&mut r.output),
                    black_box(&r.tag),
                ) {
                    self.error = Some(e);
                }
            }
            black_box(&r.output);
            black_box(&r.output_tag);
            sum = sum.rotate_left(7) ^ checksum(&r.output) ^ checksum(&r.output_tag);
        }
        sum ^ self.error.is_none() as u64
    }
    fn check(&mut self) -> Result<(), String> {
        if let Some(error) = self.error {
            return Err(format!("single-context operation failed: {error:?}"));
        }
        for (i, r) in self.records.iter_mut().enumerate() {
            if self.seal {
                self.receiver
                    .open_in_place(AAD, &mut r.output, &r.output_tag)
                    .map_err(|e| format!("single-context seal{i}: {e:?}"))?;
            }
            if r.output != r.plain {
                return Err(format!("single-context complete plaintext mismatch{i}"));
            }
        }
        if !self.seal {
            for r in &mut self.records {
                r.cipher.copy_from_slice(&r.plain);
                r.tag = self.sender.seal_in_place(AAD, &mut r.cipher).unwrap();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_case_checks_two_rounds_and_all_patterns() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                for case in cases() {
                    let p = Params {
                        message_len: 33,
                        batch: 3,
                        seed: 19,
                        pattern,
                        distinct,
                    };
                    let prepared = (case.prepare)(&p);
                    if case.id == "hpke.base.session.open.single-context"
                        && pattern != Pattern::Valid
                    {
                        assert!(prepared.is_err());
                        continue;
                    }
                    let mut op = prepared.unwrap();
                    for i in 0..6 {
                        op.run(i);
                        op.check().unwrap_or_else(|e| panic!("{}: {e}", case.id));
                    }
                }
            }
        }
    }

    fn cohort(case: Case, p: Params) {
        let prepared = (case.prepare)(&p);
        if case.id == "hpke.base.session.open.single-context" && p.pattern != Pattern::Valid {
            assert!(prepared.is_err());
            return;
        }
        let mut operation = prepared.unwrap();
        let group = operation.operations_per_run();
        assert_ne!(group, 0);
        assert_eq!(p.batch % group, 0);
        let calls = p.batch / group;
        for round in 0..2 {
            for i in 0..calls {
                operation.run((round * calls + i) as u64);
            }
            operation
                .check()
                .unwrap_or_else(|e| panic!("{} batch{}: {e}", case.id, p.batch));
        }
    }

    #[test]
    fn driver_checks_whole_cohorts_without_quadratic_group_work() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for message_len in [0, 65] {
                for distinct in [false, true] {
                    for case in cases() {
                        cohort(
                            case,
                            Params {
                                message_len,
                                batch: 8,
                                seed: 29,
                                pattern,
                                distinct,
                            },
                        );
                    }
                }
            }
        }
        for id in [
            "hpke.base.session.seal",
            "hpke.base.session.open",
            "hpke.base.session.seal.single-context",
            "hpke.base.session.open.single-context",
            "hpke.exported-aead.open",
        ] {
            let case = cases().into_iter().find(|c| c.id == id).unwrap();
            cohort(
                case,
                Params {
                    message_len: 32,
                    batch: 500,
                    seed: 29,
                    pattern: Pattern::Valid,
                    distinct: false,
                },
            );
        }
    }
}
