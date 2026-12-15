// Adapted from leanEthereum/leanVM 05d8a464, verifier/src/keccak.rs.
// Generate the permuted product directly in the idle opening table. The
// previous layer's claim has already been checked. The returned weights
// belong to the next layer and outlive this temporary borrow.
fn transpose_in(scratch: &mut crate::Opening<'_>, lanes: &[E; STATE_LANES], eq_z: &[E]) -> Vec<E> {
    const COLUMNS: usize = 5 * 64;
    const _: () = assert!((BITS + COLUMNS) * 16 <= crate::Opening::BYTES);
    let (g, rest) = scratch.weights().split_at_mut(BITS);
    let columns = &mut rest[..COLUMNS];
    columns.fill([0, 0]);
    for lane in 0..STATE_LANES {
        let factor = lanes[KECCAK_PI[lane]];
        for z in 0..64 {
            let weight = factor * eq_z[(z + KECCAK_RHO[lane] as usize) % 64];
            g[64 * lane + z] = [weight.c0, weight.c1];
            let column = &mut columns[64 * (lane % 5) + z];
            column[0] ^= weight.c0;
            column[1] ^= weight.c1;
        }
    }
    let field = |[lo, hi]: [u64; 2]| E::new(lo, hi);
    (0..BITS)
        .map(|j| {
            let (x, z) = (j / 64 % 5, j % 64);
            field(g[j])
                + field(columns[64 * ((x + 1) % 5) + z])
                + field(columns[64 * ((x + 4) % 5) + (z + 1) % 64])
        })
        .collect()
}

#[test]
fn dirty_transpose_matches_original() {
    let mut storage = vec![u64::MAX; crate::Opening::BYTES / 8];
    let mut scratch = crate::Opening::from_bytes(bytemuck::cast_slice_mut(&mut storage)).unwrap();
    let mut seed = 41_u64;
    let mut sample = |_| {
        seed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(1);
        E::new(seed, seed.rotate_left(11))
    };
    for _ in 0..5 {
        let lanes: [_; STATE_LANES] = std::array::from_fn(&mut sample);
        let eq_z: [_; 64] = std::array::from_fn(&mut sample);
        let weights: Vec<E> = (0..BITS).map(|j| lanes[j / 64] * eq_z[j % 64]).collect();
        assert_eq!(
            transpose_in(&mut scratch, &lanes, &eq_z),
            linear_transpose(&weights)
        );
    }
}
