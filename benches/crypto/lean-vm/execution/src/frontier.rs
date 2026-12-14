// Adapted from leanEthereum/leanVM 05d8a464, verifier/src/transcript.rs.
// A checked aggregate needs the opened rows, but never a recursion witness.
// Keep one Merkle frontier in the idle opening table. The packed rows
// themselves remain borrowed from the proof, in reverse token order.
use crate::hash::keccak_hash;

const QUERIES: usize = 112;
const WORDS: usize = 64;
const _: () = assert!(QUERIES * (8 + 32) <= crate::Opening::BYTES);

pub(crate) enum Rows<'a> {
    Recorded(Vec<Vec<K>>),
    Borrowed {
        positions: Vec<u64>,
        packed: &'a [u8],
        row_words: usize,
        leaf_words: usize,
    },
}

impl Rows<'_> {
    // Preserve the sampler's order and multiplicity, including repeated
    // queries. The caller applies WHIR's original K-to-E lane ordering.
    pub(crate) fn lanes(
        &self,
        index: usize,
        query: u64,
        convert: impl FnOnce(&[K]) -> Vec<E>,
    ) -> Vec<E> {
        match self {
            Self::Recorded(rows) => convert(&rows[index]),
            Self::Borrowed {
                positions,
                packed,
                row_words,
                leaf_words,
            } => {
                let rank = positions.binary_search(&query).expect("sampled position");
                let end = packed.len() - rank * row_words * 8;
                let mut leaf = [K::ZERO; WORDS];
                let row = &packed[end - row_words * 8..end];
                for (out, &word) in leaf[leaf_words - row_words..]
                    .iter_mut()
                    .zip(row.as_chunks().0)
                {
                    *out = K(u64::from_le_bytes(word));
                }
                convert(&leaf[..*leaf_words])
            }
        }
    }
}

impl<'a> Transcript<'a> {
    pub(crate) fn rows(
        &mut self,
        root: Digest,
        length: u64,
        queries: &[u64],
        row_words: usize,
        leaf_words: usize,
    ) -> Result<Rows<'a>, VerifierError> {
        if self.frontier.is_none() {
            return self
                .merkle(root, length, queries, row_words, leaf_words)
                .map(Rows::Recorded);
        }
        let height = log2_strict(length)?;
        require(
            self.checked
                && (1..=QUERIES).contains(&queries.len())
                && row_words <= leaf_words
                && leaf_words <= WORDS
                && queries.iter().all(|&q| q < length),
            VerifierError::WhirShape,
        )?;
        let mut positions = queries.to_vec();
        positions.sort_unstable();
        positions.dedup();
        let mut count = positions.len();
        let packed = self.back(8 * row_words * count)?;
        let table = self.frontier.as_mut().unwrap();
        let (indices, space) = table.weights().as_flattened_mut().split_at_mut(QUERIES);
        let hashes: &mut [[u8; 32]] = bytemuck::cast_slice_mut(&mut space[..4 * QUERIES]);
        let mut leaf = [0; 8 * WORDS];
        for (i, &position) in positions.iter().enumerate() {
            let end = packed.len() - 8 * row_words * i;
            leaf[8 * (leaf_words - row_words)..8 * leaf_words]
                .copy_from_slice(&packed[end - 8 * row_words..end]);
            indices[i] = position;
            hashes[i] = keccak_hash(&leaf[..8 * leaf_words]).0;
        }
        // Sorted unique nodes keep siblings adjacent. Emit one parent for
        // every one or two nodes consumed, so writes never overtake reads.
        for _ in 0..height {
            let mut read = 0;
            let mut write = 0;
            while read < count {
                let index = indices[read];
                let node = hashes[read];
                read += 1;
                let sibling = if read < count && indices[read] == index ^ 1 {
                    read += 1;
                    hashes[read - 1]
                } else {
                    let end = self
                        .proof
                        .len()
                        .checked_sub(32)
                        .ok_or(VerifierError::ProofExhausted)?;
                    let (rest, bytes) = self.proof.split_at(end);
                    self.proof = rest;
                    bytes.try_into().unwrap()
                };
                indices[write] = index >> 1;
                hashes[write] = if index % 2 == 0 {
                    hash_pair(&node, &sibling)
                } else {
                    hash_pair(&sibling, &node)
                }
                .0;
                write += 1;
            }
            count = write;
        }
        require(
            count == 1 && hashes[0] == root.0,
            VerifierError::MerkleRootMismatch,
        )?;
        Ok(Rows::Borrowed {
            positions,
            packed,
            row_words,
            leaf_words,
        })
    }
}

#[cfg(test)]
mod frontier_tests {
    use super::*;
    use crate::{MAX_STACKED_LOG, MIN_STACKED_LOG, Opening, whir_queries};

    #[test]
    fn all_rate_two_shapes_fit_and_overflow_fails_before_reading() {
        for log in MIN_STACKED_LOG..=MAX_STACKED_LOG {
            assert!(
                whir_queries(log, 2)
                    .unwrap()
                    .iter()
                    .all(|&count| count <= QUERIES)
            );
        }
        let mut storage = vec![u64::MAX; Opening::BYTES / 8];
        let digest = Digest([0; 32]);
        let mut transcript = Transcript::new(&[], digest, digest, true);
        transcript.frontier = Opening::from_bytes(bytemuck::cast_slice_mut(&mut storage));
        for (queries, row, leaf) in [
            (&[0; QUERIES + 1][..], 1, 1),
            (&[0][..], 1, WORDS + 1),
            (&[0], 2, 1),
        ] {
            assert!(matches!(
                transcript.rows(digest, 2, queries, row, leaf),
                Err(VerifierError::WhirShape)
            ));
        }
        assert!(storage.iter().all(|&v| v == u64::MAX));
    }

    #[test]
    fn borrowed_rows_match_recording_for_repeated_and_adjacent_queries() {
        // Queries at leaves 0, 1 and 3 consume only sibling 2. Level
        // one consumes no proof bytes. The tokens are read from the back.
        let leaves = [11u64, 13, 17, 19].map(|x| hash_leaf(&[K(0), K(x)]));
        let pair = |i: usize| hash_pair(&leaves[i].0, &leaves[i + 1].0);
        let root = hash_pair(&pair(0).0, &pair(2).0);
        let mut proof = leaves[2].0.to_vec();
        for word in [19u64, 13, 11] {
            proof.extend(word.to_le_bytes());
        }
        let mut storage = vec![u64::MAX; Opening::BYTES / 8];
        let mut open = |bytes: &[u8], compact: bool| {
            let mut transcript = Transcript::new(bytes, root, root, true);
            if compact {
                transcript.frontier = Opening::from_bytes(bytemuck::cast_slice_mut(&mut storage));
            }
            let queries = [3, 0, 1, 0, 3];
            let rows = transcript.rows(root, 4, &queries, 1, 2)?;
            let result = queries
                .iter()
                .enumerate()
                .map(|(i, &q)| rows.lanes(i, q, |row| row.iter().copied().map(E::from).collect()))
                .collect::<Vec<_>>();
            let read = transcript.finish()?;
            assert_eq!(read.openings.is_empty(), compact);
            Ok::<_, VerifierError>(result)
        };
        let expected = open(&proof, false).unwrap();
        for i in 0..proof.len() {
            proof[i] ^= 1;
            assert_eq!(open(&proof, true), Err(VerifierError::MerkleRootMismatch));
            proof[i] ^= 1;
            assert_eq!(open(&proof[..i], true), Err(VerifierError::ProofExhausted));
        }
        assert_eq!(open(&proof, true).unwrap(), expected);
        proof.insert(0, 0);
        assert_eq!(open(&proof, true), Err(VerifierError::ProofNotConsumed));
    }
}
