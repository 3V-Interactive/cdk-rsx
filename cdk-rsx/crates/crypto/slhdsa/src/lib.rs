//! Pure SLH-DSA-SHAKE-128s (FIPS 205). Verification uses public inputs only.
//! Enable `signing` for key generation and signing with caller-supplied entropy.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_hash::keccak::{shake256_fixed, shake256x2_fixed};
use sha3::{
    Shake256,
    digest::{ExtendableOutput, Update},
};

pub const PUBLIC_KEY_BYTES: usize = 32;
pub const SIGNATURE_BYTES: usize = 7856;
pub const MAX_CONTEXT_BYTES: usize = u8::MAX as usize;
pub type Signature = [u8; SIGNATURE_BYTES];

#[cfg(feature = "signing")]
mod sign;
#[cfg(feature = "signing")]
pub use sign::*;

const N: usize = 16;
const FORS_TREES: usize = 14;
const FORS_HEIGHT: usize = 12;
const LAYERS: usize = 7;
const XMSS_HEIGHT: usize = 9;
const WOTS_LEN: usize = 35;
const FORS_BLOCKS: usize = FORS_TREES * (FORS_HEIGHT + 1);
const LAYER_BLOCKS: usize = WOTS_LEN + XMSS_HEIGHT;
const _: () = assert!(SIGNATURE_BYTES == N * (1 + FORS_BLOCKS + LAYERS * LAYER_BLOCKS));
type Node = [u8; N];

/// The first 16 bytes are PK.seed and the rest PK.root. All bit strings
/// of this length can be represented. Authenticating the key is up to the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PublicKey([u8; PUBLIC_KEY_BYTES]);

impl PublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self(bytes.try_into().ok()?))
    }

    pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.0
    }

    /// Check the exact external message with the caller's context (0..=255 bytes).
    pub fn verify(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.check::<false>(message, context, signature)
    }

    /// Pair independent FORS paths and WOTS+ chains within each signature.
    pub fn verify_paired(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.check::<true>(message, context, signature)
    }

    fn check<const PAIRED: bool>(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        let Ok(context_len) = u8::try_from(context.len()) else {
            return false;
        };
        if signature.len() != SIGNATURE_BYTES {
            return false;
        }
        let (sig, _) = signature.as_chunks::<N>();
        let mut digest = [0; 30];
        // H_msg(R, PK.seed, PK.root, 0x00 || len(ctx) || ctx || M).
        shake(
            &[&sig[0], &self.0, &[0, context_len], context, message],
            &mut digest,
        );
        let mut tree = u64::from_be_bytes(digest[20..28].try_into().unwrap()) & ((1 << 54) - 1);
        let mut leaf = u16::from_be_bytes([digest[28], digest[29]]) as u32 & 511;
        let seed = &self.0[..N];
        let mut node = fors::<PAIRED>(seed, tree, leaf, &digest[..21], &sig[1..1 + FORS_BLOCKS]);
        for (layer, blocks) in sig[1 + FORS_BLOCKS..]
            .as_chunks::<LAYER_BLOCKS>()
            .0
            .iter()
            .enumerate()
        {
            let hash = Prefix::new(seed, layer as u32, tree, WOTS_HASH, leaf);
            node = wots::<PAIRED>(hash, &node, &blocks[..WOTS_LEN]);
            let hash = Prefix::new(seed, layer as u32, tree, TREE, 0);
            node = hash.ascend(node, leaf, &blocks[WOTS_LEN..]);
            leaf = (tree & 511) as u32;
            tree >>= XMSS_HEIGHT;
        }
        node == self.0[N..]
    }
}

fn shake(parts: &[&[u8]], out: &mut [u8]) {
    let mut state = Shake256::default();
    for part in parts {
        state.update(part);
    }
    state.finalize_xof_into(out);
}

const WOTS_HASH: u32 = 0;
const WOTS_PK: u32 = 1;
const TREE: u32 = 2;
const FORS_TREE: u32 = 3;
const FORS_ROOTS: u32 = 4;

/// PK.seed || ADRS. With 54 tree bits the top four tree bytes are zero.
/// The last two address words select (chain, step) or (height, index).
struct Prefix([u8; 48]);

impl Prefix {
    fn new(seed: &[u8], layer: u32, tree: u64, kind: u32, key_pair: u32) -> Self {
        let mut p = [0; 48];
        p[..16].copy_from_slice(seed);
        p[16..20].copy_from_slice(&layer.to_be_bytes());
        p[24..32].copy_from_slice(&tree.to_be_bytes());
        p[32..36].copy_from_slice(&kind.to_be_bytes());
        p[36..40].copy_from_slice(&key_pair.to_be_bytes());
        Self(p)
    }

    fn block(&self, a: u32, b: u32, input: &Node) -> [u8; 64] {
        let mut block = [0; 64];
        block[..40].copy_from_slice(&self.0[..40]);
        block[40..44].copy_from_slice(&a.to_be_bytes());
        block[44..48].copy_from_slice(&b.to_be_bytes());
        block[48..].copy_from_slice(input);
        block
    }

    fn parent(&self, height: u32, index: u32, left: &Node, right: &Node) -> [u8; 80] {
        let mut input = [0; 80];
        input[..64].copy_from_slice(&self.block(height, index, left));
        input[64..].copy_from_slice(right);
        input
    }

    fn ascend(&self, mut node: Node, mut index: u32, siblings: &[Node]) -> Node {
        for (i, sibling) in siblings.iter().enumerate() {
            let (left, right) = if index & 1 == 0 {
                (&node, sibling)
            } else {
                (sibling, &node)
            };
            index >>= 1;
            shake256_fixed(&self.parent(i as u32 + 1, index, left, right), &mut node);
        }
        node
    }

    fn compress(mut self, domain: u32, nodes: &[Node]) -> Node {
        self.0[32..36].copy_from_slice(&domain.to_be_bytes());
        let mut out = [0; N];
        shake(&[&self.0, nodes.as_flattened()], &mut out);
        out
    }
}

fn fors<const PAIRED: bool>(seed: &[u8], tree: u64, leaf: u32, md: &[u8], sig: &[Node]) -> Node {
    let hash = Prefix::new(seed, 0, tree, FORS_TREE, leaf);
    let mut roots = [[0; N]; FORS_TREES];
    let (trees, _) = sig.as_chunks::<{ FORS_HEIGHT + 1 }>();
    // base_2b(md, 12, 14), most significant bits first, two digits per three bytes.
    let index = |i: usize| {
        let offset = i * 3 / 2;
        let pair = u16::from_be_bytes([md[offset], md[offset + 1]]);
        let digit = if i.is_multiple_of(2) {
            pair >> 4
        } else {
            pair & 0x0fff
        };
        ((i as u32) << FORS_HEIGHT) | u32::from(digit)
    };
    if PAIRED {
        const { assert!(FORS_TREES.is_multiple_of(2)) };
        for i in (0..FORS_TREES).step_by(2) {
            let mut at = [index(i), index(i + 1)];
            let blocks = [0, 1].map(|j| hash.block(0, at[j], &trees[i + j][0]));
            let mut nodes = [[0; N]; 2];
            shake256x2_fixed(blocks.each_ref(), &mut nodes);
            #[expect(
                clippy::needless_range_loop,
                reason = "FORS height is both an address word and a shared index into two paths"
            )]
            for h in 1..=FORS_HEIGHT {
                let parents = [0, 1].map(|j| {
                    let sibling = &trees[i + j][h];
                    let (l, r) = if at[j] & 1 == 0 {
                        (&nodes[j], sibling)
                    } else {
                        (sibling, &nodes[j])
                    };
                    at[j] >>= 1;
                    hash.parent(h as u32, at[j], l, r)
                });
                shake256x2_fixed(parents.each_ref(), &mut nodes);
            }
            roots[i..i + 2].copy_from_slice(&nodes);
        }
    } else {
        for (i, blocks) in trees.iter().enumerate() {
            let at = index(i);
            let mut node = [0; N];
            shake256_fixed(&hash.block(0, at, &blocks[0]), &mut node);
            roots[i] = hash.ascend(node, at, &blocks[1..]);
        }
    }
    hash.compress(FORS_ROOTS, &roots)
}

fn digits(message: &Node) -> [u8; WOTS_LEN] {
    let mut out = [0; WOTS_LEN];
    let mut checksum = 0u16;
    for (pair, byte) in out.as_chunks_mut::<2>().0.iter_mut().zip(message) {
        pair[0] = byte >> 4;
        pair[1] = byte & 15;
        checksum += u16::from(30 - pair[0] - pair[1]);
    }
    out[32] = (checksum >> 8) as u8;
    out[33] = (checksum >> 4) as u8 & 15;
    out[34] = checksum as u8 & 15;
    out
}

fn wots<const PAIRED: bool>(hash: Prefix, msg: &Node, sig: &[Node]) -> Node {
    let mut steps = digits(msg);
    let mut nodes = [[0; N]; WOTS_LEN];
    nodes.copy_from_slice(sig);
    if PAIRED {
        // For checksum c the total remaining work is c + 45 - sum_hex_digits(c),
        // at least 45 hashes. No chain occupies more than 15 contiguous slots.
        // Entries half a schedule apart therefore always name different chains.
        // Each chain advances its own step counter, even across the midpoint.
        let total: usize = steps.iter().map(|&s| usize::from(15 - s)).sum();
        let mut skip = total.div_ceil(2);
        let mut a = 0;
        for b in 0..WOTS_LEN {
            // Reserve the first half for lane a. If b straddles the split,
            // it starts at the original step and leaves that many steps for a.
            let reserved = skip.min(usize::from(15 - steps[b]));
            skip -= reserved;
            let end = 15 - reserved as u8;
            while steps[b] < end {
                while steps[a] == 15 {
                    a += 1;
                }
                debug_assert!(a < b);
                let rounds = (15 - steps[a]).min(end - steps[b]);
                let mut blocks = [a, b].map(|i| hash.block(i as u32, 0, &nodes[i]));
                for j in 0..rounds {
                    // Only the low byte of each big-endian step word changes.
                    blocks[0][47] = steps[a] + j;
                    blocks[1][47] = steps[b] + j;
                    let mut output = [[0; N]; 2];
                    shake256x2_fixed(blocks.each_ref(), &mut output);
                    blocks[0][48..].copy_from_slice(&output[0]);
                    blocks[1][48..].copy_from_slice(&output[1]);
                }
                nodes[a].copy_from_slice(&blocks[0][48..]);
                nodes[b].copy_from_slice(&blocks[1][48..]);
                steps[a] += rounds;
                steps[b] += rounds;
            }
        }
        if total % 2 == 1 {
            while steps[a] == 15 {
                a += 1;
            }
            debug_assert_eq!(steps[a], 14);
            shake256_fixed(&hash.block(a as u32, 14, &nodes[a]), &mut nodes[a]);
        }
    } else {
        for (i, node) in nodes.iter_mut().enumerate() {
            for step in steps[i]..15 {
                shake256_fixed(&hash.block(i as u32, u32::from(step), node), node);
            }
        }
    }
    hash.compress(WOTS_PK, &nodes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_chains_match_scalar_for_every_checksum_and_midpoint() {
        let seed = [3; N];
        let sig: [Node; WOTS_LEN] =
            core::array::from_fn(|i| core::array::from_fn(|j| (i * N + j) as u8));
        // Cover every possible checksum including all-zero and all-15 digits.
        for checksum in 0..=480usize {
            let mut msg = [0; N];
            for i in 0..32 {
                let left = checksum.saturating_sub(i * 15).min(15) as u8;
                msg[i / 2] |= (15 - left) << (4 - (i % 2) * 4);
            }
            // Also interleave zero-step runs and unfinished chains. Multiplying
            // by 7 permutes the 16 bytes without changing the checksum.
            let scattered = core::array::from_fn(|i| msg[(7 * i + checksum) % N]);
            for input in [msg, scattered] {
                let prefix = || Prefix::new(&seed, 2, 0x12131415, WOTS_HASH, 42);
                assert_eq!(
                    wots::<true>(prefix(), &input, &sig),
                    wots::<false>(prefix(), &input, &sig),
                    "checksum {checksum}"
                );
            }
        }
    }
}
