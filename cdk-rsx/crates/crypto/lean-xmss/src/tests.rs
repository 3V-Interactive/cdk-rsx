extern crate std;
use super::*;

const KAT: &[u8; 1966] = include_bytes!("../tests/vectors/known.kat");

fn parse(bytes: &[u8]) -> Input<'_> {
    Input::parse(&bytes[..36], &bytes[36..72], &bytes[72..]).unwrap()
}

#[test]
fn midpoint_crossings_keep_chain_order() {
    fn assign(positions: &mut [u8], mut steps: usize) {
        for position in positions {
            let count = steps.min(3);
            *position = LAST - count as u8;
            steps -= count;
        }
        assert_eq!(steps, 0);
    }
    let input = parse(KAT);
    for split in 0..=3 {
        // Exactly 'split' steps of chain 12 in the first half, the rest
        // in the second. Other chains include zero-step and three-step runs.
        let mut positions = [0; CHAINS];
        let before = STEPS / 2 - split;
        assign(&mut positions[..12], before);
        assign(&mut positions[13..], STEPS - before - 3);
        let mut scalar = Chains::new(&input, positions);
        let mut paired = Chains::new(&input, positions);
        scalar.finish::<false>();
        paired.finish::<true>();
        assert_eq!(paired.positions, [LAST; CHAINS]);
        assert_eq!(paired.block, scalar.block);
    }
}

#[test]
fn wrong_sums_really_do_recover_the_right_root() {
    let bad: &[u8; 2628] = include_bytes!("../tests/vectors/wrong-sums.kat");
    for (replacement, sum) in bad.as_chunks::<1314>().0.iter().zip([146, 148]) {
        let mut record = *KAT;
        record[76..1390].copy_from_slice(replacement);
        let input = parse(&record);
        let hash = keccak256_fixed(&input.digest_input());
        let mut positions = [0; CHAINS];
        for (byte, group) in hash.iter().zip(positions.as_chunks_mut::<4>().0) {
            group.copy_from_slice(&[byte >> 6, byte >> 4 & 3, byte >> 2 & 3, byte & 3]);
        }
        assert_eq!(
            positions.iter().copied().map(usize::from).sum::<usize>(),
            sum
        );
        assert!(codeword(hash).is_none());
        // Only this test bypasses admission. Paired scheduling requires sum 147.
        assert!(recover::<false>(&input, positions));
    }
}

#[test]
#[ignore = "set LEAN_XMSS_TRACE to the pinned generator's trace output"]
fn byte_for_byte_upstream() {
    const ROW: usize = 1966 + 32 + CHAINS + CHAINS * N + (HEIGHT + 1) * N + 1;
    let data = std::fs::read(std::env::var_os("LEAN_XMSS_TRACE").unwrap()).unwrap();
    let (rows, rest) = data.as_chunks::<ROW>();
    assert!(!rows.is_empty() && rest.is_empty());
    for (i, row) in rows.iter().enumerate() {
        let (record, rest) = row.split_at(1966);
        let (digest, rest) = rest.split_at(32);
        let (digits, rest) = rest.split_at(CHAINS);
        let (ends, rest) = rest.split_at(CHAINS * N);
        let (&verdict, path) = rest.split_last().unwrap();
        let input = parse(record);
        let hash = keccak256_fixed(&input.digest_input());
        assert_eq!(hash, digest, "digest {i}");
        let positions = codeword(hash).unwrap();
        assert_eq!(positions, digits, "codeword {i}");

        let mut scalar = Chains::new(&input, positions);
        let mut paired = Chains::new(&input, positions);
        scalar.finish::<false>();
        paired.finish::<true>();
        assert_eq!(&scalar.block[PREFIX..], ends, "scalar endpoints {i}");
        assert_eq!(&paired.block[PREFIX..], ends, "paired endpoints {i}");

        let mut node = truncate(keccak256_fixed(&scalar.block));
        assert_eq!(node, &path[..N], "leaf {i}");
        for (j, expected) in path[N..].as_chunks::<N>().0.iter().enumerate() {
            node = truncate(keccak256_fixed(&input.parent_input(j + 1, node)));
            assert_eq!(node, *expected, "record {i}, path {j}");
        }
        assert_eq!(u8::from(node == *input.root), verdict, "verdict {i}");
    }
}
