//! Fresh independent RFC 9180 compositions of the selected X25519 kernels.
//! The corpus matches hpke::cohort (including unique IKM for repeated keys).
//! Raw inputs and expected answers are staged; every public derivation, IKM
//! expansion, workspace allocation/clear/drop and key schedule is in run.
//! Setup contexts are caller-owned outputs retained for complete checks, as in
//! the existing scalar/batch setup controls; no context is reused by a run.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_hpke::{self as h, simd128 as s};
use core::hint::black_box;
use zeroize::Zeroize;

const INFO: &[u8] = b"newstack.crypto.hpke.bench.v1";
const AAD: &[u8] = b"newstack.crypto.hpke.record.v1";

#[derive(Clone, Copy)]
enum Kind {
    Encap,
    Decap,
    Sender,
    Receiver,
    Seal,
    Open,
}

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "dhkem.x25519.encap.fresh-call.simd128",
            description: "fresh independent RFC DeriveKeyPair, fixed-base public derivation, SIMD DH and KEM; all scratch allocation/clear/drop in call",
            prepare: |p| prepare(p, Kind::Encap),
        },
        Case {
            id: "dhkem.x25519.decap.fresh-call.simd128",
            description: "raw independent recipient secrets, fresh matching public derivation, SIMD DH and exact-byte KEM; all scratch in call",
            prepare: |p| prepare(p, Kind::Decap),
        },
        Case {
            id: "hpke.base.sender.setup.fresh-call.simd128",
            description: "fresh independent sender contexts; IKM, public derivation, SIMD DH, info and all scratch in call; output contexts retained only for checks",
            prepare: |p| prepare(p, Kind::Sender),
        },
        Case {
            id: "hpke.base.receiver.setup.fresh-call.simd128",
            description: "fresh raw independent recipient keys, matching public derivation, SIMD DH, info and contexts in call; output contexts retained only for checks",
            prepare: |p| prepare(p, Kind::Receiver),
        },
        Case {
            id: "hpke.base.single.seal.fresh-call.simd128",
            description: "fresh independent sender setup plus seal; fixed-base public derivation and selected SIMD DH, info/scratch inside call; no seal rejection mode",
            prepare: |p| prepare(p, Kind::Seal),
        },
        Case {
            id: "hpke.base.single.open.fresh-call.simd128",
            description: "fresh recipient/public/context preparation plus authenticated open; selected SIMD DH and all info/scratch in call",
            prepare: |p| prepare(p, Kind::Open),
        },
    ]
}

fn seed(p: &Params, i: usize, domain: u8, distinct: bool) -> [u8; 32] {
    let mut bytes = [0; 17];
    bytes[..8].copy_from_slice(&p.seed.to_le_bytes());
    bytes[8..16].copy_from_slice(&(if distinct { i as u64 } else { 0 }).to_le_bytes());
    bytes[16] = domain;
    cdk_rsx_crypto_hash::sha256(&bytes)
}
fn checksum(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0u64, |a, b| a.rotate_left(5) ^ u64::from(*b))
}
struct Record {
    expected_enc: [u8; 32],
    expected_shared: [u8; 32],
    expected_export: [u8; 32],
    plaintext: Vec<u8>,
    ciphertext: Vec<u8>,
    tag: [u8; 16],
    good: bool,
    output: Vec<u8>,
    output_enc: [u8; 32],
    output32: [u8; 32],
    output_tag: [u8; 16],
    error: Option<h::Error>,
}
struct Cohort {
    kind: Kind,
    raw: Vec<[u8; 32]>,
    public: Vec<[u8; 32]>,
    ikm: Vec<[u8; 32]>,
    enc: Vec<[u8; 32]>,
    records: Vec<Record>,
    senders: Vec<Result<h::Sender, h::Error>>,
    receivers: Vec<Result<h::Receiver, h::Error>>,
    shared: Vec<Result<h::SharedSecret, h::Error>>,
    ran: bool,
}
impl Drop for Cohort {
    fn drop(&mut self) {
        for raw in &mut self.raw {
            raw.zeroize();
        }
        for ikm in &mut self.ikm {
            ikm.zeroize();
        }
        for row in &mut self.records {
            row.expected_shared.zeroize();
            row.expected_export.zeroize();
            row.output32.zeroize();
        }
    }
}
fn prepare(p: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("HPKE fixture bounds: batch1..500, message<=1MiB, aggregate<=8MiB".into());
    }
    let info = h::PreparedBaseInfo::new(INFO).unwrap();
    let mut raw = Vec::with_capacity(p.batch);
    let mut public = Vec::with_capacity(p.batch);
    let mut ikm = Vec::with_capacity(p.batch);
    let mut enc = Vec::with_capacity(p.batch);
    let mut records = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let sk = seed(p, i, 21, p.distinct);
        let recipient = h::PreparedRecipient::from_secret_bytes(sk);
        let pk = *recipient.public_key();
        let seed = seed(p, i, 22, true);
        let (expected_enc, mut sender) = h::setup_sender_with_ikm(&pk, &info, &seed).unwrap();
        let shared = *recipient.decap(&expected_enc).unwrap().as_bytes();
        let plaintext: Vec<_> = (0..p.message_len)
            .map(|j| (j as u8).wrapping_add(if p.distinct { i as u8 } else { 0 }))
            .collect();
        let mut ciphertext = plaintext.clone();
        let tag = sender.seal_in_place(AAD, &mut ciphertext).unwrap();
        let mut exported = [0; 32];
        sender.exporter().export(&plaintext, &mut exported).unwrap();
        let good = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        raw.push(sk);
        public.push(if !good && matches!(kind, Kind::Encap | Kind::Sender) {
            [0; 32]
        } else {
            pk
        });
        enc.push(if !good && matches!(kind, Kind::Decap | Kind::Receiver) {
            [0; 32]
        } else {
            expected_enc
        });
        ikm.push(seed);
        records.push(Record {
            expected_enc,
            expected_shared: shared,
            expected_export: exported,
            plaintext,
            ciphertext,
            tag,
            good,
            output: vec![0; p.message_len],
            output_enc: [0; 32],
            output32: [0; 32],
            output_tag: [0; 16],
            error: None,
        });
    }
    Ok(Box::new(Cohort {
        kind,
        raw,
        public,
        ikm,
        enc,
        records,
        senders: Vec::new(),
        receivers: Vec::new(),
        shared: Vec::new(),
        ran: false,
    }))
}
impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.records.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        self.ran = true;
        let n = self.records.len();
        self.senders = Vec::new();
        self.receivers = Vec::new();
        self.shared = Vec::new();
        for row in &mut self.records {
            row.error = None;
        }
        // Each temporary is constructed, erased and dropped in this run. These
        // are not context objects cached by fixture setup or a prior update.
        let mut public = vec![[0; 32]; n];
        let mut dh = vec![[0; 32]; n];
        let mut valid = vec![false; n];
        let mut public_scratch: Vec<_> = (0..n).map(|_| s::PublicScratch::default()).collect();
        let mut agreement_scratch: Vec<_> = (0..s::agreement_scratch_len(n))
            .map(|_| s::AgreementScratch::default())
            .collect();
        let mut workspace = s::Workspace::new(
            &mut public,
            &mut dh,
            &mut valid,
            &mut public_scratch,
            &mut agreement_scratch,
        )
        .unwrap();
        if matches!(self.kind, Kind::Encap | Kind::Sender | Kind::Seal) {
            let mut ephemeral = vec![[0; 32]; n];
            let mut enc = vec![[0; 32]; n];
            if matches!(self.kind, Kind::Encap) {
                self.shared = (0..n).map(|_| Err(h::Error::Bounds)).collect();
                s::encap_with_ikm_batch(
                    black_box(&self.public),
                    black_box(&self.ikm),
                    &mut enc,
                    &mut self.shared,
                    &mut ephemeral,
                    &mut workspace,
                )
                .unwrap();
            } else {
                self.senders = (0..n).map(|_| Err(h::Error::Bounds)).collect();
                s::setup_senders_with_ikm_batch(
                    black_box(&self.public),
                    black_box(&self.ikm),
                    black_box(INFO),
                    &mut enc,
                    &mut self.senders,
                    &mut ephemeral,
                    &mut workspace,
                )
                .unwrap();
            }
            for (i, row) in self.records.iter_mut().enumerate() {
                row.output_enc = enc[i];
                if matches!(self.kind, Kind::Encap) {
                    match &self.shared[i] {
                        Ok(shared) => row.output32 = *shared.as_bytes(),
                        Err(error) => {
                            row.error = Some(*error);
                            row.output32 = [0; 32];
                            row.output_enc = [0; 32];
                        }
                    }
                } else if let Err(error) = &self.senders[i] {
                    row.error = Some(*error);
                    row.output_enc = [0; 32];
                }
            }
        } else if matches!(self.kind, Kind::Decap) {
            self.shared = (0..n).map(|_| Err(h::Error::Bounds)).collect();
            s::decap_batch(
                black_box(&self.raw),
                black_box(&self.enc),
                &mut self.shared,
                &mut workspace,
            )
            .unwrap();
            for (row, shared) in self.records.iter_mut().zip(&self.shared) {
                match shared {
                    Ok(shared) => row.output32 = *shared.as_bytes(),
                    Err(error) => {
                        row.error = Some(*error);
                        row.output32 = [0; 32];
                    }
                }
            }
        } else {
            self.receivers = (0..n).map(|_| Err(h::Error::Bounds)).collect();
            s::setup_receivers_batch(
                black_box(&self.raw),
                black_box(&self.enc),
                black_box(INFO),
                &mut self.receivers,
                &mut workspace,
            )
            .unwrap();
            for (row, receiver) in self.records.iter_mut().zip(&self.receivers) {
                if let Err(error) = receiver {
                    row.error = Some(*error);
                }
            }
        }
        for (i, row) in self.records.iter_mut().enumerate() {
            match self.kind {
                Kind::Seal => {
                    row.output.copy_from_slice(black_box(&row.plaintext));
                    row.output_tag = self.senders[i]
                        .as_mut()
                        .unwrap()
                        .seal_in_place(black_box(AAD), black_box(&mut row.output))
                        .unwrap();
                }
                Kind::Open => {
                    row.output.copy_from_slice(black_box(&row.ciphertext));
                    let mut tag = row.tag;
                    if !row.good {
                        tag[0] ^= 1;
                    }
                    row.error = self.receivers[i]
                        .as_mut()
                        .unwrap()
                        .open_in_place(black_box(AAD), black_box(&mut row.output), black_box(&tag))
                        .err();
                }
                _ => (),
            }
        }
        black_box(&self.senders);
        black_box(&self.receivers);
        black_box(&self.shared);
        self.records.iter().fold(0u64, |sum, row| {
            let bytes = match self.kind {
                Kind::Encap => {
                    checksum(black_box(&row.output32)) ^ checksum(black_box(&row.output_enc))
                }
                Kind::Decap => checksum(black_box(&row.output32)),
                Kind::Sender => checksum(black_box(&row.output_enc)),
                Kind::Receiver => 0,
                Kind::Seal => {
                    checksum(black_box(&row.output))
                        ^ checksum(black_box(&row.output_tag))
                        ^ checksum(black_box(&row.output_enc))
                }
                Kind::Open => checksum(black_box(&row.output)),
            };
            sum.rotate_left(7) ^ bytes ^ u64::from(row.error.is_none())
        })
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("HPKE SIMD cohort has not run".into());
        }
        for (i, row) in self.records.iter().enumerate() {
            if !row.good
                && matches!(
                    self.kind,
                    Kind::Encap | Kind::Decap | Kind::Sender | Kind::Receiver
                )
            {
                if row.error == Some(h::Error::NonContributory) {
                    continue;
                }
                return Err(format!("HPKE SIMD record {i} did not reject zero DH"));
            }
            let okay = match self.kind {
                Kind::Encap => {
                    row.error.is_none()
                        && row.output_enc == row.expected_enc
                        && row.output32 == row.expected_shared
                }
                Kind::Decap => row.error.is_none() && row.output32 == row.expected_shared,
                Kind::Sender | Kind::Receiver => {
                    let exporter = if matches!(self.kind, Kind::Sender) {
                        self.senders[i].as_ref().unwrap().exporter()
                    } else {
                        self.receivers[i].as_ref().unwrap().exporter()
                    };
                    let mut actual = [0; 32];
                    exporter.export(&row.plaintext, &mut actual).unwrap();
                    actual == row.expected_export
                        && row.error.is_none()
                        && (!matches!(self.kind, Kind::Sender)
                            || row.output_enc == row.expected_enc)
                }
                Kind::Seal => {
                    row.error.is_none()
                        && row.output == row.ciphertext
                        && row.output_tag == row.tag
                        && row.output_enc == row.expected_enc
                        && self.senders[i].as_ref().unwrap().sequence() == 1
                }
                Kind::Open if row.good => {
                    row.error.is_none()
                        && row.output == row.plaintext
                        && self.receivers[i].as_ref().unwrap().sequence() == 1
                }
                Kind::Open => {
                    row.error == Some(h::Error::Authentication)
                        && row.output.iter().all(|b| *b == 0)
                        && self.receivers[i].as_ref().unwrap().sequence() == 0
                }
            };
            if !okay {
                return Err(format!(
                    "HPKE SIMD record {i} differs from complete scalar fixture"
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
    fn every_fresh_rfc_composition_checks_every_record_including_tails_and_failures() {
        for batch in [1, 5, 100, 500] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                for distinct in [false, true] {
                    let p = Params {
                        message_len: 65,
                        batch,
                        seed: 91,
                        pattern,
                        distinct,
                    };
                    for case in cases() {
                        let mut operation = (case.prepare)(&p).unwrap();
                        assert_eq!(operation.operations_per_run(), batch);
                        assert!(operation.check().is_err());
                        let first = operation.run(0);
                        operation.check().unwrap();
                        assert_eq!(first, operation.run(1), "{}", case.id);
                        operation.check().unwrap();
                    }
                }
            }
        }
    }
}
