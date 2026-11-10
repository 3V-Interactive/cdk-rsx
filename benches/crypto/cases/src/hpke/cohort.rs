//! Complete fresh-context cohorts. All public-info/key preparation, output
//! context allocation and batch scratch allocation/clearing happen in run.
use super::*;
use cdk_rsx_crypto_curves::x25519 as x;
use h::experimental as e;

#[derive(Clone, Copy)]
enum Kind {
    Encap,
    Sender,
    Receiver,
    Seal,
    Open,
}

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "dhkem.x25519.encap.fresh-call.scalar-cohort",
            description: "independent fresh encapsulations; all IKM/key/KEM work in call",
            prepare: |p| prepare(p, Kind::Encap, false, false),
        },
        Case {
            id: "dhkem.x25519.encap.fresh-call.batch-experimental",
            description: "independent fresh encapsulations; two shared inversions, scratch allocation in call",
            prepare: |p| prepare(p, Kind::Encap, true, false),
        },
        Case {
            id: "hpke.base.sender.setup.fresh-call.scalar-cohort",
            description: "fresh independent sender contexts; one info preparation inside call",
            prepare: |p| prepare(p, Kind::Sender, false, false),
        },
        Case {
            id: "hpke.base.sender.setup.fresh-call.batch-experimental",
            description: "fresh independent sender contexts; one info preparation and batch scratch inside call",
            prepare: |p| prepare(p, Kind::Sender, true, false),
        },
        Case {
            id: "hpke.base.receiver.setup.fresh-call.scalar-cohort",
            description: "fresh independent receiver contexts; every recipient public derivation and one info preparation inside call",
            prepare: |p| prepare(p, Kind::Receiver, false, false),
        },
        Case {
            id: "hpke.base.receiver.setup.fresh-call.batch-experimental",
            description: "fresh independent receivers; recipient public derivations, info and batch scratch inside call",
            prepare: |p| prepare(p, Kind::Receiver, true, false),
        },
        Case {
            id: "hpke.base.single.seal.fresh-call.scalar-cohort",
            description: "independent fresh setup and seal; info preparation inside call, no seal rejection mode",
            prepare: |p| prepare(p, Kind::Seal, false, false),
        },
        Case {
            id: "hpke.base.single.seal.fresh-call.batch-experimental",
            description: "independent fresh batch setup and seal; info and batch scratch inside call, no seal rejection mode",
            prepare: |p| prepare(p, Kind::Seal, true, false),
        },
        Case {
            id: "hpke.base.single.open.fresh-call.scalar-cohort",
            description: "fresh recipient public derivations, info, receiver contexts and open inside call",
            prepare: |p| prepare(p, Kind::Open, false, false),
        },
        Case {
            id: "hpke.base.single.open.fresh-call.batch-experimental",
            description: "fresh batch recipient/public/context setup and authenticated open; scratch allocation inside call",
            prepare: |p| prepare(p, Kind::Open, true, false),
        },
        Case {
            id: "hpke.base.receiver.setup.epoch-key-in-call.scalar-cohort",
            description: "explicit common recipient epoch: derive one matched recipient and info inside call, independent contexts",
            prepare: |p| prepare(p, Kind::Receiver, false, true),
        },
        Case {
            id: "hpke.base.receiver.setup.epoch-key-in-call.batch-experimental",
            description: "explicit common recipient epoch: recipient/info preparation and batch scratch inside call",
            prepare: |p| prepare(p, Kind::Receiver, true, true),
        },
    ]
}

struct Cohort {
    source: Fixture,
    kind: Kind,
    batch: bool,
    epoch: bool,
    raw_secrets: Vec<[u8; 32]>,
    recipients: Vec<[u8; 32]>,
    ikms: Vec<[u8; 32]>,
    encapsulated: Vec<[u8; 32]>,
    senders: Vec<Result<h::Sender, h::Error>>,
    receivers: Vec<Result<h::Receiver, h::Error>>,
    shared: Vec<Result<h::SharedSecret, h::Error>>,
}

fn prepare(p: &Params, kind: Kind, batch: bool, epoch: bool) -> Result<Box<dyn Operation>, String> {
    // An epoch deliberately has one recipient even when plaintexts and sender
    // IKMs are distinct. The case name, description and retained source say so.
    let source = if epoch {
        let epoch_params = Params {
            distinct: false,
            ..*p
        };
        prepare_fixture(&epoch_params, Mode::SenderSetup)?
    } else {
        prepare_fixture(p, Mode::SenderSetup)?
    };
    let raw_secrets = source
        .records
        .iter()
        .map(|r| source.keys[r.key].secret)
        .collect();
    let recipients = source
        .records
        .iter()
        .map(|r| {
            if matches!(kind, Kind::Encap | Kind::Sender) && !r.good {
                [0; 32]
            } else {
                source.keys[r.key].public
            }
        })
        .collect();
    let encapsulated = source
        .records
        .iter()
        .map(|r| {
            if matches!(kind, Kind::Receiver) && !r.good {
                [0; 32]
            } else {
                r.enc
            }
        })
        .collect();
    let ikms = source.records.iter().map(|r| r.ikm).collect();
    Ok(Box::new(Cohort {
        source,
        kind,
        batch,
        epoch,
        raw_secrets,
        recipients,
        ikms,
        encapsulated,
        senders: Vec::new(),
        receivers: Vec::new(),
        shared: Vec::new(),
    }))
}

impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.source.records.len()
    }

    fn run(&mut self, _: u64) -> u64 {
        let n = self.source.records.len();
        // Result containers and all temporary batch storage are allocated here,
        // including during repeated same-message warm invocations.
        self.senders = Vec::new();
        self.receivers = Vec::new();
        self.shared = Vec::new();
        for r in &mut self.source.records {
            r.error = None;
        }
        let info = (!matches!(self.kind, Kind::Encap))
            .then(|| h::PreparedBaseInfo::new(black_box(INFO)).unwrap());
        if matches!(self.kind, Kind::Encap | Kind::Sender | Kind::Seal) {
            let mut enc = vec![[0; 32]; n];
            if matches!(self.kind, Kind::Encap) {
                self.shared = (0..n).map(|_| Err(h::Error::Bounds)).collect();
            } else {
                self.senders = (0..n).map(|_| Err(h::Error::Bounds)).collect();
            }
            if self.batch {
                let mut secrets: Vec<_> =
                    (0..n).map(|_| e::SenderSecretScratch::default()).collect();
                let mut scratch: Vec<_> = (0..n).map(|_| x::BatchScratch::default()).collect();
                if matches!(self.kind, Kind::Encap) {
                    e::encap_with_ikm_batch(
                        black_box(&self.recipients),
                        black_box(&self.ikms),
                        &mut enc,
                        &mut self.shared,
                        &mut secrets,
                        &mut scratch,
                    )
                    .unwrap();
                } else {
                    e::setup_senders_with_ikm_batch(
                        black_box(&self.recipients),
                        black_box(&self.ikms),
                        info.as_ref().unwrap(),
                        &mut enc,
                        &mut self.senders,
                        &mut secrets,
                        &mut scratch,
                    )
                    .unwrap();
                }
            } else {
                for i in 0..n {
                    if matches!(self.kind, Kind::Encap) {
                        self.shared[i] = match h::encap_with_ikm(
                            black_box(&self.recipients[i]),
                            black_box(&self.ikms[i]),
                        ) {
                            Ok((public, shared)) => {
                                enc[i] = public;
                                Ok(shared)
                            }
                            Err(error) => Err(error),
                        };
                    } else {
                        self.senders[i] = match h::setup_sender_with_ikm(
                            black_box(&self.recipients[i]),
                            info.as_ref().unwrap(),
                            black_box(&self.ikms[i]),
                        ) {
                            Ok((public, sender)) => {
                                enc[i] = public;
                                Ok(sender)
                            }
                            Err(error) => Err(error),
                        };
                    }
                }
            }
            for (i, r) in self.source.records.iter_mut().enumerate() {
                r.output_enc = enc[i];
                if matches!(self.kind, Kind::Encap) {
                    match &self.shared[i] {
                        Ok(shared) => r.output32 = *shared.as_bytes(),
                        Err(error) => {
                            r.output32 = [0; 32];
                            r.error = Some(*error);
                            r.output_enc = [0; 32];
                        }
                    }
                } else if let Err(error) = &self.senders[i] {
                    r.error = Some(*error);
                    r.output_enc = [0; 32];
                }
            }
        } else {
            let info = info.as_ref().unwrap();
            self.receivers = (0..n).map(|_| Err(h::Error::Bounds)).collect();
            if self.epoch {
                let recipient =
                    h::PreparedRecipient::from_secret_bytes(black_box(self.raw_secrets[0]));
                if self.batch {
                    let recipients = vec![&recipient; n];
                    let mut scratch: Vec<_> = (0..n).map(|_| x::BatchScratch::default()).collect();
                    e::setup_receivers_batch(
                        &recipients,
                        black_box(&self.encapsulated),
                        info,
                        &mut self.receivers,
                        &mut scratch,
                    )
                    .unwrap();
                } else {
                    for i in 0..n {
                        self.receivers[i] =
                            recipient.setup_receiver(black_box(&self.encapsulated[i]), info);
                    }
                }
            } else if self.batch {
                let mut recipients: Vec<_> = (0..n).map(|_| None).collect();
                let mut public = vec![[0; 32]; n];
                let mut scratch: Vec<_> = (0..n).map(|_| x::BatchScratch::default()).collect();
                e::import_recipients_batch(
                    black_box(&self.raw_secrets),
                    &mut recipients,
                    &mut public,
                    &mut scratch,
                )
                .unwrap();
                let refs: Vec<_> = recipients.iter().map(|r| r.as_ref().unwrap()).collect();
                e::setup_receivers_batch(
                    &refs,
                    black_box(&self.encapsulated),
                    info,
                    &mut self.receivers,
                    &mut scratch,
                )
                .unwrap();
            } else {
                for i in 0..n {
                    self.receivers[i] =
                        h::PreparedRecipient::from_secret_bytes(black_box(self.raw_secrets[i]))
                            .setup_receiver(black_box(&self.encapsulated[i]), info);
                }
            }
            for (i, r) in self.source.records.iter_mut().enumerate() {
                if let Err(error) = &self.receivers[i] {
                    r.error = Some(*error);
                }
            }
        }
        for (i, r) in self.source.records.iter_mut().enumerate() {
            match self.kind {
                Kind::Seal => {
                    r.output.copy_from_slice(black_box(&r.plaintext));
                    r.output_tag = self.senders[i]
                        .as_mut()
                        .unwrap()
                        .seal_in_place(black_box(AAD), black_box(&mut r.output))
                        .unwrap();
                }
                Kind::Open => {
                    r.output.copy_from_slice(black_box(&r.ciphertext));
                    let mut tag = r.tag;
                    if !r.good {
                        tag[0] ^= 1;
                    }
                    r.error = self.receivers[i]
                        .as_mut()
                        .unwrap()
                        .open_in_place(black_box(AAD), black_box(&mut r.output), black_box(&tag))
                        .err();
                }
                _ => (),
            }
        }
        black_box(&self.senders);
        black_box(&self.receivers);
        black_box(&self.shared);
        self.source.records.iter().fold(0u64, |sum, r| {
            let bytes = match self.kind {
                Kind::Encap => {
                    checksum(black_box(&r.output32)) ^ checksum(black_box(&r.output_enc))
                }
                Kind::Sender => checksum(black_box(&r.output_enc)),
                Kind::Receiver => 0,
                Kind::Seal => {
                    checksum(black_box(&r.output))
                        ^ checksum(black_box(&r.output_tag))
                        ^ checksum(black_box(&r.output_enc))
                }
                Kind::Open => checksum(black_box(&r.output)),
            };
            sum.rotate_left(7) ^ bytes ^ u64::from(r.error.is_none())
        })
    }

    fn check(&mut self) -> Result<(), String> {
        for (i, r) in self.source.records.iter().enumerate() {
            if matches!(self.kind, Kind::Encap | Kind::Sender | Kind::Receiver) && !r.good {
                if r.error != Some(h::Error::NonContributory) {
                    return Err(format!("fresh cohort item {i} did not reject zero DH"));
                }
                continue;
            }
            let okay = match self.kind {
                Kind::Encap => r.output_enc == r.enc && r.output32 == r.shared && r.error.is_none(),
                Kind::Sender | Kind::Receiver => {
                    let exporter = if matches!(self.kind, Kind::Sender) {
                        self.senders[i].as_ref().unwrap().exporter()
                    } else {
                        self.receivers[i].as_ref().unwrap().exporter()
                    };
                    let mut actual = [0; 32];
                    exporter.export(&r.plaintext, &mut actual).unwrap();
                    actual == r.export_answer
                        && r.error.is_none()
                        && (!matches!(self.kind, Kind::Sender) || r.output_enc == r.enc)
                }
                Kind::Seal => {
                    r.error.is_none()
                        && r.output == r.ciphertext
                        && r.output_tag == r.tag
                        && r.output_enc == r.enc
                        && self.senders[i].as_ref().unwrap().sequence() == 1
                }
                Kind::Open if r.good => {
                    r.error.is_none()
                        && r.output == r.plaintext
                        && self.receivers[i].as_ref().unwrap().sequence() == 1
                }
                Kind::Open => {
                    r.error == Some(h::Error::Authentication)
                        && r.output.iter().all(|b| *b == 0)
                        && self.receivers[i].as_ref().unwrap().sequence() == 0
                }
            };
            if !okay {
                return Err(format!(
                    "fresh cohort item {i} differs from independent scalar fixture"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_hundred_context_controls_match_all_results_and_checksums() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            let p = Params {
                batch: 100,
                message_len: 65,
                seed: 91,
                pattern,
                distinct: true,
            };
            for pair in cases().chunks(2) {
                let mut scalar = (pair[0].prepare)(&p).unwrap();
                let mut batch = (pair[1].prepare)(&p).unwrap();
                assert_eq!(scalar.operations_per_run(), 100);
                assert_eq!(batch.operations_per_run(), 100);
                for round in 0..2 {
                    assert_eq!(
                        scalar.run(round),
                        batch.run(round),
                        "{} differs from scalar control",
                        pair[1].id
                    );
                    scalar.check().unwrap();
                    batch.check().unwrap();
                }
            }
        }
    }
}
