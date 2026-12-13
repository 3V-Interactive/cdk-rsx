//! Native protocols and benchmark data. Never linked into the verifier.
use aggregation::{AggregateClaims, AggregateProof, OutputClaims, aggregate, unified_guest};
use isa::Prover;
use stable_lean_vm_core::StableProver;
use std::{env, fs, path::Path, time::Instant};

mod corpus;
use corpus::{Corpus, Inputs};
mod false_leaf;
use lean_vm_verifier::{DEFERRED_BYTES, Error, GUEST_IV, LOG_INV_RATE, MAX_PROOF_BYTES, Verifier};

type Node = (AggregateClaims, AggregateProof);

fn prove(verifier: &Verifier, inputs: Inputs, children: &[Node], claims: AggregateClaims) -> Node {
    let start = Instant::now();
    let (published, proof, stats) = aggregate::<StableProver>(
        children,
        inputs.xmss,
        inputs.sphincs,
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
        claims.num_signature_claims(),
        children.len(),
        bytes.len(),
        encoded.len(),
        stats.cycles,
        stats.memory_used,
        stats.table_heights
    );
    (claims, proof)
}

fn leaf(verifier: &Verifier, inputs: Inputs) -> Node {
    let claims = inputs.expected();
    prove(verifier, inputs, &[], claims)
}

fn diagnostics(dir: &Path, rows: &Corpus, verifier: &Verifier) {
    // All checks use the very same prepared verifier, including after rejected inputs.
    let a = leaf(verifier, rows.inputs(0..1));
    let b = leaf(verifier, rows.inputs(1..2));
    let proof = a.1.to_bytes();
    let claims = a.0.to_bytes();
    let reject = |expected: &[u8], bytes: &[u8], cause| {
        assert_eq!(verifier.verify(expected, bytes), Err(cause));
        let reference = AggregateClaims::from_bytes(expected).unwrap();
        assert!(!AggregateProof::from_bytes(bytes).is_some_and(|p| p.verify(&reference)));
        verifier.verify(&claims, &proof).unwrap();
    };
    let first = if a.0.lean_xmss.is_empty() { 16 } else { 8 };
    for offset in [first, first + 36] {
        let mut wrong = claims.clone();
        wrong[offset] ^= 1;
        reject(&wrong, &proof, Error::Execution);
    }
    let both = rows.inputs(0..2).expected();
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

    let negative = false_leaf::generate(rows.inputs(0..1), verifier);
    reject(&claims, &negative, Error::Deferred);
    fs::write(dir.join("false-value.bin"), negative).unwrap();
    // Every child has already been checked by both verifiers.
    let (_, root) = prove(verifier, Inputs::default(), &[a, b], both);
    let root = root.to_bytes();
    assert!(root[..DEFERRED_BYTES - 16].iter().any(|b| *b != 0));
    reject(&claims, &root, Error::Execution);
    fs::write(dir.join("recursive.bin"), root).unwrap();
}

fn main() {
    const { assert!(aggregation::PROTOCOL_VERSION == 7) };
    let args: Vec<_> = env::args().skip(1).collect();
    let (scheme, args) = match args.as_slice() {
        [flag, scheme, rest @ ..] if flag == "--scheme" => (scheme.as_str(), rest),
        args => ("sphincs", args),
    };
    let [corpus, output, workers, batches @ ..] = args else {
        panic!(
            "usage: lean-vm-fixture [--scheme sphincs|xmss] CORPUS NEW_DIR WORKERS N... [--diagnostics]"
        )
    };
    let workers: usize = workers.parse().unwrap();
    assert!((1..=4).contains(&workers));
    let extra = batches.last().is_some_and(|s| s == "--diagnostics");
    let batches = &batches[..batches.len() - usize::from(extra)];
    assert!(!batches.is_empty());
    let dir = Path::new(output);
    fs::create_dir(dir).unwrap();
    let t = Instant::now();
    let rows = Corpus::load(Path::new(corpus), scheme);
    println!(
        "scheme={scheme} workers={workers} corpus_n={} load_and_check_us={}",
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
        let (claims, proof) = leaf(&verifier, rows.inputs(0..n));
        fs::write(out.join("expected.bin"), claims.to_bytes()).unwrap();
        fs::write(out.join("proof.bin"), proof.to_bytes()).unwrap();
    }
    if extra {
        assert!(rows.len() >= 2 && batches.iter().any(|b| b == "1"));
        diagnostics(dir, &rows, &verifier);
    }
}
