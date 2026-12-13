//! Pure SLH-DSA-SHAKE-128s verification (FIPS 205, Algorithms 8, 11, 13,
//! 17, 20 and 24). This code processes public data only. No signing API.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_hash::keccak::{shake256_fixed, shake256x2_fixed};
use sha3::{
    Shake256,
    digest::{ExtendableOutput, Update},
};

pub const PUBLIC_KEY_BYTES: usize = 32;
pub const SIGNATURE_BYTES: usize = 7856;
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
#[derive(Clone, Copy)]
pub struct PublicKey([u8; PUBLIC_KEY_BYTES]);

impl PublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self(bytes.try_into().ok()?))
    }

    /// Check the exact external message with the caller's context (0..=255 bytes).
    pub fn verify(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.check::<false>(message, context, signature)
    }

    /// Pair independent WOTS+ chains, retaining one exact verdict per signature.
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
        let mut node = fors(seed, tree, leaf, &digest[..21], &sig[1..1 + FORS_BLOCKS]);
        for (layer, blocks) in sig[1 + FORS_BLOCKS..]
            .chunks_exact(LAYER_BLOCKS)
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

    fn ascend(&self, mut node: Node, mut index: u32, siblings: &[Node]) -> Node {
        for (i, sibling) in siblings.iter().enumerate() {
            let (left, right) = if index & 1 == 0 {
                (&node, sibling)
            } else {
                (sibling, &node)
            };
            index >>= 1;
            let mut input = [0; 80];
            input[..64].copy_from_slice(&self.block(i as u32 + 1, index, left));
            input[64..].copy_from_slice(right);
            shake256_fixed(&input, &mut node);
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

fn fors(seed: &[u8], tree: u64, leaf: u32, md: &[u8], sig: &[Node]) -> Node {
    let hash = Prefix::new(seed, 0, tree, FORS_TREE, leaf);
    let mut roots = [[0; N]; FORS_TREES];
    for (i, blocks) in sig.chunks_exact(FORS_HEIGHT + 1).enumerate() {
        // base_2b(md, 12, 14), most significant bits first, two digits per three bytes.
        let offset = i * 3 / 2;
        let pair = u16::from_be_bytes([md[offset], md[offset + 1]]);
        let digit = if i % 2 == 0 { pair >> 4 } else { pair & 0x0fff };
        let index = ((i as u32) << FORS_HEIGHT) | u32::from(digit);
        let mut node = [0; N];
        shake256_fixed(&hash.block(0, index, &blocks[0]), &mut node);
        roots[i] = hash.ascend(node, index, &blocks[1..]);
    }
    hash.compress(FORS_ROOTS, &roots)
}

fn digits(message: &Node) -> [u8; WOTS_LEN] {
    let mut out = [0; WOTS_LEN];
    let mut checksum = 0u16;
    for (pair, byte) in out.chunks_exact_mut(2).zip(message) {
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
    let digits = digits(msg);
    let mut nodes = [[0; N]; WOTS_LEN];
    nodes.copy_from_slice(sig);
    // Each public digit is in 0..=15. Pair chains of equal remaining
    // length first. Unpaired chains finish with the scalar permutation.
    let mut pending = [None; 16];
    for (i, &start) in digits.iter().enumerate() {
        if start == 15 {
            continue;
        }
        if PAIRED {
            let slot = &mut pending[start as usize];
            if let Some(j) = slot.take() {
                let mut a = hash.block(i as u32, 0, &nodes[i]);
                let mut b = hash.block(j as u32, 0, &nodes[j]);
                let mut out = [[0; N]; 2];
                for step in start..15 {
                    a[47] = step;
                    b[47] = step;
                    shake256x2_fixed([&a, &b], &mut out);
                    a[48..].copy_from_slice(&out[0]);
                    b[48..].copy_from_slice(&out[1]);
                }
                [nodes[i], nodes[j]] = out;
            } else {
                *slot = Some(i);
            }
        } else {
            chain(&hash, i, start, &mut nodes[i]);
        }
    }
    if PAIRED {
        for i in pending.into_iter().flatten() {
            chain(&hash, i, digits[i], &mut nodes[i]);
        }
    }
    hash.compress(WOTS_PK, &nodes)
}

fn chain(hash: &Prefix, index: usize, start: u8, node: &mut Node) {
    for step in start..15 {
        shake256_fixed(&hash.block(index as u32, u32::from(step), node), node);
    }
}
