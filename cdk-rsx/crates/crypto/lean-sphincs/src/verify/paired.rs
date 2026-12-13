//! Independent public hashes within a single signature.
use super::*;
use cdk_rsx_crypto_hash::keccak::keccak256x2_fixed;

#[inline]
fn input<const LEN: usize>(seed: &Node, address: [u8; 22], values: &[u8]) -> [u8; LEN] {
    let mut block = [0; LEN];
    block[..N].copy_from_slice(seed);
    block[N..40].copy_from_slice(&address);
    block[40..].copy_from_slice(values);
    block
}

#[inline]
fn hash<const LEN: usize>(blocks: [[u8; LEN]; 2]) -> [Node; 2] {
    keccak256x2_fixed(blocks.each_ref()).map(truncate)
}

pub(super) fn fors(
    seed: &Node,
    key: Key,
    leaves: &[u32; TREES],
    openings: &[[u8; OPENING]],
    roots: &mut [Node],
) {
    const { assert!(TREES.is_multiple_of(2)) };
    for i in (0..TREES).step_by(2) {
        let mut at = [i, i + 1].map(|c| (c as u32) << FORS_HEIGHT | leaves[c]);
        let mut nodes = hash([0, 1].map(|lane| {
            let address = key.address(FORS_TREE, 0, at[lane]);
            input::<58>(seed, address, &openings[i + lane][..N])
        }));
        for height in 1..=FORS_HEIGHT {
            nodes = hash([0, 1].map(|lane| {
                let sibling = openings[i + lane].as_chunks::<N>().0[height];
                let children = if at[lane] & 1 == 0 {
                    [nodes[lane], sibling]
                } else {
                    [sibling, nodes[lane]]
                };
                at[lane] >>= 1;
                let address = key.address(FORS_TREE, height as u32, at[lane]);
                input::<76>(seed, address, children.as_flattened())
            }));
        }
        roots[i..i + 2].copy_from_slice(&nodes);
    }
}

pub(super) fn chains(seed: &Node, key: Key, mut digits: [u8; CHAINS], nodes: &mut [Node; CHAINS]) {
    // The checked digit sum fixes the total at 200 steps. Each chain occupies
    // at most 15 consecutive slots, so slots 100 apart are always independent.
    const STEPS: usize = 15 * CHAINS - TARGET_SUM as usize;
    const { assert!(STEPS.is_multiple_of(2) && STEPS / 2 >= 15) };
    // Visit runs of adjacent steps without expanding their chain IDs. The
    // second lane starts at the midpoint. For a chain crossing it, b runs
    // first from the original step, leaving its reserved suffix for a.
    let mut skip = STEPS / 2;
    let mut a = 0;
    for b in 0..CHAINS {
        let reserved = skip.min(usize::from(15 - digits[b]));
        skip -= reserved;
        let end = 15 - reserved as u8;
        while digits[b] < end {
            while digits[a] == 15 {
                a += 1;
            }
            debug_assert!(a < b);
            let rounds = (15 - digits[a]).min(end - digits[b]);
            let mut blocks =
                [a, b].map(|i| input::<58>(seed, key.address(CHAIN, i as u32, 0), &nodes[i]));
            for j in 0..rounds {
                // Only the low byte of each big-endian step word changes.
                blocks[0][39] = digits[a] + j;
                blocks[1][39] = digits[b] + j;
                let [x, y] = keccak256x2_fixed(blocks.each_ref());
                blocks[0][40..].copy_from_slice(&x[..N]);
                blocks[1][40..].copy_from_slice(&y[..N]);
            }
            nodes[a].copy_from_slice(&blocks[0][40..]);
            nodes[b].copy_from_slice(&blocks[1][40..]);
            digits[a] += rounds;
            digits[b] += rounds;
        }
    }
    debug_assert_eq!(digits, [15; CHAINS]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_midpoint_split_matches_scalar_endpoints() {
        let seed = [0x82; N];
        let key = Key::at(0xa32_86cb, 1);
        for split in 0..=15 {
            // 100 - split hashes before chain seven, then 15 hashes for
            // that chain and 85 + split after it. Include zero-step chains.
            let mut digits = [15; CHAINS];
            digits[..15].fill(0);
            digits[5..10].copy_from_slice(&[5, split, 0, 15 - split, 5]);
            let mut nodes = core::array::from_fn(|i| [i as u8; N]);
            let mut expected = nodes;
            for (i, value) in expected.iter_mut().enumerate() {
                for step in u32::from(digits[i])..15 {
                    *value = th::<false>(&seed, &key.address(CHAIN, i as u32, step), value);
                }
            }
            chains(&seed, key, digits, &mut nodes);
            assert_eq!(nodes, expected, "split {split}");
        }
    }

    #[test]
    fn opposite_fors_paths_match_scalar_roots() {
        let seed = [0x36; N];
        let key = Key::at(0xfff_ffff, 0);
        let leaves = core::array::from_fn(|i| if i % 2 == 0 { 0 } else { 1023 });
        let openings: [_; TREES] =
            core::array::from_fn(|i| core::array::from_fn(|j| (i * OPENING + j) as u8));
        let mut roots = [[0; N]; TREES];
        fors(&seed, key, &leaves, &openings, &mut roots);
        for (i, opening) in openings.iter().enumerate() {
            let at = (i as u32) << FORS_HEIGHT | leaves[i];
            let (secret, path) = opening.split_at(N);
            let leaf = th::<false>(&seed, &key.address(FORS_TREE, 0, at), secret);
            assert_eq!(
                roots[i],
                fold::<false>(&seed, key, FORS_TREE, at, leaf, path)
            );
        }
    }
}
