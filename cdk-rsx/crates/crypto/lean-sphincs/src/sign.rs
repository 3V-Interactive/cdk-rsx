//! Deterministic leanSPHINCS signing. The pinned search rules are variable
//! time. Secret block inputs and sponge lanes are wiped explicitly.
use super::*;
use zeroize::{Zeroize, Zeroizing};

const KEPT_HEIGHT: usize = 10;
const LEAVES: usize = 1 << KEPT_HEIGHT;
const TOP: usize = HEIGHTS.len() - 1;
const WOTS_PRF: u8 = 5;
const FORS_PRF: u8 = 6;
const SURROGATE: u8 = 8;
const KEYS: u8 = 9;
const KEY_PREFIX: &[u8; N] = b"leanSPHINCS\0\0\0\0\0\0\x0a";
const _: () = {
    assert!(HEIGHTS[0] <= FORS_HEIGHT && HEIGHTS[1] <= FORS_HEIGHT);
    assert!(KEY_PREFIX[N - 1] as usize == KEPT_HEIGHT);
};

/// This algorithm tries at most 2^32 candidates per search. A caller must
/// never resume the search at a different starting point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SignError {
    RandomizerExhausted,
    CounterExhausted,
}

/// Caller-provided random seed, erased on drop. The caller owns its original copy.
pub struct SecretKey(Zeroizing<[u8; SECRET_KEY_SIZE]>);

/// Space for the complete kept subtree and its ancestor siblings.
/// Dropping the prepared key erases this buffer. No allocation is required.
pub struct SigningScratch {
    // Heap numbering within a fixed array. Leaves begin at LEAVES, root at 1.
    nodes: [Node; 2 * LEAVES],
    siblings: [Node; HEIGHTS[TOP] - KEPT_HEIGHT],
}

impl SigningScratch {
    pub const fn new() -> Self {
        Self {
            nodes: [[0; N]; 2 * LEAVES],
            siblings: [[0; N]; HEIGHTS[TOP] - KEPT_HEIGHT],
        }
    }

    fn clear(&mut self) {
        self.nodes.as_flattened_mut().zeroize();
        self.siblings.as_flattened_mut().zeroize();
    }
}

impl Default for SigningScratch {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SigningScratch {
    fn drop(&mut self) {
        self.clear();
    }
}

/// A prepared signing key borrows both its seed and its exclusive scratch.
/// The caller is responsible for enforcing [SIGNATURE_LIMIT] across all copies.
pub struct PreparedKey<'a> {
    secret: &'a SecretKey,
    prf: Zeroizing<[u8; 32]>,
    public: PublicKey,
    scratch: &'a mut SigningScratch,
}

impl Drop for PreparedKey<'_> {
    fn drop(&mut self) {
        self.scratch.clear();
    }
}

impl SecretKey {
    /// Import 32 independently random bytes. The SDK provides no RNG.
    pub fn from_seed(seed: &[u8; SECRET_KEY_SIZE]) -> Self {
        Self(Zeroizing::new(*seed))
    }

    /// Build the kept 1,024 leaves once and retain their authentication paths.
    pub fn prepare<'a>(&'a self, scratch: &'a mut SigningScratch) -> PreparedKey<'a> {
        let top = Key::at(0, TOP);
        let mut expanded = Sponge::new(
            &[KEY_PREFIX, &Key::at(0, 0).address(KEYS, 0, 0), &*self.0],
            0x1f,
        );
        let mut public = PublicKey([0; PUBLIC_KEY_SIZE]);
        expanded.read(&mut public.0[..N]);
        let mut prf = Zeroizing::new([0; 32]);
        expanded.read(&mut *prf);
        drop(expanded);
        let seed = public.seed();
        for (i, node) in scratch.nodes[LEAVES..].iter_mut().enumerate() {
            *node = self.wots_leaf(
                seed,
                Key {
                    leaf: i as u32,
                    ..top
                },
            );
        }
        for height in 1..=KEPT_HEIGHT {
            let width = LEAVES >> height;
            for i in 0..width {
                let left = 2 * (width + i);
                scratch.nodes[width + i] = th::<false>(
                    seed,
                    &top.address(TREE, height as u32, i as u32),
                    scratch.nodes[left..left + 2].as_flattened(),
                );
            }
        }
        self.secrets(seed, &top.address(SURROGATE, 0, 0))
            .read(scratch.siblings.as_flattened_mut());
        let mut root = scratch.nodes[1];
        for (i, sibling) in scratch.siblings.iter().enumerate() {
            let address = top.address(TREE, (KEPT_HEIGHT + 1 + i) as u32, 0);
            Sponge::new(&[seed, &address, &root, sibling], 0x01).read(&mut root);
        }
        public.0[N..].copy_from_slice(&root);
        PreparedKey {
            secret: self,
            public,
            prf,
            scratch,
        }
    }

    /// Generate the public key, then erase the temporary tree.
    pub fn public_key(&self, scratch: &mut SigningScratch) -> PublicKey {
        self.prepare(scratch).public_key()
    }

    /// Deterministic cold signing, including tree construction and erasure.
    pub fn sign(
        &self,
        scratch: &mut SigningScratch,
        message: &Message,
        out: &mut [u8; SIGNATURE_SIZE],
    ) -> Result<(), SignError> {
        self.prepare(scratch).sign(message, out)
    }

    fn secrets(&self, seed: &Node, address: &[u8; 22]) -> Sponge {
        Sponge::new(&[seed, address, &*self.0], 0x1f)
    }

    fn wots_leaf(&self, seed: &Node, key: Key) -> Node {
        let mut ends = Zeroizing::new([[0; N]; CHAINS]);
        #[cfg(all(feature = "wasm-simd", target_feature = "simd128"))]
        self.paired_endpoints(seed, key, &mut ends);
        #[cfg(not(all(feature = "wasm-simd", target_feature = "simd128")))]
        self.chains(seed, key, &[15; CHAINS], ends.as_flattened_mut());
        th::<false>(seed, &key.address(WOTS_PK, 0, 0), ends.as_flattened())
    }

    // Tree generation always needs all 15 steps, so two adjacent chain
    // starts from the same SHAKE stream can advance together. The address
    // uses big-endian u32 fields. Only the last byte of the step changes.
    #[cfg(any(test, all(feature = "wasm-simd", target_feature = "simd128")))]
    fn paired_endpoints(&self, seed: &Node, key: Key, ends: &mut [Node; CHAINS]) {
        use cdk_rsx_crypto_hash::keccak::keccak256x2_fixed;
        const { assert!(CHAINS.is_multiple_of(2)) };
        let mut stream = self.secrets(seed, &key.address(WOTS_PRF, 0, 0));
        let mut blocks = Zeroizing::new([[0; 58]; 2]);
        for (pair, dest) in ends.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            for (lane, block) in blocks.iter_mut().enumerate() {
                block[..N].copy_from_slice(seed);
                block[N..40].copy_from_slice(&key.address(CHAIN, (2 * pair + lane) as u32, 0));
                stream.read(&mut block[40..]);
            }
            for step in 0..15 {
                blocks[0][39] = step;
                blocks[1][39] = step;
                let hashes = Zeroizing::new(keccak256x2_fixed(blocks.each_ref()));
                blocks[0][40..].copy_from_slice(&hashes[0][..N]);
                blocks[1][40..].copy_from_slice(&hashes[1][..N]);
            }
            dest[0].copy_from_slice(&blocks[0][40..]);
            dest[1].copy_from_slice(&blocks[1][40..]);
        }
    }

    // Only the requested positions leave this function, never all chain starts.
    fn chains(&self, seed: &Node, key: Key, digits: &[u8; CHAINS], out: &mut [u8]) {
        let mut stream = self.secrets(seed, &key.address(WOTS_PRF, 0, 0));
        let mut value = Zeroizing::new([0; N]);
        for (i, dest) in out.as_chunks_mut::<N>().0.iter_mut().enumerate() {
            stream.read(&mut *value);
            for j in 0..u32::from(digits[i]) {
                let a = key.address(CHAIN, i as u32, j);
                secret_step(seed, &a, &mut value);
            }
            dest.copy_from_slice(&*value);
        }
    }
}

impl PreparedKey<'_> {
    pub fn public_key(&self) -> PublicKey {
        self.public
    }

    /// Produce the canonical deterministic signature. Never sign more than
    /// [SIGNATURE_LIMIT] distinct messages under one key. On error, wipe output.
    pub fn sign(&self, message: &Message, out: &mut [u8; SIGNATURE_SIZE]) -> Result<(), SignError> {
        let result = self.sign_inner(message, out);
        if result.is_err() {
            out.zeroize();
        }
        result
    }

    fn randomizer(
        &self,
        message: &Message,
        r: &mut Node,
    ) -> Result<(u32, [u32; TREES]), SignError> {
        let mut candidate = Zeroizing::new([0; N]);
        let mut digest = Zeroizing::new([0; 24]);
        Sponge::new(&[&*self.prf, self.public.seed(), FRAME, message], 0x01).read(&mut *candidate);
        for _ in 0..=u32::MAX {
            Sponge::new(&[&*candidate, self.public.as_bytes(), FRAME, message], 0x01)
                .read(&mut *digest);
            let (index, leaves) = digest_fields(&digest);
            if Key::at(index, TOP).leaf < LEAVES as u32 {
                *r = *candidate;
                return Ok((index, leaves));
            }
            // Big-endian increment modulo 2^144, without an early carry exit.
            let mut carry = 1;
            for byte in candidate.iter_mut().rev() {
                let (sum, overflow) = byte.overflowing_add(carry);
                *byte = sum;
                carry = u8::from(overflow);
            }
        }
        Err(SignError::RandomizerExhausted)
    }

    fn sign_inner(
        &self,
        message: &Message,
        out: &mut [u8; SIGNATURE_SIZE],
    ) -> Result<(), SignError> {
        let seed = self.public.seed();
        let (r, rest) = out.split_first_chunk_mut().unwrap();
        let (index, leaves) = self.randomizer(message, r)?;
        let (fors, mut layers) = rest.split_at_mut(TREES * OPENING);
        let mut signed = self.fors(Key::at(index, 0), leaves, fors);
        for (layer, height) in HEIGHTS.into_iter().enumerate() {
            let key = Key::at(index, layer);
            let (counter, rest) = layers.split_first_chunk_mut::<4>().unwrap();
            let (values, rest) = rest.split_at_mut(CHAINS * N);
            let (path, next) = rest.split_at_mut(height * N);
            layers = next;
            // Each WOTS+C key must open the first admissible codeword only.
            let (c, digits) = (0..=u32::MAX)
                .find_map(|c| {
                    codeword(seed, key, &signed, &c.to_be_bytes()).map(|digits| (c, digits))
                })
                .ok_or(SignError::CounterExhausted)?;
            *counter = c.to_be_bytes();
            self.secret.chains(seed, key, &digits, values);
            if layer == TOP {
                let mut at = LEAVES + key.leaf as usize;
                let (kept, upper) = path.split_at_mut(KEPT_HEIGHT * N);
                for node in kept.as_chunks_mut::<N>().0 {
                    node.copy_from_slice(&self.scratch.nodes[at ^ 1]);
                    at >>= 1;
                }
                upper.copy_from_slice(self.scratch.siblings.as_flattened());
            } else {
                signed = subtree(seed, key, TREE, key.leaf, path, |leaf| {
                    self.secret.wots_leaf(seed, Key { leaf, ..key })
                });
            }
        }
        debug_assert!(layers.is_empty());
        Ok(())
    }

    fn fors(&self, key: Key, leaves: [u32; TREES], out: &mut [u8]) -> Node {
        let seed = self.public.seed();
        let mut roots = [[0; N]; TREES];
        for (c, opening) in out.as_chunks_mut::<OPENING>().0.iter_mut().enumerate() {
            let base = (c as u32) << FORS_HEIGHT;
            let target = base | leaves[c];
            let mut stream = self.secret.secrets(seed, &key.address(FORS_PRF, 0, base));
            let (secret, path) = opening.split_at_mut(N);
            let mut value = Zeroizing::new([0; N]);
            roots[c] = subtree(seed, key, FORS_TREE, target, path, |index| {
                stream.read(&mut *value);
                if index == target {
                    secret.copy_from_slice(&*value);
                }
                secret_step(seed, &key.address(FORS_TREE, 0, index), &mut value);
                *value
            });
        }
        th::<false>(seed, &key.address(FORS_ROOTS, 0, 0), roots.as_flattened())
    }
}

// Streaming treehash. At most one left child per height is live. For FORS
// the high bits of target carry the tree number through every address.
fn subtree(
    seed: &Node,
    key: Key,
    domain: u8,
    target: u32,
    path: &mut [u8],
    mut leaf: impl FnMut(u32) -> Node,
) -> Node {
    let path = path.as_chunks_mut::<N>().0;
    let width = 1 << path.len();
    let base = target & !(width - 1);
    let mut left = [[0; N]; FORS_HEIGHT];
    for i in base..base + width {
        let mut index = i;
        let mut node = leaf(i);
        for (height, dest) in path.iter_mut().enumerate() {
            if index == (target >> height) ^ 1 {
                *dest = node;
            }
            if index & 1 == 0 {
                left[height] = node;
                break;
            }
            index >>= 1;
            node = th::<false>(
                seed,
                &key.address(domain, height as u32 + 1, index),
                [left[height], node].as_flattened(),
            );
        }
        if i == base + width - 1 {
            return node;
        }
    }
    unreachable!()
}

// All chain steps and FORS leaves are a single 58-byte Keccak input.
// Load the secret directly into wipe-on-drop lanes, without staging it
// in a second 136-byte buffer on every permutation.
fn secret_step(seed: &Node, address: &[u8; 22], value: &mut Node) {
    let mut prefix = [0u8; 40];
    prefix[..N].copy_from_slice(seed);
    prefix[N..].copy_from_slice(address);
    let mut lanes = Zeroizing::new([0u64; 25]);
    for (lane, bytes) in lanes.iter_mut().zip(prefix.as_chunks::<8>().0) {
        *lane = u64::from_le_bytes(*bytes);
    }
    lanes[5] = u64::from_le_bytes(value[..8].try_into().unwrap());
    lanes[6] = u64::from_le_bytes(value[8..16].try_into().unwrap());
    lanes[7] = u64::from(u16::from_le_bytes([value[16], value[17]])) | (1 << 16);
    lanes[16] = 1 << 63;
    keccak::f1600(&mut lanes);
    value[..8].copy_from_slice(&lanes[0].to_le_bytes());
    value[8..16].copy_from_slice(&lanes[1].to_le_bytes());
    value[16..].copy_from_slice(&lanes[2].to_le_bytes()[..2]);
}

// Secret inputs to SHAKE256 and Keccak-256 all fit in one rate block.
// Keep the absorb block, lanes and unconsumed XOF bytes in wiped storage.
struct Sponge {
    lanes: Zeroizing<[u64; 25]>,
    position: usize,
}

impl Sponge {
    fn new(parts: &[&[u8]], suffix: u8) -> Self {
        let mut block = Zeroizing::new([0u8; 136]);
        let mut offset = 0;
        for part in parts {
            block[offset..offset + part.len()].copy_from_slice(part);
            offset += part.len();
        }
        block[offset] = suffix;
        block[135] |= 0x80;
        let mut lanes = Zeroizing::new([0u64; 25]);
        for (lane, bytes) in lanes.iter_mut().zip(block.as_chunks::<8>().0) {
            *lane = u64::from_le_bytes(*bytes);
        }
        keccak::f1600(&mut lanes);
        Self { lanes, position: 0 }
    }

    fn read(&mut self, out: &mut [u8]) {
        for byte in out {
            if self.position == 136 {
                keccak::f1600(&mut self.lanes);
                self.position = 0;
            }
            *byte = (self.lanes[self.position / 8] >> (8 * (self.position % 8))) as u8;
            self.position += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_endpoints_match_all_streamed_chains() {
        let seed = [0x9b; N];
        let secret = SecretKey::from_seed(&[0x5c; SECRET_KEY_SIZE]);
        for layer in 0..HEIGHTS.len() {
            for index in [0, 0x412_3579, 0xfff_ffff] {
                let key = Key::at(index, layer);
                let mut expected = Zeroizing::new([[0; N]; CHAINS]);
                let mut actual = Zeroizing::new([[0; N]; CHAINS]);
                secret.chains(&seed, key, &[15; CHAINS], expected.as_flattened_mut());
                secret.paired_endpoints(&seed, key, &mut actual);
                assert!(expected == actual);
            }
        }
    }

    #[test]
    fn fixed_secret_step_matches_streamed_and_public_hash() {
        let seed = [0x9b; N];
        for i in 0..256 {
            let address = Key::at(i * 1031, (i as usize) % 3).address(CHAIN, i % 36, i % 15);
            let mut value = core::array::from_fn(|b| (b as u32 * 33 + i) as u8);
            let expected = th::<false>(&seed, &address, &value);
            let mut streamed = [0; N];
            Sponge::new(&[&seed, &address, &value], 0x01).read(&mut streamed);
            secret_step(&seed, &address, &mut value);
            assert_eq!(streamed, expected);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn prepared_key_drop_clears_entire_tree() {
        let key = SecretKey::from_seed(&[0x87; 32]);
        let mut scratch = SigningScratch::new();
        let prepared = key.prepare(&mut scratch);
        assert!(prepared.scratch.nodes[LEAVES] != [0; N]);
        assert!(prepared.scratch.siblings[0] != [0; N]);
        drop(prepared);
        assert_eq!(scratch.nodes, [[0; N]; 2 * LEAVES]);
        assert_eq!(scratch.siblings, [[0; N]; HEIGHTS[TOP] - KEPT_HEIGHT]);
    }
}
