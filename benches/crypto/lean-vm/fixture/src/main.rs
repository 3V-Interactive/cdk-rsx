//! Native protocols and benchmark data. Never linked into the verifier.
use aggregation::{AggregateClaims, AggregateProof, OutputClaims, aggregate, unified_guest};
use isa::Prover;
use stable_lean_vm_core::StableProver;
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    time::Instant,
};

mod corpus;
#[cfg(feature = "phase-report")]
mod phase;
mod worker;
use corpus::{Corpus, Inputs};
mod false_leaf;
#[cfg(feature = "layout-report")]
mod layout;
use lean_vm_verifier::{DEFERRED_BYTES, Error, GUEST_IV, LOG_INV_RATE, MAX_PROOF_BYTES, Verifier};

type Node = (AggregateClaims, AggregateProof);

fn prove<P: Prover>(
    verifier: &Verifier,
    inputs: Inputs,
    children: &[Node],
    claims: AggregateClaims,
    mut log: impl Write,
) -> Node {
    #[cfg(feature = "layout-report")]
    let before = layout::begin();
    let start = Instant::now();
    #[cfg(feature = "phase-report")]
    let measurement = phase::Measurement::start();
    let (published, proof, stats) = aggregate::<P>(
        children,
        inputs.xmss,
        inputs.sphincs,
        None,
        OutputClaims::All,
        LOG_INV_RATE,
    )
    .unwrap();
    #[cfg(feature = "layout-report")]
    let peak = layout::peak();
    let prove_us = start.elapsed().as_micros();
    #[cfg(feature = "phase-report")]
    measurement.finish(claims.num_signature_claims());
    assert!(published == claims, "prover published unexpected claims");
    let bytes = proof.to_bytes();
    let encoded = claims.to_bytes();
    let t = Instant::now();
    assert!(AggregateProof::from_bytes(&bytes).unwrap().verify(&claims));
    let upstream_us = t.elapsed().as_micros();
    let t = Instant::now();
    verifier.verify(&encoded, &bytes).unwrap();
    let verify_us = t.elapsed().as_micros();
    #[cfg(feature = "layout-report")]
    layout::report(&stats, &bytes, before, peak);
    writeln!(log,
        "n={} children={} prove_us={prove_us} upstream_verify_us={upstream_us} verify_us={verify_us} proof_bytes={} claim_bytes={} cycles={} memory={} heights={:?}",
        claims.num_signature_claims(),
        children.len(),
        bytes.len(),
        encoded.len(),
        stats.cycles,
        stats.memory_used,
        stats.table_heights
    ).unwrap();
    (claims, proof)
}

fn leaf<P: Prover>(verifier: &Verifier, inputs: Inputs) -> Node {
    let claims = inputs.expected().expect("duplicate source claim");
    prove::<P>(verifier, inputs, &[], claims, io::stdout())
}

fn diagnostics<P: Prover>(dir: &Path, rows: &Corpus, verifier: &Verifier) {
    // All checks use the very same prepared verifier, including after rejected inputs.
    let a = leaf::<P>(verifier, rows.inputs(0..1));
    let b = leaf::<P>(verifier, rows.inputs(1..2));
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
    let both = rows
        .inputs(0..2)
        .expected()
        .expect("duplicate source claim");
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

    let negative = false_leaf::generate::<P>(rows.inputs(0..1), verifier);
    reject(&claims, &negative, Error::Deferred);
    fs::write(dir.join("false-value.bin"), negative).unwrap();
    // Every child has already been checked by both verifiers.
    let (_, root) = prove::<P>(verifier, Inputs::default(), &[a, b], both, io::stdout());
    let root = root.to_bytes();
    assert!(root[..DEFERRED_BYTES - 16].iter().any(|b| *b != 0));
    reject(&claims, &root, Error::Execution);
    fs::write(dir.join("recursive.bin"), root).unwrap();
}

fn prepare(
    path: Option<&Path>,
    workers: usize,
    mut log: impl Write,
) -> io::Result<(Verifier, Vec<u8>)> {
    let compile = || {
        let start = Instant::now();
        let guest = unified_guest();
        assert_eq!(guest.bytecode().fiat_shamir_iv(), GUEST_IV);
        (guest.stacked_bytecode(), start.elapsed())
    };
    let authenticate = |bytes: Vec<u8>| {
        let start = Instant::now();
        let verifier = Verifier::prepare(&bytes)
            .map_err(|_| io::Error::other("guest does not match the pinned program"))?;
        Ok::<_, io::Error>((verifier, bytes, start.elapsed()))
    };
    // Two independent checks. The upstream compiler must still produce the
    // pinned IV, and the verifier authenticates the exact transport it loads.
    let start = Instant::now();
    let ((words, guest_time), (verifier, compressed, auth_time)) = if let Some(path) = path {
        let load = || {
            use std::io::Read;
            let mut bytes = Vec::with_capacity(lean_vm_verifier::GUEST_BYTES);
            fs::File::open(path)?
                .take(lean_vm_verifier::GUEST_BYTES as u64 + 1)
                .read_to_end(&mut bytes)?;
            authenticate(bytes)
        };
        if workers > 1 {
            std::thread::scope(|scope| {
                let job = scope.spawn(load);
                Ok::<_, io::Error>((compile(), job.join().unwrap()?))
            })?
        } else {
            (compile(), load()?)
        }
    } else {
        let guest = compile();
        let source: Vec<u8> = guest.0.iter().flat_map(|x| x.to_le_bytes()).collect();
        let compressed = miniz_oxide::deflate::compress_to_vec(&source, 9);
        assert_eq!(
            source,
            miniz_oxide::inflate::decompress_to_vec_with_limit(&compressed, source.len()).unwrap()
        );
        drop(source);
        (guest, authenticate(compressed)?)
    };
    writeln!(
        log,
        "guest_us={} words={}",
        guest_time.as_micros(),
        words.len()
    )?;
    writeln!(
        log,
        "guest_bytes={} prepare_us={} setup_us={}",
        compressed.len(),
        auth_time.as_micros(),
        start.elapsed().as_micros()
    )?;
    Ok((verifier, compressed))
}

fn run<P: Prover>(
    args: &[String],
    scheme: &str,
    guest: Option<&Path>,
    low_memory: bool,
) -> io::Result<()> {
    let (workers, service) = match args {
        [flag, workers] if flag == "--worker" => (workers, Some(false)),
        [flag, workers] if flag == "--worker-indexed" => (workers, Some(true)),
        [_, _, workers, _, ..] => (workers, None),
        _ => panic!(
            "expected CORPUS NEW_DIR WORKERS N... [--diagnostics] or --worker[-indexed] WORKERS"
        ),
    };
    let workers: usize = workers.parse().unwrap();
    assert!((1..=32).contains(&workers), "expected 1 to 32 workers");
    P::set_num_threads(workers);
    P::set_low_memory(low_memory);
    P::init();

    if let Some(indexed) = service {
        eprintln!(
            "prover={} workers={workers} low_memory={low_memory}",
            P::NAME
        );
        let (verifier, _) = prepare(guest, workers, io::stderr())?;
        return worker::serve::<P>(&verifier, indexed);
    }
    let [corpus, output, _, batches @ ..] = args else {
        unreachable!()
    };
    let extra = batches.last().is_some_and(|s| s == "--diagnostics");
    let batches = &batches[..batches.len() - usize::from(extra)];
    assert!(!batches.is_empty());
    let dir = Path::new(output);
    fs::create_dir(dir).unwrap();
    let t = Instant::now();
    let rows = Corpus::load::<P>(Path::new(corpus), scheme);
    println!(
        "prover={} workers={workers} low_memory={low_memory}",
        P::NAME
    );
    println!(
        "scheme={scheme} workers={workers} corpus_n={} load_and_check_us={}",
        rows.len(),
        t.elapsed().as_micros()
    );
    let (verifier, compressed) = prepare(guest, workers, io::stdout())?;
    fs::write(dir.join("guest.deflate"), compressed).unwrap();
    for n in batches {
        let n: usize = n.parse().unwrap();
        assert!((1..=rows.len()).contains(&n));
        let out = dir.join(n.to_string());
        fs::create_dir(&out).unwrap();
        let (claims, proof) = leaf::<P>(&verifier, rows.inputs(0..n));
        fs::write(out.join("expected.bin"), claims.to_bytes()).unwrap();
        fs::write(out.join("proof.bin"), proof.to_bytes()).unwrap();
    }
    if extra {
        assert!(rows.len() >= 2 && batches.iter().any(|b| b == "1"));
        diagnostics::<P>(dir, &rows, &verifier);
    }
    Ok(())
}

fn main() -> io::Result<()> {
    const { assert!(aggregation::PROTOCOL_VERSION == 7) };
    let argv: Vec<_> = env::args().skip(1).collect();
    let mut args = argv.as_slice();
    let (mut scheme, mut prover, mut guest, mut low_memory) = ("sphincs", "stable", None, false);
    loop {
        match args {
            [flag, value, rest @ ..] if flag == "--scheme" => {
                scheme = value;
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--prover" => {
                prover = value;
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--guest" => {
                guest = Some(Path::new(value));
                args = rest;
            }
            [flag, rest @ ..] if flag == "--low-memory" => {
                low_memory = true;
                args = rest;
            }
            _ => break,
        }
    }
    match prover {
        "stable" if !low_memory => run::<StableProver>(args, scheme, guest, false),
        "stable" => panic!("--low-memory needs --prover fast"),
        #[cfg(feature = "fast-prover")]
        "fast" => {
            run::<experimental_lean_vm_core::ExperimentalProver>(args, scheme, guest, low_memory)
        }
        #[cfg(not(feature = "fast-prover"))]
        "fast" => panic!("rebuild with --features fast-prover"),
        _ => panic!("expected --prover stable or fast"),
    }
}
