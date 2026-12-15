use crate::protocol::{self, Event, Exclusive, File};
use crate::{Message, Public, Signature, generate, restore, valid};
use cdk_rsx_crypto_hash::sha256;
use zeroize::Zeroizing;

#[derive(Clone, Copy)]
pub enum Case {
    Pruned(u32),
    SyntheticUpper,
}
pub const CASES: [Case; 4] = [
    Case::Pruned(64),
    Case::Pruned(2048),
    Case::Pruned(65536),
    Case::SyntheticUpper,
];
const SAMPLES: usize = 64;

pub fn known_answer() -> (&'static Public, &'static Message, &'static Signature) {
    let kat = include_bytes!("../../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat");
    let (pk, rest) = kat.split_first_chunk().unwrap();
    let (message, sig) = rest.split_first_chunk().unwrap();
    let bytes = sig.try_into().unwrap();
    assert!(valid(pk, message, bytes));
    (pk, message, bytes)
}

// Reconstruct the pinned upstream known answer's *synthetic* cache. Exercise
// the full 2^22-node upper-level load, without signing or claiming keygen.
fn synthetic_recovery(now: impl Fn() -> f64) -> String {
    use lean_xmss::internals::*;
    use lean_xmss::{LeanXmssPublicKey, LeanXmssSignature};

    let (trusted, msg, bytes) = known_answer();
    let pk = LeanXmssPublicKey::from_bytes(trusted);
    let sig = LeanXmssSignature::from_bytes(bytes);
    let param = pk_public_param(&pk);
    let mut index = sig.leaf_index();
    let mut digest = wots_leaf(
        param,
        pk_root(&pk),
        index,
        msg,
        sig_randomizer(&sig),
        sig_chain_values(&sig),
    )
    .unwrap();
    for (i, &sibling) in sig_path(&sig)[..10].iter().enumerate() {
        let children = if index & 1 == 0 {
            [digest, sibling]
        } else {
            [sibling, digest]
        };
        index >>= 1;
        digest = node(param, i + 1, index, &children);
    }
    let mut cache = vec![0; 8 + N * (1 << 22)];
    cache[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    for (i, entry) in cache[8..].as_chunks_mut::<N>().0.iter_mut().enumerate() {
        if i == index as usize {
            entry.copy_from_slice(&digest);
        } else {
            entry[..4].copy_from_slice(&(i as u32).to_le_bytes());
        }
    }
    let seed = Zeroizing::new(std::array::from_fn(|i| (37 * i + 11) as u8));
    let start = now();
    let key = restore(seed, trusted, &cache).unwrap();
    let elapsed = now() - start;
    assert_eq!(key.public_key(), pk);
    format!(
        "synthetic_upper restore_once_ms={elapsed:.4} cache_bytes={} cache_sha256={}",
        cache.len(),
        hex(&sha256(&cache))
    )
}

pub fn message(id: u64) -> Message {
    let mut m = std::array::from_fn(|i| (7 * i + 3) as u8);
    m[..8].copy_from_slice(&id.to_le_bytes());
    m
}

fn stats(mut samples: Vec<f64>) -> String {
    samples.sort_by(f64::total_cmp);
    let at = |pct: usize| samples[(samples.len() * pct).div_ceil(100) - 1];
    format!("[{:.4},{:.4}]", at(50), at(95))
}

pub fn profile(store: &mut impl Exclusive, case: Case, now: impl Fn() -> f64) -> String {
    let Case::Pruned(leaves) = case else {
        return synthetic_recovery(now);
    };
    let seed = || Zeroizing::new([0x42; 32]);
    let start = now();
    let key = generate(seed(), 0, leaves - 1);
    let key_ms = now() - start;
    let pk = key.public_key().to_bytes();
    let cache = key.cache_to_bytes();
    drop(key);
    let mut result = format!(
        "leaves={leaves} key_ms={key_ms:.4} cache_bytes={} cache_sha256={}",
        cache.len(),
        hex(&sha256(&cache))
    );
    let mut loads = vec![];
    for _ in 0..SAMPLES {
        let start = now();
        let recovered = restore(seed(), &pk, &cache).unwrap();
        loads.push(now() - start);
        assert_eq!(recovered.public_key().to_bytes(), pk);
    }
    result += &format!(" restore_ms={}", stats(loads));
    // The largest case measures construction and recovery only.
    if leaves == 65536 {
        return result;
    }
    let key = restore(seed(), &pk, &cache).unwrap();
    protocol::provision(store, &key).unwrap();
    let mut signs = vec![];
    let mut whole = vec![];
    let mut retries = vec![];
    let mut previous = None;
    let mut changes = 0;
    for id in 0..SAMPLES as u64 {
        let msg = message(id);
        let mut signing = 0.;
        let start = now();
        let sig = protocol::deliver(store, &key, id, &msg, |event| {
            match event {
                Event::Signing(_) => signing = now(),
                Event::Signed => signs.push(now() - signing),
                _ => {}
            }
            Ok(())
        })
        .unwrap();
        whole.push(now() - start);
        assert_eq!(&sig[..4], &(id as u32).to_le_bytes());
        let start = now();
        let retry = protocol::deliver(store, &key, id, &msg, |event| {
            assert_eq!(event, Event::Release);
            Ok(())
        })
        .unwrap();
        retries.push(now() - start);
        assert_eq!(retry, sig);
        // Inspect actual path changes outside both clocks. Upstream rebuilds
        // the lower subtree even when just one sibling changes.
        if let Some(prev) = previous.replace(sig) {
            let count = changed_siblings(&prev, &sig);
            assert_eq!(count, id.trailing_zeros() as usize + 1);
            changes += count;
        }
    }
    assert_eq!(signs.len(), SAMPLES);
    let log = store.read(File::Log).unwrap();
    result
        + &format!(
            " n={SAMPLES} changed_siblings={changes} sign_ms={} deliver_ms={} retry_ms={} log_bytes={} log_sha256={}",
            stats(signs),
            stats(whole),
            stats(retries),
            log.len(),
            hex(&sha256(&log))
        )
}

pub fn changed_siblings(a: &Signature, b: &Signature) -> usize {
    use lean_xmss::{LeanXmssSignature, internals::sig_path};
    let [a, b] = [a, b].map(LeanXmssSignature::from_bytes);
    sig_path(&a)
        .iter()
        .zip(sig_path(&b))
        .filter(|(x, y)| x != y)
        .count()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
