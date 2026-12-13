//! Native protocols and benchmark data. Never linked into the verifier.
use aggregation::{AggregateClaims, AggregateProof, OutputClaims, aggregate, unified_guest};
use isa::Prover;
use lean_sphincs::{LeanSphincsPublicKey as Key, LeanSphincsSignature as Signature, Message};
use stable_lean_vm_core::StableProver;
use std::{env, fs, path::Path, time::Instant};

const RECORD: usize =
    lean_sphincs::PUB_KEY_SIZE + lean_sphincs::MESSAGE_LEN + lean_sphincs::SIG_SIZE;
type Signed = (Key, Message, Signature);

fn load(path: &Path) -> Vec<Signed> {
    let len = fs::metadata(path).unwrap().len();
    assert!(
        len > 0 && len <= MAX_CLAIMS as u64 * RECORD as u64 && len.is_multiple_of(RECORD as u64)
    );
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len() as u64, len);
    bytes
        .chunks_exact(RECORD)
        .map(|row| {
            let (key, rest) = row.split_first_chunk().unwrap();
            let (message, signature) = rest.split_first_chunk().unwrap();
            let pk = Key::from_bytes(key);
            let sig = Signature::from_bytes(signature.try_into().unwrap());
            assert!(
                lean_sphincs::verify(&pk, message, &sig),
                "invalid source signature"
            );
            (pk, *message, sig)
        })
        .collect()
}

fn expected(rows: &[Signed]) -> AggregateClaims {
    let mut lean_sphincs: Vec<_> = rows.iter().map(|(key, msg, _)| (*key, *msg)).collect();
    lean_sphincs.sort_unstable();
    assert!(
        lean_sphincs.windows(2).all(|p| p[0] < p[1]),
        "duplicate source claim"
    );
    AggregateClaims {
        lean_sphincs,
        ..Default::default()
    }
}

mod false_leaf;
use lean_vm_verifier::{
    DEFERRED_BYTES, Error, GUEST_IV, LOG_INV_RATE, MAX_CLAIMS, MAX_PROOF_BYTES, Verifier,
};

type Node = (AggregateClaims, AggregateProof);

fn prove(verifier: &Verifier, rows: &[Signed], children: &[Node], claims: AggregateClaims) -> Node {
    let inputs = rows.to_vec();
    let start = Instant::now();
    let (published, proof, stats) = aggregate::<StableProver>(
        children,
        vec![],
        inputs,
        None,
        OutputClaims::All,
        LOG_INV_RATE,
    )
    .unwrap();
    let prove_us = start.elapsed().as_micros();
    assert_eq!(published, claims);
    let bytes = proof.to_bytes();
    let encoded = claims.to_bytes();
    let t = Instant::now();
    assert!(AggregateProof::from_bytes(&bytes).unwrap().verify(&claims));
    let upstream_us = t.elapsed().as_micros();
    let t = Instant::now();
    verifier.verify(&encoded, &bytes).unwrap();
    let verify_us = t.elapsed().as_micros();
    println!(
        "n={} children={} prove_us={prove_us} upstream_verify_us={upstream_us} verify_us={verify_us} proof_bytes={} claim_bytes={} cycles={} memory={} heights={:?}",
        claims.lean_sphincs.len(),
        children.len(),
        bytes.len(),
        encoded.len(),
        stats.cycles,
        stats.memory_used,
        stats.table_heights
    );
    (claims, proof)
}

fn diagnostics(dir: &Path, rows: &[Signed], verifier: &Verifier) {
    // All checks use the very same prepared verifier, including after rejected inputs.
    let a = prove(verifier, &rows[..1], &[], expected(&rows[..1]));
    let b = prove(verifier, &rows[1..2], &[], expected(&rows[1..2]));
    let proof = a.1.to_bytes();
    let claims = a.0.to_bytes();
    let reject = |expected: &[u8], bytes: &[u8], cause| {
        assert_eq!(verifier.verify(expected, bytes), Err(cause));
        verifier.verify(&claims, &proof).unwrap();
    };
    for offset in [16, 52] {
        let mut wrong = claims.clone();
        wrong[offset] ^= 1;
        reject(&wrong, &proof, Error::Execution);
    }
    let both = expected(&rows[..2]);
    reject(&both.to_bytes(), &proof, Error::Execution);
    for offset in [
        0,
        DEFERRED_BYTES - 16,
        DEFERRED_BYTES + 128,
        proof.len() - 1,
    ] {
        let mut wrong = proof.clone();
        wrong[offset] ^= 1;
        reject(&claims, &wrong, Error::Execution);
    }
    reject(&claims, &proof[..proof.len() - 8], Error::Execution);
    reject(
        &claims,
        &[proof.as_slice(), &[0; 8]].concat(),
        Error::Execution,
    );
    reject(&claims, &vec![0; MAX_PROOF_BYTES + 8], Error::Shape);

    let negative = false_leaf::generate(&rows[0], verifier);
    reject(&claims, &negative, Error::Deferred);
    fs::write(dir.join("false-value.bin"), negative).unwrap();
    // Every child has already been checked by both verifiers.
    let (_, root) = prove(verifier, &[], &[a, b], both);
    let root = root.to_bytes();
    assert!(root[..DEFERRED_BYTES - 16].iter().any(|b| *b != 0));
    reject(&claims, &root, Error::Execution);
    fs::write(dir.join("recursive.bin"), root).unwrap();
}

fn main() {
    const { assert!(aggregation::PROTOCOL_VERSION == 7) };
    let args: Vec<_> = env::args().skip(1).collect();
    let [corpus, output, workers, batches @ ..] = args.as_slice() else {
        panic!("usage: lean-vm-fixture CORPUS NEW_DIR WORKERS N... [--diagnostics]")
    };
    let workers: usize = workers.parse().unwrap();
    assert!((1..=4).contains(&workers));
    let extra = batches.last().is_some_and(|s| s == "--diagnostics");
    let batches = &batches[..batches.len() - usize::from(extra)];
    assert!(!batches.is_empty());
    let dir = Path::new(output);
    fs::create_dir(dir).unwrap();
    let t = Instant::now();
    let rows = load(Path::new(corpus));
    println!(
        "workers={workers} corpus_n={} load_and_check_us={}",
        rows.len(),
        t.elapsed().as_micros()
    );
    StableProver::set_num_threads(workers);
    StableProver::init();
    let t = Instant::now();
    let guest = unified_guest();
    assert_eq!(guest.bytecode().fiat_shamir_iv(), GUEST_IV);
    println!(
        "guest_us={} words={}",
        t.elapsed().as_micros(),
        guest.stacked_bytecode().len()
    );
    let source: Vec<u8> = guest
        .stacked_bytecode()
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    let compressed = miniz_oxide::deflate::compress_to_vec(&source, 9);
    assert_eq!(
        source,
        miniz_oxide::inflate::decompress_to_vec_with_limit(&compressed, source.len()).unwrap()
    );
    drop(source);
    fs::write(dir.join("guest.deflate"), &compressed).unwrap();
    let t = Instant::now();
    let verifier = Verifier::prepare(&compressed).unwrap();
    println!(
        "guest_bytes={} prepare_us={}",
        compressed.len(),
        t.elapsed().as_micros()
    );
    for n in batches {
        let n: usize = n.parse().unwrap();
        assert!((1..=rows.len()).contains(&n));
        let out = dir.join(n.to_string());
        fs::create_dir(&out).unwrap();
        let (claims, proof) = prove(&verifier, &rows[..n], &[], expected(&rows[..n]));
        fs::write(out.join("expected.bin"), claims.to_bytes()).unwrap();
        fs::write(out.join("proof.bin"), proof.to_bytes()).unwrap();
    }
    if extra {
        assert!(rows.len() >= 2 && batches.iter().any(|b| b == "1"));
        diagnostics(dir, &rows, &verifier);
    }
}
