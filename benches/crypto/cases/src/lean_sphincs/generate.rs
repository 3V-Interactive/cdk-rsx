//! Run with generate.sh against the pinned leanVM checkout. Public test seeds only.
use lean_sphincs::{internals::*, key_gen, sign, verify};
use std::io::{BufWriter, Write};

fn main() {
    let mut args = std::env::args().skip(1);
    let population = args.next().unwrap();
    let count: u64 = args.next().unwrap().parse().unwrap();
    assert!((1..=500).contains(&count));
    let counts = args.next().is_some_and(|s| s == "--counts");
    let mut out = BufWriter::new(std::io::stdout().lock());
    for row in 0..count {
        let key = match population.as_str() {
            "distinct" => row,
            "one-key" => 0,
            "mixed" => row % 10,
            _ => panic!("expected distinct, one-key or mixed"),
        };
        // At row zero both arrays reproduce upstream's known answer exactly.
        let mut seed = std::array::from_fn(|i| (37 * i + 11) as u8);
        let mut message = std::array::from_fn(|i| (7 * i + 3) as u8);
        for (i, b) in key.to_le_bytes().iter().enumerate() {
            seed[i] ^= b;
        }
        for (i, b) in row.to_le_bytes().iter().enumerate() {
            message[i] ^= b;
        }
        let public = key_gen(&seed);
        let signature = sign(&seed, &message);
        assert!(verify(&public, &message, &signature));
        if counts {
            // Recover the randomizer search length from the seed and selected
            // R. The pinned search increments R by one at most 2^32 - 1 times,
            // so subtraction of the low words modulo 2^32 is exact.
            let prefix = b"leanSPHINCS\0\0\0\0\0\0\x0a";
            let mut expanded = [0; 50];
            keccak256::shake256(
                &[prefix, &adrs(0, 0, ADRS_KEYS, 0, 0, 0), &seed],
                &mut expanded,
            );
            assert_eq!(pk_seed(&public), &expanded[..N]);
            let first = keccak256::Hasher::new()
                .update(&expanded[N..])
                .update(pk_seed(&public))
                .update(&FRAME)
                .update(&message)
                .finalize();
            let low = |bytes: &[u8]| u32::from_be_bytes(bytes[N - 4..N].try_into().unwrap());
            let attempts = u64::from(low(sig_randomizer(&signature)).wrapping_sub(low(&first))) + 1;
            let [bottom, middle, top] = sig_layers(&signature).map(|s| u64::from(s.counter()) + 1);
            eprintln!("{row},{attempts},{bottom},{middle},{top}");
        }
        if population == "distinct" && row < 100 {
            // Validate both negative controls, including the precise location
            // of the early failure. A counter change alone need not fail early.
            let seed = pk_seed(&public);
            let digest =
                message_digest(sig_randomizer(&signature), seed, pk_root(&public), &message);
            let (index, leaves) = digest_fields(&digest);
            let key = OtsKey::of_index(0, index);
            let signed = fors_recover(seed, &key, &leaves, sig_fors(&signature));
            let bad_counter = sig_layers(&signature)[0].counter() ^ 1;
            assert!(
                codeword(&encoding(seed, &key, &signed, bad_counter)).is_none(),
                "row {row}"
            );
            for offset in [18 + 16 * 198 + 3, lean_sphincs::SIG_SIZE - 1] {
                let mut bytes = signature.to_bytes();
                bytes[offset] ^= 1;
                let bad = lean_sphincs::LeanSphincsSignature::from_bytes(&bytes);
                assert!(!verify(&public, &message, &bad));
            }
        }
        out.write_all(&public.to_bytes()).unwrap();
        out.write_all(&message).unwrap();
        out.write_all(&signature.to_bytes()).unwrap();
    }
    out.flush().unwrap();
}
