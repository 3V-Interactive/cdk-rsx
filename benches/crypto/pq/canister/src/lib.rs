//! All inputs arrive on every call. No retained keys, verdicts or proof state.
pub mod root;
#[cfg(feature = "scratch-bench")]
mod scratch;

use cdk_rsx::wire::{Limits, bytes::ByteBuf};
use cdk_rsx_crypto_lean_sphincs as lean;
use cdk_rsx_crypto_lean_xmss as xmss;
use cdk_rsx_crypto_mldsa as ml;
use cdk_rsx_crypto_slhdsa as slh;
use fips205::{
    slh_dsa_shake_128s as reference,
    traits::{SerDes, Verifier},
};

const MAX: usize = 500;
const M: usize = lean::MESSAGE_SIZE;
const ML: usize = ml::PUBLIC_KEY_BYTES + M + ml::SIGNATURE_BYTES;
const LEAN: usize = lean::PUBLIC_KEY_SIZE + M + lean::SIGNATURE_SIZE;
const SLH: usize = slh::PUBLIC_KEY_BYTES + M + slh::SIGNATURE_BYTES;
const XMSS: usize = xmss::PUBLIC_KEY_BYTES + M + xmss::SIGNATURE_BYTES;
const _: () = assert!(M == xmss::MESSAGE_BYTES);
const RESPONSE: Limits = Limits {
    bytes: 4096,
    allocation: 131072,
    nodes: 256,
    depth: 8,
};

#[cdk_rsx::dto]
pub struct Report {
    pub admitted: bool,
    pub checked: u16,
    pub prepared_keys: u16,
    pub body_instructions: u64,
    pub verdicts: ByteBuf,
}

#[cdk_rsx::update]
fn noop() {}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS, response_limits = RESPONSE)]
fn fresh_verify_pq(scheme: u8, backend: u8, records: ByteBuf) -> Report {
    #[cfg(feature = "scratch-bench")]
    if let Some(result) = scratch::typed(scheme, backend, &records) {
        return result;
    }
    check(scheme, backend, &records)
}

fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

fn rejected() -> Report {
    Report {
        admitted: false,
        checked: 0,
        prepared_keys: 0,
        body_instructions: 0,
        verdicts: Vec::new().into(),
    }
}

/// The native allocation probe exercises the same body as the update.
pub fn check(scheme: u8, backend: u8, records: &[u8]) -> Report {
    let mut report = rejected();
    let stride = match (scheme, backend) {
        (0, 0..=3) => ML,
        (1, 0..=2) => LEAN,
        (2, 0..=2) => SLH,
        (3, 0..=2) => XMSS,
        _ => return report,
    };
    let count = records.len() / stride;
    if !(1..=MAX).contains(&count) || records.len() != count * stride {
        return report;
    }
    let start = instructions();
    let mut verdicts = vec![0; count];
    if scheme == 0 && backend >= 2 {
        report.prepared_keys = prepared(records, &mut verdicts, backend == 3);
    } else if scheme == 3 {
        verify_xmss(records, &mut verdicts, backend);
    } else {
        for (row, result) in records.chunks_exact(stride).zip(&mut verdicts) {
            *result = u8::from(match scheme {
                0 => {
                    let (key, tail) = row.split_at(ml::PUBLIC_KEY_BYTES);
                    let (message, sig) = tail.split_at(M);
                    let pk = ml::PublicKey::from_bytes(key).expect("fixed-width public key");
                    if backend == 0 {
                        pk.verify(message, b"", sig)
                    } else {
                        pk.verify_streaming(message, b"", sig)
                    }
                }
                1 => {
                    let (pk, tail) = row.split_at(lean::PUBLIC_KEY_SIZE);
                    let (message, sig) = tail.split_at(M);
                    match backend {
                        0 => lean::verify_bytes(pk, message, sig),
                        1 => lean::verify_bytes_fixed(pk, message, sig),
                        _ => lean::verify_bytes_paired(pk, message, sig),
                    }
                }
                _ => verify_slh(row, backend),
            });
        }
    }
    report.body_instructions = instructions() - start;
    report.checked = count as u16;
    report.verdicts = verdicts.into();
    report.admitted = true;
    report
}

// Backend 2 advances two different signatures in lockstep. The last
// unpaired signature still checks every chain and the entire path.
fn verify_xmss(records: &[u8], verdicts: &mut [u8], backend: u8) {
    let rows = records.as_chunks::<XMSS>().0;
    let paired = if backend == 2 { rows.len() / 2 * 2 } else { 0 };
    for (inputs, output) in rows[..paired]
        .as_chunks::<2>()
        .0
        .iter()
        .zip(verdicts[..paired].as_chunks_mut::<2>().0)
    {
        let pk = inputs.each_ref().map(|r| &r[..xmss::PUBLIC_KEY_BYTES]);
        let msg = inputs
            .each_ref()
            .map(|r| &r[xmss::PUBLIC_KEY_BYTES..xmss::PUBLIC_KEY_BYTES + M]);
        let sig = inputs.each_ref().map(|r| &r[xmss::PUBLIC_KEY_BYTES + M..]);
        *output = xmss::verify_bytes_x2(pk, msg, sig).map(u8::from);
    }
    for (record, output) in rows[paired..].iter().zip(&mut verdicts[paired..]) {
        let (key, tail) = record.split_at(xmss::PUBLIC_KEY_BYTES);
        let (message, sig) = tail.split_at(M);
        *output = u8::from(if backend == 0 {
            xmss::verify_bytes(key, message, sig)
        } else {
            xmss::verify_bytes_paired(key, message, sig)
        });
    }
}

// Group by the entire encoded public key, then return one decision in each
// original position. Sort, imports, matrix expansion and scratch count here.
// Only one prepared matrix is live regardless of the number of keys.
fn prepared(records: &[u8], verdicts: &mut [u8], paired: bool) -> u16 {
    let (rows, _) = records.as_chunks::<ML>();
    let mut order = [0u16; MAX];
    let order = &mut order[..rows.len()];
    for (i, slot) in order.iter_mut().enumerate() {
        *slot = i as u16;
    }
    let key = |i: u16| &rows[i as usize][..ml::PUBLIC_KEY_BYTES];
    order.sort_unstable_by(|a, b| key(*a).cmp(key(*b)));
    let mut scratch = ml::VerificationScratch::default();
    let mut prepared = 0;
    for group in order.chunk_by(|a, b| key(*a) == key(*b)) {
        let public = ml::PublicKey::from_bytes(key(group[0])).expect("fixed-width public key");
        let pk = if paired {
            public.prepare_paired()
        } else {
            public.prepare()
        };
        prepared += 1;
        for &idx in group {
            let i = idx as usize;
            let (message, sig) = rows[i][ml::PUBLIC_KEY_BYTES..].split_at(M);
            verdicts[i] = u8::from(pk.verify_with_scratch(message, b"", sig, &mut scratch));
        }
    }
    prepared
}

fn verify_slh(row: &[u8], backend: u8) -> bool {
    let (key, tail) = row.split_at(slh::PUBLIC_KEY_BYTES);
    let (message, sig) = tail.split_at(M);
    match backend {
        0 => reference::PublicKey::try_from_bytes(key.try_into().unwrap())
            .is_ok_and(|pk| pk.verify(message, sig.try_into().unwrap(), b"")),
        1 => slh::PublicKey::from_bytes(key)
            .unwrap()
            .verify(message, b"", sig),
        _ => slh::PublicKey::from_bytes(key)
            .unwrap()
            .verify_paired(message, b"", sig),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::wire::{LARGE_PAYLOAD_LIMITS as REQUEST, decode, encode};

    #[test]
    fn exact_record_and_wire_admission() {
        for (scheme, stride) in [ML, LEAN, SLH, XMSS].into_iter().enumerate() {
            for length in [0, stride - 1, stride + 1, 501 * stride] {
                assert!(!check(scheme as u8, 0, &vec![0; length]).admitted);
            }
            let n = MAX.min((REQUEST.bytes - 8) / stride);
            let records = ByteBuf::from(vec![255; n * stride]);
            let packet = encode(&(scheme as u8, 0u8, records), REQUEST).unwrap();
            let (_, _, records): (u8, u8, ByteBuf) = decode(&packet, REQUEST).unwrap();
            assert_eq!(records.len(), n * stride);
        }
        assert!(!check(4, 0, &[0; XMSS]).admitted);
        assert!(!check(3, 3, &[0; XMSS]).admitted);
        assert!(!check(1, 3, &[0; LEAN]).admitted);
        let report = Report {
            admitted: true,
            checked: MAX as u16,
            prepared_keys: MAX as u16,
            body_instructions: u64::MAX,
            verdicts: vec![1; MAX].into(),
        };
        let encoded = encode(&report, RESPONSE).unwrap();
        assert_eq!(
            decode::<Report>(&encoded, RESPONSE).unwrap().verdicts.len(),
            MAX
        );
    }

    #[test]
    fn xmss_independent_lanes_and_odd_tail() {
        let kat = include_bytes!(
            "../../../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat"
        );
        let mut records = kat.repeat(5);
        records[XMSS - 1] ^= 1;
        records[4 * XMSS - 1] ^= 1;
        for backend in 0..=2 {
            let report = check(3, backend, &records);
            assert_eq!(report.checked, 5);
            assert_eq!(&report.verdicts[..], &[0, 1, 1, 0, 1]);
            assert_eq!(report.prepared_keys, 0);
        }
    }

    #[test]
    fn prepared_reorders_keys_but_preserves_every_decision() {
        let keys = [0, 1].map(|i| ml::keygen_from_seed(&[i; 32]));
        let mut records = Vec::new();
        for i in 0..5u8 {
            let pair = &keys[(i % 2) as usize];
            let message = [i; M];
            let mut sig = pair.secret.sign_deterministic(&message, b"").unwrap();
            if i == 2 {
                sig[0] ^= 1;
            }
            records.extend_from_slice(pair.public.as_bytes());
            records.extend_from_slice(&message);
            records.extend_from_slice(&sig);
        }
        for backend in 0..=3 {
            let report = check(0, backend, &records);
            assert_eq!(report.checked, 5);
            assert_eq!(report.prepared_keys, if backend >= 2 { 2 } else { 0 });
            assert_eq!(&report.verdicts[..], &[1, 1, 0, 1, 1]);
        }
    }
}
