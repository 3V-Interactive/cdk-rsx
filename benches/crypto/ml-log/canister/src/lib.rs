//! Local, fresh-install ML-DSA update benchmark. All input is synthetic.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]

use cdk_rsx::{
    tripwire::{self, Source},
    wire::{self, DEFAULT_LIMITS as LIMITS, bytes::ByteBuf},
};
use cdk_rsx_crypto_hash::blake3;
use cdk_rsx_platform::scratch::Workspace;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

mod history;
pub mod root;

pub const MAX: usize = 85;
pub const ENVELOPE: usize = 350;
pub const CONTEXT: &[u8] = b"ml-log-v1";
const FRAME: usize = 256 * 1024;
type Key = [u8; ml::PUBLIC_KEY_BYTES];
type Envelope = [u8; ENVELOPE];
type Digest = [u8; 32];

#[derive(Serialize, Deserialize)]
pub struct Action {
    pub side: bool,
    pub price: u32,
    pub quantity: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Intent {
    pub deployment: Digest,
    pub account: Digest,
    pub nonce: u32,
    pub deadline: u64,
    pub actions: [Action; 4],
}

#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub key: u8,
    pub envelope_hash: Digest,
    pub intent: Intent,
}

#[derive(Default)]
struct State {
    keys: Vec<u8>,
    reuse: bool,
    end: u64,
    last_len: usize,
    last_hash: Digest,
}

#[cdk_rsx::service(view = View)]
pub(crate) struct Log {
    state: RefCell<State>,
}

#[cdk_rsx::update]
fn configure(keys: ByteBuf, reuse: bool) {
    root::with(|app| {
        let log = app.log();
        let mut s = log.service.state.borrow_mut();
        let (table, extra) = keys.as_chunks::<{ ml::PUBLIC_KEY_BYTES }>();
        assert!(s.keys.is_empty() && (1..=MAX).contains(&table.len()) && extra.is_empty());
        s.keys = keys.into_vec();
        s.reuse = reuse;
        Ok(())
    })
}

#[derive(Default)]
#[cdk_rsx::dto]
pub struct Report {
    pub status: u8,
    pub pairs: u32,
    pub prepared: u32,
    pub checked: u32,
    pub raw: u32,
    pub stored: u32,
    pub end: u64,
    // Address and live byte length of each buffer, recorded before drop.
    pub frame: (u32, u32),
    pub envelopes: (u32, u32),
    pub signatures: (u32, u32),
    pub verifier: (u32, u32),
    pub entries: (u32, u32),
    pub wire: (u32, u32),
    pub block: (u32, u32),
    pub copy: u64,
    pub decode: u64,
    pub open: u64,
    pub verify: u64,
    pub verify_exit: u64,
    pub encode: u64,
    pub compress: u64,
    pub append: u64,
    pub output_exit: u64,
    pub input_exit: u64,
}

fn span<T>(slice: &[T]) -> (u32, u32) {
    (slice.as_ptr().addr() as u32, size_of_val(slice) as u32)
}

fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    return cdk_rsx::api::performance_counter(0);
    #[cfg(not(target_family = "wasm"))]
    0
}

thread_local! {
    static INPUT: Workspace = const { Workspace::new(FRAME) };
    static VERIFY: Workspace = const { Workspace::new(ml::WORKSPACE_BYTES) };
}

const REQUEST: wire::Limits = wire::Limits {
    bytes: FRAME,
    ..LIMITS
};

// Generated, owned reference method. Its first reading includes entry, both
// copies and argument decoding. The controlled twin splits this interval.
#[cdk_rsx::update(request_limits = REQUEST)]
fn owned(envelopes: ByteBuf, signatures: ByteBuf) -> Report {
    let report = Report {
        decode: counter(),
        ..Report::default()
    };
    consume_owned(envelopes, signatures, report)
}

fn consume_owned(envelopes: ByteBuf, signatures: ByteBuf, mut r: Report) -> Report {
    apply(&envelopes, &signatures, &mut r);
    let start = counter();
    drop((envelopes, signatures));
    r.input_exit += counter() - start;
    r
}

// Both controls use the generated method's exact bounded Wire bytes.
// Tripwire supplies only the synchronous IC argument source.
struct Request<'a>(&'a dyn Source);
impl Request<'_> {
    #[cfg(target_family = "wasm")]
    fn with_current<R>(
        max: usize,
        f: impl for<'a> FnOnce(Request<'a>) -> R,
    ) -> Result<R, tripwire::Error> {
        tripwire::with_current(max, |source| Ok(f(Request(source))))
    }
}

#[cdk_rsx::update(tripwire, max_arg_bytes = FRAME)]
fn copied(_request: Request<'_>) -> Vec<u8> {
    let mut r = Report::default();
    let start = counter();
    let bytes = cdk_rsx::api::msg_arg_data();
    let copied = counter();
    r.copy = copied - start;
    r.frame = span(&bytes);
    let (a, b): (ByteBuf, ByteBuf) = wire::decode(&bytes, REQUEST).unwrap();
    r.decode = counter() - copied;
    let start = counter();
    drop(bytes);
    r.input_exit = counter() - start;
    wire::encode(&consume_owned(a, b, r), LIMITS).unwrap()
}

#[cdk_rsx::update(tripwire, max_arg_bytes = FRAME)]
fn scoped(request: Request<'_>) -> Vec<u8> {
    let mut r = Report::default();
    let start = counter();
    let exit = INPUT.with(|w| {
        w.with_bytes(request.0.len(), |buf| {
            request.0.copy_range(0, buf).unwrap();
            let copied = counter();
            r.copy = copied - start;
            r.frame = span(buf);
            let (a, b): (&[u8], &[u8]) = wire::decode(buf, REQUEST).unwrap();
            r.decode = counter() - copied;
            apply(a, b, &mut r);
            counter()
        })
        .unwrap()
    });
    r.input_exit = counter() - exit;
    wire::encode(&r, LIMITS).unwrap()
}

fn apply(a: &[u8], b: &[u8], r: &mut Report) {
    r.envelopes = span(a);
    r.signatures = span(b);
    root::with(|app| {
        let log = app.log();
        let mut s = log.service.state.borrow_mut();
        let keys = s.keys.as_chunks::<{ ml::PUBLIC_KEY_BYTES }>().0;
        let (packets, rest) = a.as_chunks::<ENVELOPE>();
        let (sigs, tail) = b.as_chunks::<{ ml::SIGNATURE_BYTES }>();
        if !rest.is_empty()
            || !tail.is_empty()
            || packets.len() != sigs.len()
            || !(1..=MAX).contains(&packets.len())
        {
            r.status = 1;
        } else {
            let start = counter();
            let entries = open(keys, packets);
            r.open = counter() - start;
            if let Some(rows) = entries {
                r.entries = span(&rows);
                if verify(keys, &rows, sigs, r) {
                    history::record(&mut s, &rows, r);
                } else {
                    r.status = 3;
                }
            } else {
                r.status = 2;
            }
        }
        r.end = s.end;
        Ok(())
    })
}

// Clear synthetic envelope: slot, one-byte Wire intent length, intent,
// deterministic padding. The signature covers all 350 bytes via BLAKE3.
fn open(keys: &[Key], packets: &[Envelope]) -> Option<Vec<Entry>> {
    let mut next = [0; MAX];
    let mut rows = Vec::with_capacity(packets.len());
    for bytes in packets {
        let key = bytes[0];
        let index = usize::from(key);
        let intent: Intent = wire::decode(&bytes[2..2 + bytes[1] as usize], LIMITS).ok()?;
        if index >= keys.len()
            || intent.deployment != [41; 32]
            || intent.account != [key; 32]
            || intent.nonce != next[index]
        {
            return None;
        }
        next[index] += 4;
        rows.push(Entry {
            key,
            envelope_hash: *blake3::hash(bytes).as_bytes(),
            intent,
        });
    }
    Some(rows)
}

fn verify(keys: &[Key], rows: &[Entry], sigs: &[ml::Signature], r: &mut Report) -> bool {
    let start = counter();
    let mut indices = [0usize; MAX];
    let order = &mut indices[..rows.len()];
    for (i, slot) in order.iter_mut().enumerate() {
        *slot = i;
    }
    order.sort_unstable_by_key(|&i| rows[i].key);
    let pk = |i: usize| &keys[usize::from(rows[i].key)];
    let (accepted, exit) = VERIFY.with(|w| {
        w.with_bytes(ml::WORKSPACE_BYTES, |scratch| {
            r.verifier = span(scratch);
            let accepted = ml::with_workspace(scratch, |work| {
                let mut singleton = None;
                let mut valid = true;
                for group in order.chunk_by(|&a, &b| rows[a].key == rows[b].key) {
                    if let [i] = *group {
                        let Some(j) = singleton.take() else {
                            singleton = Some(i);
                            continue;
                        };
                        let lanes = [j, i];
                        let ok = work.verify_pair_bytes(
                            lanes.map(pk),
                            lanes.map(|k| rows[k].envelope_hash.as_slice()),
                            [CONTEXT; 2],
                            lanes.map(|k| sigs[k].as_slice()),
                        );
                        valid &= ok == [true, true];
                        r.pairs += 1;
                        r.checked += 2;
                    } else {
                        work.prepare_paired_bytes(pk(group[0]));
                        r.prepared += 1;
                        for &i in group {
                            valid &= work.verify(&rows[i].envelope_hash, CONTEXT, &sigs[i]);
                            r.checked += 1;
                        }
                    }
                }
                if let Some(i) = singleton {
                    work.prepare_paired_bytes(pk(i));
                    valid &= work.verify(&rows[i].envelope_hash, CONTEXT, &sigs[i]);
                    r.prepared += 1;
                    r.checked += 1;
                }
                valid
            })
            .unwrap();
            (accepted, counter())
        })
        .unwrap()
    });
    r.verify = exit - start;
    r.verify_exit = counter() - exit;
    accepted
}

#[cdk_rsx::query]
fn replay() -> (u64, u32, Digest, Digest) {
    root::read(|app| Ok(history::replay(&app.log().service.state.borrow())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(i: u8) -> Entry {
        Entry {
            key: i,
            envelope_hash: [i; 32],
            intent: Intent {
                deployment: [41; 32],
                account: [i; 32],
                nonce: 0,
                deadline: u64::MAX,
                actions: std::array::from_fn(|_| Action {
                    side: true,
                    price: u32::MAX,
                    quantity: u32::MAX,
                }),
            },
        }
    }

    #[test]
    fn wire_shapes_borrow_and_consume_the_whole_frame() {
        let input = (
            ByteBuf::from(vec![1; MAX * ENVELOPE]),
            ByteBuf::from(vec![2; MAX * ml::SIGNATURE_BYTES]),
        );
        let mut bytes = wire::encode(&input, REQUEST).unwrap();
        let (a, b): (&[u8], &[u8]) = wire::decode(&bytes, REQUEST).unwrap();
        assert_eq!((a, b), (input.0.as_ref(), input.1.as_ref()));
        assert!(
            bytes.as_ptr_range().contains(&a.as_ptr())
                && bytes.as_ptr_range().contains(&b.as_ptr())
        );
        bytes.push(0);
        assert!(wire::decode::<(&[u8], &[u8])>(&bytes, REQUEST).is_err());
    }

    #[test]
    fn verify_both_lanes_tail_and_recover() {
        let pairs = [0, 1, 2].map(|i| ml::keygen_from_seed(&[i; 32]));
        let rows = [0, 1, 2].map(entry);
        let keys = pairs.each_ref().map(|k| *k.public.as_bytes());
        let mut sigs = [0, 1, 2].map(|i| {
            pairs[i]
                .secret
                .sign_deterministic(&rows[i].envelope_hash, CONTEXT)
                .unwrap()
        });
        for i in 0..3 {
            sigs[i][0] ^= 1;
            assert!(!verify(&keys, &rows, &sigs, &mut Report::default()));
            sigs[i][0] ^= 1;
            let mut r = Report::default();
            assert!(verify(&keys, &rows, &sigs, &mut r));
            assert_eq!((r.pairs, r.prepared, r.checked), (1, 1, 3));
        }
    }

    #[test]
    fn same_log_after_long_short_and_bad_blocks() {
        let mut rows: Vec<_> = (0..MAX as u8).map(entry).collect();
        for row in &mut rows {
            row.intent.nonce = u32::MAX;
        }
        for n in [MAX, 1, 32] {
            let mut a = State::default();
            let mut b = State {
                reuse: true,
                ..Default::default()
            };
            for s in [&mut a, &mut b] {
                history::record(s, &rows[..n], &mut Report::default());
            }
            assert_eq!((a.end, a.last_hash), (b.end, b.last_hash));
            let raw = wire::encode(&rows[..n], LIMITS).unwrap();
            let mut block = vec![0; history::capacity(raw.len())];
            let len = history::pack(&raw, &mut block);
            block.truncate(len);
            assert_eq!(
                history::unpack(&block, a.last_hash),
                Some((n as u32, *blake3::hash(&raw).as_bytes()))
            );
            block[8] ^= 1;
            assert!(history::unpack(&block, a.last_hash).is_none());
            block[8] ^= 1;
            for size in [0, 7, len - 1] {
                let b = &block[..size];
                assert!(history::unpack(b, *blake3::hash(b).as_bytes()).is_none());
            }
            block[..4].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(history::unpack(&block, *blake3::hash(&block).as_bytes()).is_none());
        }
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod allocations;
