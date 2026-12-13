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
    const { assert!(STEPS.is_multiple_of(2) && STEPS / 2 >= 15 && CHAINS <= 256) };
    let mut schedule = [0u8; STEPS];
    let mut next = 0;
    for (i, &start) in digits.iter().enumerate() {
        let end = next + usize::from(15 - start);
        schedule[next..end].fill(i as u8);
        next = end;
    }
    debug_assert_eq!(next, STEPS);

    // Schedule only chain IDs. A chain straddling the midpoint runs in both
    // lanes at different times, always advancing its own current step and node.
    let (left, right) = schedule.split_at(STEPS / 2);
    for (&a, &b) in left.iter().zip(right) {
        let ids = [usize::from(a), usize::from(b)];
        let blocks = ids.map(|i| {
            let address = key.address(CHAIN, i as u32, u32::from(digits[i]));
            digits[i] += 1;
            input::<58>(seed, address, &nodes[i])
        });
        let [x, y] = hash(blocks);
        nodes[ids[0]] = x;
        nodes[ids[1]] = y;
    }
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
