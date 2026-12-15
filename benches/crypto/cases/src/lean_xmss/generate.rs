//! Independent host-only leanVM oracle. Public test seeds and pruned keys only.
use lean_xmss::{LeanXmssExpandedSecretKey, LeanXmssPublicKey, LeanXmssSignature, sign, verify};
use std::io::{BufRead, BufWriter, Read, Write};
mod repeating;

fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (count, invalid) = match &args[..] {
        [kind, n, domain] if kind == "repeating" => {
            return repeating::generate(n.parse().unwrap(), domain.parse().unwrap());
        }
        [kind, n, domain] if kind == "check" => {
            return repeating::check(n.parse().unwrap(), domain.parse().unwrap());
        }
        [kind] if kind == "trace" => return trace(),
        [kind, n] if kind == "distinct" => (n, false),
        [kind, n, flag] if kind == "distinct" && flag == "--invalid" => (n, true),
        _ => panic!(
            "expected distinct COUNT [--invalid], repeating COUNT DOMAIN, check COUNT DOMAIN, or trace"
        ),
    };
    let count: u32 = count.parse().expect("expected a count");
    assert!((1..=500).contains(&count));
    let mut out = BufWriter::new(std::io::stdout().lock());
    for row in 0..count {
        let mut seed = std::array::from_fn(|i| (37 * i + 11) as u8);
        let mut message = std::array::from_fn(|i| (7 * i + 3) as u8);
        seed[..4].copy_from_slice(&row.to_le_bytes());
        message[..4].copy_from_slice(&row.to_le_bytes());
        // Exercise both boundary indices, then vary all four index bytes.
        let index = match row {
            0 => 0,
            1 => u32::MAX,
            _ => row.wrapping_mul(0x9e37_79b9),
        };
        let key = LeanXmssExpandedSecretKey::pruned(&seed, index..=index).unwrap();
        let pk_bytes = key.public_key().to_bytes();
        let mut sig_bytes = sign(&key, &message, index).to_bytes();
        let pk = LeanXmssPublicKey::from_bytes(&pk_bytes);
        let sig = LeanXmssSignature::from_bytes(&sig_bytes);
        assert!(verify(&pk, &message, &sig), "valid row {row}");
        // Change only the final sibling so the rejection still walks the entire path.
        *sig_bytes.last_mut().unwrap() ^= 1;
        let bad = LeanXmssSignature::from_bytes(&sig_bytes);
        assert!(!verify(&pk, &message, &bad), "invalid row {row}");
        out.write_all(&pk_bytes)?;
        out.write_all(&message)?;
        if !invalid {
            *sig_bytes.last_mut().unwrap() ^= 1;
        }
        out.write_all(&sig_bytes)?;
    }
    out.flush()
}

// Trace the pinned implementation only. The SDK test compares every field.
fn trace() -> std::io::Result<()> {
    use lean_xmss::internals::*;
    use lean_xmss::{MESSAGE_LEN, PUB_KEY_SIZE, SIG_SIZE};

    let mut input = std::io::stdin().lock();
    let mut out = BufWriter::new(std::io::stdout().lock());
    while !input.fill_buf()?.is_empty() {
        let mut record = [0; PUB_KEY_SIZE + MESSAGE_LEN + SIG_SIZE];
        input.read_exact(&mut record)?;
        let (key_bytes, rest) = record.split_first_chunk().unwrap();
        let pk = LeanXmssPublicKey::from_bytes(key_bytes);
        let (message, bytes) = rest.split_first_chunk().unwrap();
        let sig = LeanXmssSignature::from_bytes(bytes.try_into().unwrap());
        let index = sig.leaf_index();
        let param = pk_public_param(&pk);
        let digest = message_digest(sig_randomizer(&sig), param, pk_root(&pk), index, message);
        let digits = digits(&digest);
        let ends = chain_ends(param, index, &digits, sig_chain_values(&sig));
        let mut current = wots_pk(param, index, &ends);
        out.write_all(&record)?;
        out.write_all(&digest)?;
        out.write_all(&digits)?;
        out.write_all(ends.as_flattened())?;
        out.write_all(&current)?;
        let mut child = index;
        for (i, &sibling) in sig_path(&sig).iter().enumerate() {
            let mut children = [current, sibling];
            if child & 1 != 0 {
                children.swap(0, 1);
            }
            child >>= 1;
            current = node(param, i + 1, child, &children);
            out.write_all(&current)?;
        }
        let verdict = verify(&pk, message, &sig);
        assert_eq!(
            verdict,
            codeword(&digest).is_some() && &current == pk_root(&pk)
        );
        out.write_all(&[u8::from(verdict)])?;
    }
    out.flush()
}
