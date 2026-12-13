// Append only to keccak_gkr/src/prover.rs for a dedicated release test run.
// Point the bucket Product and Skip reductions at probe::reduce for this run.
#[cfg(test)]
mod probe {
    use super::*;
    use primitives::hash::STATE_LANES;
    use rand::{Rng, SeedableRng, rngs::StdRng};
    use std::{hint::black_box, time::Instant};

    const GRAIN: usize = 1;

    // Change only the number of consecutive blocks per pool item. Preserve a short last item.
    pub(super) fn reduce<S: Send, A: Send>(
        count: usize,
        scratch: impl Fn() -> S + Sync,
        init: impl Fn() -> A + Sync,
        fold: impl Fn(&mut S, &mut A, usize) + Sync,
        merge: impl Fn(A, A) -> A,
    ) -> A {
        parallel::map_reduce_with_state(
            count.div_ceil(GRAIN),
            scratch,
            init,
            |s, a, chunk| {
                for task in chunk * GRAIN..((chunk + 1) * GRAIN).min(count) {
                    fold(s, a, task);
                }
            },
            merge,
        )
    }

    fn measure<T>(name: &str, iters: usize, mut run: impl FnMut() -> T) {
        let start = Instant::now();
        for _ in 0..iters {
            black_box(run());
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / iters as f64;
        eprint!(" {name} {us:.2}");
    }

    #[test]
    #[ignore]
    fn screen() {
        let threads = std::env::var("GKR_THREADS").unwrap().parse().unwrap();
        parallel::set_num_threads(threads);
        let mut rng = StdRng::seed_from_u64(42);
        let n = 29_867;
        let inputs = (0..n).map(|_| rng.random()).collect::<Vec<[u64; STATE_LANES]>>();
        let shape = Shape::new(n, 12);
        let mut committed = vec![primitives::field::F64(0); 1 << shape.stack_log()];
        let witness = Witness::generate_over(shape, &inputs, &mut committed);
        let layer = Layer {
            witness: &witness,
            rounds: vec![7, 19],
        };
        let weights = (0..BITS).map(|_| rng.random()).collect();
        let claim = crate::protocol::first_claim(
            shape,
            &(0..4).map(|_| rng.random()).collect::<Vec<_>>(),
            (0..shape.y_vars()).map(|_| rng.random()).collect(),
            weights,
        );
        let s = rng.random();
        let field = PowerField::new(s).unwrap();
        let polys = claim.weights.iter().map(|&w| field.to_poly(w)).collect::<Vec<_>>();
        let mut skip = SkipBlock::new(&polys);
        let groups = Groups::new(&claim.weights);
        let payloads = vec![std::array::from_fn(|_| Part(rng.random())); PACKS / PART];
        let mut rows = [Part::ZERO; 128];
        let product = || layer.pack_products_buckets(black_box(&claim));
        let mixed = || layer.skip_sums(black_box(&claim), &polys, &field, s, &[F128::ZERO; GROUP]);
        let expected = (product(), mixed());
        // Compare both complete vectors across layouts and grains before interpreting timings.
        let bytes = expected
            .0
            .iter()
            .flatten()
            .chain(&expected.1)
            .flat_map(|x| x.to_limbs())
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        std::fs::write(std::env::var_os("GKR_DUMP").unwrap(), bytes).unwrap();
        for i in 0..6 {
            eprint!("pass {i}");
            if threads == 1 {
                measure("weights", 100, || groups_for(&layer, black_box(&claim)));
                measure("scratch", 100, || {
                    (
                        vec![[Part::ZERO; BITS]; PACKS / PART],
                        vec![[Part::ZERO; 128]; PACKS / PART],
                        vec![F128Unreduced::ZERO; PAYLOAD_BITS],
                    )
                });
                measure("rows", 100, || {
                    for p in &payloads {
                        groups.add_rows(black_box(p), black_box(&mut rows));
                        black_box(&rows);
                    }
                });
                measure("skip_scratch", 100, || SkipBlock::new(black_box(&polys)));
                measure("skip_block", 50, || {
                    skip.run(black_box(layer.block(0).2));
                    black_box(&skip);
                });
            }
            measure("product", 2, product);
            measure("skip", 2, mixed);
            eprintln!();
            assert!(expected == (product(), mixed()));
        }
    }

    fn groups_for(layer: &Layer<'_>, claim: &Claim) -> (Vec<F128>, Groups) {
        (
            layer.task_weights(&eq_table(&claim.point[SKIP + 1..])),
            Groups::new(&claim.weights),
        )
    }
}
