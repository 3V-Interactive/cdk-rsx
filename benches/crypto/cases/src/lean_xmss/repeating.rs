//! Public, deterministic replay inputs. Never use these seeds for real signing.
use lean_xmss::{
    LeanXmssExpandedSecretKey as Key, LeanXmssSignature, MESSAGE_LEN, Message, PUB_KEY_SIZE,
    SIG_SIZE, sign, verify,
};
use std::io::{BufRead, BufWriter, Read, Write};
use std::sync::Mutex;
use std::thread;

const KEYS: usize = 13;
const RECORD: usize = PUB_KEY_SIZE + MESSAGE_LEN + SIG_SIZE;
const BATCH: usize = 2048;

fn message(domain: u32, row: usize) -> Message {
    let mut bytes = *b"leanXMSS/repeating/message/v1/......";
    bytes[28..32].copy_from_slice(&domain.to_le_bytes());
    bytes[32..].copy_from_slice(&(row as u32).to_le_bytes());
    bytes
}

fn prepare(count: usize, domain: u32) -> Vec<Key> {
    assert!((KEYS..=1_000_000).contains(&count));
    let handles: Vec<_> = (0..KEYS)
        .map(|id| {
            thread::spawn(move || {
                let mut seed = *b"leanXMSS/repeating/v1/..........";
                seed[24..28].copy_from_slice(&domain.to_le_bytes());
                seed[28..].copy_from_slice(&(id as u32).to_le_bytes());
                // The last round can be partial. Authorize exactly this signer's rows.
                let last = (count - 1 - id) / KEYS;
                Key::pruned(&seed, 0..=last as u32).unwrap()
            })
        })
        .collect();
    let keys: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    for (i, key) in keys.iter().enumerate() {
        assert!(
            keys[..i]
                .iter()
                .all(|other| other.public_key() != key.public_key())
        );
    }
    keys
}

#[cfg(cuda)]
fn trials(keys: &[Key], domain: u32, start: usize, n: usize) -> Vec<u64> {
    unsafe extern "C" {
        fn find_trials(n: u32, blocks: *const u8, results: *mut u64) -> i32;
    }
    let blocks: Vec<[u8; 136]> = (start..start + n)
        .map(|row| keys[row % KEYS].first_block(&message(domain, row), (row / KEYS) as u32))
        .collect();
    let mut counters = vec![0u64; n];
    // SAFETY: n <= BATCH. The synchronous host wrapper reads n 136-byte
    // blocks and writes n counters. Both allocations live until it returns.
    let status = unsafe { find_trials(n as u32, blocks.as_ptr().cast(), counters.as_mut_ptr()) };
    assert_eq!(status, 0, "CUDA search failed");
    counters
}

pub fn generate(count: usize, domain: u32) -> std::io::Result<()> {
    let keys = prepare(count, domain);
    let mut out = BufWriter::new(std::io::stdout().lock());
    let threads = thread::available_parallelism()?.get().min(64);
    let mut records = vec![[0u8; RECORD]; BATCH];
    for start in (0..count).step_by(BATCH) {
        let n = BATCH.min(count - start);
        let batch = &mut records[..n];
        #[cfg(cuda)]
        let counters = trials(&keys, domain, start, n);
        // Randomizer search times vary. Give each worker a new row when
        // ready, keeping the whole batch in the original round-robin order.
        let pending = Mutex::new(batch.iter_mut().enumerate());
        thread::scope(|scope| {
            for _ in 0..threads.min(n) {
                scope.spawn(|| {
                    loop {
                        let Some((i, record)) = pending.lock().unwrap().next() else {
                            break;
                        };
                        let row = start + i;
                        let key = &keys[row % KEYS];
                        let index = (row / KEYS) as u32;
                        let msg = message(domain, row);
                        #[cfg(not(cuda))]
                        let sig = sign(key, &msg, index);
                        #[cfg(cuda)]
                        let sig = {
                            let fast = key.sign_at(&msg, index, counters[i]);
                            // Compare one complete signature per key with CPU search.
                            if row < KEYS {
                                assert_eq!(fast, sign(key, &msg, index));
                            }
                            fast
                        };
                        let bytes = sig.to_bytes();
                        let decoded = LeanXmssSignature::from_bytes(&bytes);
                        assert_eq!(decoded.leaf_index(), index);
                        assert!(verify(&key.public_key(), &msg, &decoded), "row {row}");
                        record[..PUB_KEY_SIZE].copy_from_slice(&key.public_key().to_bytes());
                        record[PUB_KEY_SIZE..PUB_KEY_SIZE + MESSAGE_LEN].copy_from_slice(&msg);
                        record[PUB_KEY_SIZE + MESSAGE_LEN..].copy_from_slice(&bytes);
                    }
                });
            }
        });
        out.write_all(batch.as_flattened())?;
    }
    out.flush()
}

// Rebuild the public keys and read the serialized corpus using stock upstream
// code. The required key and leaf together identify exactly one row.
pub fn check(count: usize, domain: u32) -> std::io::Result<()> {
    let keys = prepare(count, domain);
    let mut input = std::io::stdin().lock();
    let mut records = vec![[0u8; RECORD]; BATCH];
    let threads = thread::available_parallelism()?.get().min(64);
    for start in (0..count).step_by(BATCH) {
        let batch = &mut records[..BATCH.min(count - start)];
        input.read_exact(batch.as_flattened_mut())?;
        let width = batch.len().div_ceil(threads);
        thread::scope(|scope| {
            for (chunk, rows) in batch.chunks(width).enumerate() {
                let keys = &keys;
                scope.spawn(move || {
                    for (i, record) in rows.iter().enumerate() {
                        let row = start + chunk * width + i;
                        let key = &keys[row % KEYS];
                        let (pk, rest) = record.split_first_chunk().unwrap();
                        let (msg, bytes) = rest.split_first_chunk().unwrap();
                        let sig = LeanXmssSignature::from_bytes(bytes.try_into().unwrap());
                        assert_eq!(pk, &key.public_key().to_bytes(), "key at row {row}");
                        assert_eq!(msg, &message(domain, row), "message at row {row}");
                        assert_eq!(sig.leaf_index(), (row / KEYS) as u32, "leaf at row {row}");
                        assert!(
                            verify(&key.public_key(), msg, &sig),
                            "signature at row {row}"
                        );
                        if row < KEYS {
                            assert_eq!(sig, sign(key, msg, 0), "reference at row {row}");
                        }
                    }
                });
            }
        });
    }
    assert!(input.fill_buf()?.is_empty(), "trailing data");
    Ok(())
}
