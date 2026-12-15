//! Identical bounded Wire requests, with separately selected memory policies.
//! This feature belongs to the local benchmark only.
// Native descriptor generation omits the endpoint bodies.
#![cfg_attr(
    not(any(test, target_family = "wasm")),
    allow(dead_code, unused_imports)
)]
use super::*;
use cdk_rsx::{
    tripwire::{self, Source},
    wire::{self, LARGE_PAYLOAD_LIMITS as REQUEST},
};
use cdk_rsx_platform::scratch::Workspace;
use std::cell::{Cell, RefCell};

const PAGE: usize = 65536;
const CAP: usize = REQUEST.bytes + ml::WORKSPACE_BYTES;
const _: () = assert!(lean::WORKSPACE_BYTES <= ml::WORKSPACE_BYTES);

#[derive(Clone, Copy)]
struct Config {
    mode: u8,
    scheme: u8,
    history: bool,
}

#[repr(C, align(4096))]
struct History([u8; 4096]);

thread_local! {
    static CONFIG: Cell<Option<Config>> = const { Cell::new(None) };
    static HISTORY: RefCell<History> = const { RefCell::new(History([0; 4096])) };
    static STATS: Cell<(u64, u64, u64)> = const { Cell::new((0,0,0)) };
    static CLEAN: Workspace = const { Workspace::new(CAP) };
    static REUSE: RefCell<LabBuffer> = const { RefCell::new(LabBuffer(Vec::new(),0)) };
}

/// Fresh installation per setting. The mode cannot be changed under a live buffer.
/// 0 ordinary, 1 verifier cleanup, 2 combined reuse, 3 combined cleanup, 4 input cleanup.
/// ML-only controls 5 and 6 keep combined cleanup and the exact same request
/// while forcing one preparation per key or streaming pairs for every row.
#[cfg_attr(not(test), cdk_rsx::update)]
fn configure_scratch(mode: u8, scheme: u8, history: bool) {
    // XMSS x2 already verifies from borrowed records using only the stack.
    // Its only scratch grant is the Wire packet itself.
    assert!(matches!(
        (scheme, mode),
        (0, 0..=6) | (1, 0..=4) | (3, 0 | 2 | 3)
    ));
    assert!(CONFIG.get().is_none());
    CONFIG.set(Some(Config {
        mode,
        scheme,
        history,
    }));
}

#[cdk_rsx::dto]
pub struct Diagnostics {
    pub granted: u64,
    pub cleared: u64,
    pub exit_instructions: u64,
    pub history: ByteBuf,
}

#[cdk_rsx::query]
fn scratch_stats() -> Diagnostics {
    let (granted, cleared, exit_instructions) = STATS.get();
    Diagnostics {
        granted,
        cleared,
        exit_instructions,
        history: HISTORY.with_borrow(|h| h.0.to_vec().into()),
    }
}

fn record(config: Config, records: &[u8], result: Report) -> Report {
    if config.history && result.admitted {
        HISTORY.with_borrow_mut(|page| {
            let count = u64::from_le_bytes(page.0[..8].try_into().unwrap()) + 1;
            page.0[..8].copy_from_slice(&count.to_le_bytes());
            page.0[8..40].copy_from_slice(&records[..32]);
            page.0[40..].fill(count as u8);
        });
    }
    result
}

// Lab-only control. Match the platform's allocation layout and initial zero
// frontier. Previously exposed bytes remain initialized but arbitrarily dirty.
#[repr(C, align(65536))]
struct Page([u8; PAGE]);
struct LabBuffer(Vec<Page>, usize);
impl LabBuffer {
    fn lend<R>(&mut self, len: usize, f: impl FnOnce(&mut [u8]) -> R) -> R {
        assert!(len <= CAP);
        if self.0.capacity() == 0 {
            self.0.reserve_exact(CAP.div_ceil(PAGE));
        }
        let base = self.0.as_mut_ptr().cast::<u8>();
        // SAFETY: single aligned allocation for at least CAP bytes, never
        // resized. Initialize the new tail before lending the exclusive slice.
        let bytes = unsafe {
            if len > self.1 {
                base.add(self.1).write_bytes(0, len - self.1);
                self.1 = len;
            }
            std::slice::from_raw_parts_mut(base, len)
        };
        f(bytes)
    }
}

fn lend(len: usize, clear: bool, f: impl FnOnce(&mut [u8]) -> Report) -> Report {
    let body = |bytes: &mut [u8]| (f(bytes), instructions());
    let (report, end) = if clear {
        CLEAN.with(|workspace| workspace.with_bytes(len, body).expect("bounded workspace"))
    } else {
        REUSE.with_borrow_mut(|storage| storage.lend(len, body))
    };
    STATS.set((
        len as u64,
        if clear { len as u64 } else { 0 },
        instructions() - end,
    ));
    report
}

fn size(config: Config) -> usize {
    match (config.mode, config.scheme) {
        (4, _) | (_, 3) => 0,
        (_, 0) => ml::WORKSPACE_BYTES,
        _ => lean::WORKSPACE_BYTES,
    }
}

pub(super) fn typed(scheme: u8, backend: u8, records: &[u8]) -> Option<Report> {
    let config = CONFIG.get()?;
    assert_eq!(config.scheme, scheme);
    let result = match config.mode {
        0 => check(scheme, backend, records),
        1 => lend(size(config), true, |work| {
            verify(scheme, backend, records, work, config.mode)
        }),
        _ => panic!("use the scoped endpoint"),
    };
    Some(record(config, records, result))
}

// Reuse the SDK's bounded synchronous argument source. The payload is the
// ordinary Wire tuple for fresh_verify_pq. No alternate record format or
// private system API is required, and no borrowed record escapes the call.
struct WireRequest<'a>(&'a dyn Source);
impl WireRequest<'_> {
    #[cfg(target_family = "wasm")]
    fn with_current<R>(
        max: usize,
        f: impl for<'a> FnOnce(WireRequest<'a>) -> R,
    ) -> Result<R, tripwire::Error> {
        tripwire::with_current(max, |source| Ok(f(WireRequest(source))))
    }
}

#[cfg_attr(not(test), cdk_rsx::update(tripwire, max_arg_bytes = REQUEST.bytes))]
fn scoped_verify_pq(request: WireRequest<'_>) -> Vec<u8> {
    let config = CONFIG.get().expect("configure first");
    assert!(config.mode >= 2);
    let work_len = size(config);
    let result = lend(work_len + request.0.len(), config.mode != 2, |storage| {
        let (work, packet) = storage.split_at_mut(work_len);
        request.0.copy_range(0, packet).expect("complete request");
        let (scheme, backend, records): (u8, u8, &[u8]) =
            wire::decode(packet, REQUEST).expect("bounded Wire request");
        assert_eq!(scheme, config.scheme);
        let result = if config.mode == 4 {
            check(scheme, backend, records)
        } else {
            verify(scheme, backend, records, work, config.mode)
        };
        record(config, records, result)
    });
    wire::encode(&result, RESPONSE).expect("bounded Wire reply")
}

fn verify(scheme: u8, backend: u8, records: &[u8], work: &mut [u8], mode: u8) -> Report {
    if (scheme, backend) == (3, 2) {
        return check(scheme, backend, records);
    }
    let stride = match (scheme, backend) {
        (0, 3) => ML,
        (1, 2) => LEAN,
        _ => return rejected(),
    };
    let n = records.len() / stride;
    if !(1..=MAX).contains(&n) || n * stride != records.len() {
        return rejected();
    }
    let start = instructions();
    let mut verdicts = vec![0; n];
    let prepared_keys = if scheme == 0 {
        let rows = records.as_chunks::<ML>().0;
        let mut order = [0u16; MAX];
        let order = &mut order[..n];
        for (i, slot) in order.iter_mut().enumerate() {
            *slot = i as u16;
        }
        let key = |i: u16| &rows[i as usize][..ml::PUBLIC_KEY_BYTES];
        order.sort_unstable_by(|a, b| key(*a).cmp(key(*b)));
        ml::with_workspace(work, |workspace| {
            let mut keys = 0;
            let mut groups = order.chunk_by(|a, b| key(*a) == key(*b)).peekable();
            let pair = |workspace: &mut ml::Workspace<'_>,
                        indices: [u16; 2],
                        verdicts: &mut [u8]| {
                let tails = indices.map(|i| rows[i as usize][ml::PUBLIC_KEY_BYTES..].split_at(M));
                let decisions = workspace.verify_pair_bytes(
                    indices.map(|i| key(i).try_into().expect("exact key")),
                    tails.map(|(message, _)| message),
                    [b""; 2],
                    tails.map(|(_, signature)| signature),
                );
                for (i, decision) in indices.into_iter().zip(decisions) {
                    verdicts[i as usize] = u8::from(decision);
                }
            };
            if mode == 6 {
                // Charge the same sort, group count and scatter as the other
                // policies. Deliberately forgo reuse even on repeated keys.
                let groups = groups.count();
                let (pairs, tail) = order.as_chunks::<2>();
                for indices in pairs {
                    pair(workspace, *indices, &mut verdicts);
                }
                if let [i] = tail {
                    let (msg, sig) = rows[*i as usize][ml::PUBLIC_KEY_BYTES..].split_at(M);
                    workspace.prepare_paired_bytes(key(*i).try_into().unwrap());
                    verdicts[*i as usize] = u8::from(workspace.verify(msg, b"", sig));
                }
                return groups as u16;
            }
            while let Some(group) = groups.next() {
                if mode != 5
                    && let [first] = group
                    && let Some(second) = groups.next_if(|next| next.len() == 1)
                {
                    pair(workspace, [*first, second[0]], &mut verdicts);
                    // Count input groups even if one lane rejects early.
                    keys += 2;
                    continue;
                }
                workspace.prepare_paired_bytes(key(group[0]).try_into().expect("exact key"));
                keys += 1;
                for &idx in group {
                    let i = idx as usize;
                    let (msg, sig) = rows[i][ml::PUBLIC_KEY_BYTES..].split_at(M);
                    verdicts[i] = u8::from(workspace.verify(msg, b"", sig));
                }
            }
            keys
        })
        .expect("aligned ML workspace")
    } else {
        lean::with_workspace(work, |workspace| {
            for (row, verdict) in records.chunks_exact(LEAN).zip(&mut verdicts) {
                let (pk, tail) = row.split_at(lean::PUBLIC_KEY_SIZE);
                let (msg, sig) = tail.split_at(M);
                *verdict = u8::from(workspace.verify_bytes_paired(pk, msg, sig));
            }
        })
        .expect("lean workspace");
        0
    };
    Report {
        admitted: true,
        checked: n as u16,
        prepared_keys,
        body_instructions: instructions() - start,
        verdicts: verdicts.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_key_groups_preserve_order_across_pairs_reuse_and_odd_tails() {
        let mut keys = (0..7)
            .map(|i| ml::keygen_from_seed(&[i; 32]))
            .collect::<Vec<_>>();
        keys.sort_by_key(|pair| *pair.public.as_bytes());
        // Sorted order 0,1 / 2,2 / 3,4 / 5 / 6,6.
        let mut records = Vec::new();
        for (i, k) in [5, 6, 2, 1, 3, 0, 4, 6, 2].into_iter().enumerate() {
            let pair = &keys[k];
            let message = [i as u8; M];
            let signature = pair.secret.sign_deterministic(&message, b"").unwrap();
            records.extend_from_slice(pair.public.as_bytes());
            records.extend_from_slice(&message);
            records.extend_from_slice(&signature);
        }
        #[repr(align(8))]
        struct Work([u8; ml::WORKSPACE_BYTES]);
        let mut storage = Work([0; ml::WORKSPACE_BYTES]);
        let work = &mut storage.0;
        for bad in (0..9).map(Some).chain([None]) {
            let mut input = records.clone();
            if let Some(i) = bad {
                input[(i + 1) * ML - 1] = 255;
            }
            let control = check(0, 0, &input);
            for mode in [3, 5, 6] {
                let result = verify(0, 3, &input, work, mode);
                assert_eq!(result.prepared_keys, 7);
                assert_eq!(&result.verdicts[..], &control.verdicts[..]);
            }
        }
    }

    #[test]
    fn xmss_scoped_pairs_and_tail_keep_independent_verdicts() {
        let kat = include_bytes!(
            "../../../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat"
        );
        for mode in [0, 2, 3] {
            CONFIG.set(None);
            configure_scratch(mode, 3, false);
            for bad in [Some(0), Some(1), Some(2), None] {
                let mut records = kat.repeat(3);
                let mut expected = [1; 3];
                if let Some(i) = bad {
                    records[(i + 1) * XMSS - 1] ^= 1;
                    expected[i] = 0;
                }
                let report = if mode == 0 {
                    typed(3, 2, &records).unwrap()
                } else {
                    let packet =
                        wire::encode(&(3u8, 2u8, ByteBuf::from(records)), REQUEST).unwrap();
                    let source = tripwire::SliceSource::new(&packet);
                    let reply = scoped_verify_pq(WireRequest(&source));
                    let len = packet.len() as u64;
                    assert_eq!(STATS.get(), (len, if mode == 3 { len } else { 0 }, 0));
                    wire::decode(&reply, RESPONSE).unwrap()
                };
                assert!(report.admitted);
                assert_eq!(report.checked, 3);
                assert_eq!(&report.verdicts[..], &expected);
            }
        }
    }
    #[test]
    fn wire_borrows_and_replies_survive_cleanup() {
        let corpus = include_bytes!("../../../cases/src/lean_sphincs/distinct.bin");
        let mut records = corpus[..3 * LEAN].to_vec();
        records[2 * LEAN - 1] ^= 1;
        for mode in 0..=4 {
            CONFIG.set(Some(Config {
                mode,
                scheme: 1,
                history: true,
            }));
            for len in [records.len(), LEAN, LEAN - 1] {
                let packet =
                    wire::encode(&(1u8, 2u8, ByteBuf::from(records[..len].to_vec())), REQUEST)
                        .unwrap();
                let (_, _, borrowed): (u8, u8, &[u8]) = wire::decode(&packet, REQUEST).unwrap();
                assert!(packet.as_ptr_range().contains(&borrowed.as_ptr()));
                let result = if mode < 2 {
                    typed(1, 2, &records[..len]).unwrap()
                } else {
                    let source = tripwire::SliceSource::new(&packet);
                    wire::decode(&scoped_verify_pq(WireRequest(&source)), RESPONSE).unwrap()
                };
                assert_eq!(result.admitted, len >= LEAN);
                assert_eq!(&result.verdicts[..], &[1, 0, 1][..len / LEAN]);
            }
        }
        HISTORY.with_borrow(|page| assert_eq!(page.0[0], 10));
    }
}
