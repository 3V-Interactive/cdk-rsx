//! Synthetic, prepared-key control. All seeds are public.
use cdk_rsx_crypto_lean_sphincs::{SecretKey, SigningScratch};
use lean_sphincs::{
    LeanSphincsPublicKey, LeanSphincsSignature, MESSAGE_LEN, PUB_KEY_SIZE, SIG_SIZE,
};
use std::io::{BufWriter, Write};

const KEYS: usize = 13;
const RECORD: usize = PUB_KEY_SIZE + MESSAGE_LEN + SIG_SIZE;

fn signer(id: usize, count: usize, domain: u32) -> Vec<[u8; RECORD]> {
    let mut seed = *b"leanSPHINCS/repeating/v1/.......";
    seed[24..28].copy_from_slice(&domain.to_le_bytes());
    seed[28..].copy_from_slice(&(id as u32).to_le_bytes());
    let key = SecretKey::from_seed(&seed);
    let mut scratch = SigningScratch::new();
    let prepared = key.prepare(&mut scratch);
    let public = LeanSphincsPublicKey::from_bytes(prepared.public_key().as_bytes());
    assert_eq!(public, lean_sphincs::key_gen(&seed));
    let mut records = Vec::new();
    for row in (id..count).step_by(KEYS) {
        let mut message = *b"leanSPHINCS/repeating/msg/v1/.......";
        message[28..32].copy_from_slice(&domain.to_le_bytes());
        message[32..].copy_from_slice(&(row as u32).to_le_bytes());
        let mut bytes = [0; SIG_SIZE];
        prepared.sign(&message, &mut bytes).unwrap();
        let sig = LeanSphincsSignature::from_bytes(&bytes);
        assert!(lean_sphincs::verify(&public, &message, &sig), "row {row}");
        if row == id {
            assert_eq!(bytes, lean_sphincs::sign(&seed, &message).to_bytes());
        }
        let mut record = [0; RECORD];
        record[..PUB_KEY_SIZE].copy_from_slice(&public.to_bytes());
        record[PUB_KEY_SIZE..PUB_KEY_SIZE + MESSAGE_LEN].copy_from_slice(&message);
        record[PUB_KEY_SIZE + MESSAGE_LEN..].copy_from_slice(&bytes);
        records.push(record);
    }
    records
}

fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [n, domain] = &args[..] else {
        panic!("expected repeating COUNT DOMAIN")
    };
    let count: usize = n.parse().unwrap();
    let domain = domain.parse().unwrap();
    assert!((KEYS..=4096).contains(&count));
    let handles: Vec<_> = (0..KEYS)
        .map(|id| std::thread::spawn(move || signer(id, count, domain)))
        .collect();
    let keys: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    for (i, key) in keys.iter().enumerate() {
        assert!(
            keys[..i]
                .iter()
                .all(|other| other[0][..PUB_KEY_SIZE] != key[0][..PUB_KEY_SIZE])
        );
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    for row in 0..count {
        out.write_all(&keys[row % KEYS][row / KEYS])?;
    }
    out.flush()
}
