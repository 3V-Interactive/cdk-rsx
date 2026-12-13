use super::*;

mod paired;

/// Bytes used for the FORS roots or one layer of WOTS+C endpoints.
pub const WORKSPACE_BYTES: usize = CHAINS * N;
/// Every byte address is a valid start.
pub const WORKSPACE_ALIGN: usize = 1;

/// Exclusive access to intermediate public nodes for the current batch.
pub struct Workspace<'a> {
    nodes: &'a mut [Node; CHAINS],
}

/// Borrow the first [WORKSPACE_BYTES] initialized bytes, returning `None`
/// without writing or invoking `f` if short. The caller owns cleanup.
///
/// ```compile_fail
/// use cdk_rsx_crypto_lean_sphincs::{WORKSPACE_BYTES, with_workspace};
/// let mut bytes = [0; WORKSPACE_BYTES];
/// let escaped = with_workspace(&mut bytes, |work| work);
/// ```
pub fn with_workspace<R>(bytes: &mut [u8], f: impl FnOnce(&mut Workspace<'_>) -> R) -> Option<R> {
    let nodes = bytes.as_chunks_mut::<N>().0.first_chunk_mut::<CHAINS>()?;
    Some(f(&mut Workspace { nodes }))
}

/// Public intermediate values. The sixteen FORS roots and thirty-six WOTS+C
/// endpoints never overlap in time. Reuse after any verdict is safe.
pub struct VerifyScratch {
    nodes: [Node; CHAINS],
}

impl VerifyScratch {
    pub const fn new() -> Self {
        Self {
            nodes: [[0; N]; CHAINS],
        }
    }

    /// Check a signature with caller-provided scratch.
    pub fn verify(&mut self, pk: &PublicKey, message: &Message, sig: Signature<'_>) -> bool {
        self.workspace().check::<false, false>(pk, message, sig)
    }

    /// Experimental fixed-block Keccak path for short public inputs.
    pub fn verify_fixed(&mut self, pk: &PublicKey, message: &Message, sig: Signature<'_>) -> bool {
        self.workspace().check::<true, false>(pk, message, sig)
    }

    /// Pair independent FORS and WOTS+C hashes within this signature.
    pub fn verify_paired(&mut self, pk: &PublicKey, message: &Message, sig: Signature<'_>) -> bool {
        self.workspace().check::<true, true>(pk, message, sig)
    }

    fn workspace(&mut self) -> Workspace<'_> {
        Workspace {
            nodes: &mut self.nodes,
        }
    }
}

impl Workspace<'_> {
    /// Check exact public key, message and signature lengths. Reuse after
    /// either verdict, including early rejection, is safe.
    #[must_use]
    pub fn verify_bytes_paired(&mut self, pk: &[u8], message: &[u8], signature: &[u8]) -> bool {
        self.checked::<true, true>(pk, message, signature)
    }

    fn checked<const FIXED: bool, const PAIRED: bool>(
        &mut self,
        pk: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> bool {
        let (Ok(pk), Ok(message), Ok(signature)) = (
            PublicKey::from_bytes(pk),
            message.try_into(),
            Signature::from_bytes(signature),
        ) else {
            return false;
        };
        self.check::<FIXED, PAIRED>(&pk, message, signature)
    }

    fn check<const FIXED: bool, const PAIRED: bool>(
        &mut self,
        pk: &PublicKey,
        message: &Message,
        sig: Signature<'_>,
    ) -> bool {
        let seed = pk.seed();
        let (r, rest) = sig.0.split_first_chunk().unwrap();
        let (index, leaves) = message_digest(pk, message, r);
        let bottom = Key::at(index, 0);
        let (fors, mut layers) = rest.split_at(TREES * OPENING);
        let openings = fors.as_chunks::<OPENING>().0;
        if PAIRED {
            paired::fors(seed, bottom, &leaves, openings, &mut self.nodes[..TREES]);
        } else {
            for (c, opening) in openings.iter().enumerate() {
                let at = (c as u32) << FORS_HEIGHT | leaves[c];
                let (secret, path) = opening.split_at(N);
                let leaf = th::<FIXED>(seed, &bottom.address(FORS_TREE, 0, at), secret);
                self.nodes[c] = fold::<FIXED>(seed, bottom, FORS_TREE, at, leaf, path);
            }
        }
        let mut signed = th::<FIXED>(
            seed,
            &bottom.address(FORS_ROOTS, 0, 0),
            self.nodes[..TREES].as_flattened(),
        );
        for (layer, height) in HEIGHTS.into_iter().enumerate() {
            let key = Key::at(index, layer);
            let (counter, rest) = layers.split_first_chunk().unwrap();
            let Some(digits) = codeword(seed, key, &signed, counter) else {
                return false;
            };
            let (values, rest) = rest.split_at(CHAINS * N);
            let (path, next) = rest.split_at(height * N);
            layers = next;
            let values = values.as_chunks::<N>().0;
            if PAIRED {
                self.nodes.copy_from_slice(values);
                paired::chains(seed, key, digits, self.nodes);
            } else {
                for (i, start) in digits.into_iter().enumerate() {
                    let mut value = values[i];
                    for j in u32::from(start)..15 {
                        value = th::<FIXED>(seed, &key.address(CHAIN, i as u32, j), &value);
                    }
                    self.nodes[i] = value;
                }
            }
            let leaf = th::<FIXED>(seed, &key.address(WOTS_PK, 0, 0), self.nodes.as_flattened());
            signed = fold::<FIXED>(seed, key, TREE, key.leaf, leaf, path);
        }
        debug_assert!(layers.is_empty());
        signed == *pk.root()
    }
}

impl Default for VerifyScratch {
    fn default() -> Self {
        Self::new()
    }
}

fn fold<const FIXED: bool>(
    seed: &Node,
    key: Key,
    domain: u8,
    mut index: u32,
    mut node: Node,
    path: &[u8],
) -> Node {
    for (level, sibling) in path.as_chunks::<N>().0.iter().enumerate() {
        let pair = if index & 1 == 0 {
            [node, *sibling]
        } else {
            [*sibling, node]
        };
        index >>= 1;
        node = th::<FIXED>(
            seed,
            &key.address(domain, level as u32 + 1, index),
            pair.as_flattened(),
        );
    }
    node
}

/// One permutation for the 58-byte chain or 76-byte parent input.
/// Used only on public inputs. Keccak padding begins with 0x01.
pub(super) fn short_hash(seed: &Node, address: &[u8; 22], values: &[u8]) -> Node {
    let mut block = [0u8; 80];
    block[..N].copy_from_slice(seed);
    block[N..40].copy_from_slice(address);
    block[40..40 + values.len()].copy_from_slice(values);
    block[40 + values.len()] = 1;
    let mut state = [0u64; 25];
    for (lane, bytes) in state.iter_mut().zip(block.as_chunks::<8>().0) {
        *lane = u64::from_le_bytes(*bytes);
    }
    state[16] = 1 << 63;
    keccak::f1600(&mut state);
    let mut out = [0; N];
    out[..8].copy_from_slice(&state[0].to_le_bytes());
    out[8..16].copy_from_slice(&state[1].to_le_bytes());
    out[16..].copy_from_slice(&state[2].to_le_bytes()[..2]);
    out
}

/// Verify using local fixed-size scratch.
pub fn verify(pk: &PublicKey, message: &Message, signature: Signature<'_>) -> bool {
    VerifyScratch::new().verify(pk, message, signature)
}

/// Verify an exact-length public key, message and signature, rejecting trailing bytes.
pub fn verify_bytes(pk: &[u8], message: &[u8], signature: &[u8]) -> bool {
    VerifyScratch::new()
        .workspace()
        .checked::<false, false>(pk, message, signature)
}

/// Same byte contract and full checks with the fixed-block optimization candidate.
pub fn verify_bytes_fixed(pk: &[u8], message: &[u8], signature: &[u8]) -> bool {
    VerifyScratch::new()
        .workspace()
        .checked::<true, false>(pk, message, signature)
}

/// Verify one signature using paired Keccak for independent public hashes.
/// Enable `wasm-simd` and target `+simd128` for Wasm SIMD128 execution.
pub fn verify_bytes_paired(pk: &[u8], message: &[u8], signature: &[u8]) -> bool {
    VerifyScratch::new()
        .workspace()
        .checked::<true, true>(pk, message, signature)
}
