// Append only to keccak_gkr/src/tests.rs in both disposable upstream trees.
// The existing bit-by-bit oracle reads states independently of the layer prover.
#[test]
#[ignore]
fn compare_layers() {
    use std::io::{BufWriter, Write};

    let mut out = BufWriter::new(std::fs::File::create_new(std::env::var_os("GKR_DUMP").unwrap()).unwrap());
    for (n, depth) in [
        (0, 12),
        (1, 24),
        (511, 8),
        (512, 12),
        (513, 6),
        (1025, 12),
        (1535, 8),
        (2049, 12),
        (4700, 6),
    ] {
        let shape = Shape::new(n, depth);
        let mut rng = StdRng::seed_from_u64(0x5b00 + n as u64);
        let inputs = (0..n).map(|_| rng.random()).collect::<Vec<[u64; STATE_LANES]>>();
        let mut stack = vec![primitives::field::F64(0); 1 << shape.stack_log()];
        let witness = Witness::generate_over(shape, &inputs, &mut stack);
        let states = |step: usize| {
            (0..shape.segments())
                .map(|m| state_after(&witness, depth * (m + 1) - step))
                .collect::<Vec<_>>()
        };
        let mut ps = batch_transcript(shape);
        let output = batch_output(&mut ps, shape, &inputs);
        let point = [&output.instance[4..], &ps.sample_vec(shape.seg_log())].concat();
        let mut claim = first_claim(shape, &output.instance[..4], point, output.weights);
        claim.value = evaluate(shape, &states(0), &claim);
        let mut scratch = crate::prover::Scratch::new(shape);
        for step in 0..depth {
            claim = prove_layer(&mut ps, &witness, &mut scratch, step, &claim);
            assert_eq!(
                claim.value,
                evaluate(shape, &states(step + 1), &claim),
                "n {n}, step {step}"
            );
            let Claim {
                value,
                mu,
                point,
                weights,
            } = &claim;
            for x in std::iter::once(value).chain(mu).chain(point).chain(weights) {
                for limb in x.to_limbs() {
                    out.write_all(&limb.to_le_bytes()).unwrap();
                }
            }
        }
        let proof = ps.into_proof();
        out.write_all(&(proof.len() as u64).to_le_bytes()).unwrap();
        out.write_all(&proof).unwrap();
    }
    out.flush().unwrap();
}
