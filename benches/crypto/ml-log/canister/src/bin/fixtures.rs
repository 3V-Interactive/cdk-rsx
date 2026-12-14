//! Public deterministic workload. No production key material or entropy.
use cdk_rsx::wire::{self, DEFAULT_LIMITS as LIMITS};
use cdk_rsx_crypto_hash::blake3;
use ml_log::{Action, CONTEXT, ENVELOPE, Intent, MAX};
use std::{env, fs, path::Path};

fn generate(dir: &Path, packs: usize, keys: usize) {
    fs::create_dir(dir).unwrap();
    let pairs: Vec<_> = (0..keys)
        .map(|k| ml::keygen_from_seed(&[k as u8; 32]))
        .collect();
    let table: Vec<_> = pairs
        .iter()
        .flat_map(|k| k.public.as_bytes().iter().copied())
        .collect();
    fs::write(dir.join("keys"), table).unwrap();
    for (name, variant, count) in [
        ("a", 0, packs),
        ("b", 1, packs),
        ("c", 2, packs),
        ("short", 3, 1),
    ] {
        let mut envelopes = Vec::new();
        let mut signatures = Vec::new();
        let mut expected = Vec::new();
        for i in 0..count {
            let slot = (i % keys) as u8;
            let intent = Intent {
                deployment: [41; 32],
                account: [slot; 32],
                nonce: 4 * (i / keys) as u32,
                deadline: 2_000_000_000_000_000_000,
                actions: std::array::from_fn(|j| Action {
                    side: (i + j) % 2 == 0,
                    price: 90_000 + (i as u32 * 7 + variant * 11 + j as u32) % 73,
                    quantity: 100 + (i as u32 + variant + j as u32) % 7,
                }),
            };
            let encoded = wire::encode(&intent, LIMITS).unwrap();
            let mut env = [0; ENVELOPE];
            env[0] = slot;
            env[1] = encoded.len().try_into().unwrap();
            env[2..2 + encoded.len()].copy_from_slice(&encoded);
            blake3::Hasher::new()
                .update(&[variant as u8, i as u8])
                .finalize_xof()
                .fill(&mut env[2 + encoded.len()..]);
            let hash = *blake3::hash(&env).as_bytes();
            let pair = &pairs[slot as usize];
            let sig = pair.secret.sign_deterministic(&hash, CONTEXT).unwrap();
            assert!(pair.public.verify(&hash, CONTEXT, &sig));
            envelopes.extend_from_slice(&env);
            signatures.extend_from_slice(&sig);
            // Build the expected log directly from the original intents,
            // without calling canister parsing, validation or storage code.
            expected.push((slot, hash, intent));
        }
        let raw = wire::encode(&expected, LIMITS).unwrap();
        fs::write(dir.join(format!("{name}.envelopes")), envelopes).unwrap();
        fs::write(dir.join(format!("{name}.signatures")), signatures).unwrap();
        fs::write(
            dir.join(format!("{name}.digest")),
            blake3::hash(&raw).as_bytes(),
        )
        .unwrap();
    }
}

fn main() {
    let path = env::args_os().nth(1).expect("fixtures NEW_DIR");
    let dir = Path::new(&path);
    fs::create_dir(dir).unwrap();
    generate(&dir.join("32-13"), 32, 13);
    generate(&dir.join("85-85"), MAX, MAX);
}
