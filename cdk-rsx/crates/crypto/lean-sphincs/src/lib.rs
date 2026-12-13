//! Experimental leanSPHINCS with the byte contract of leanVM 05d8a464.
//! Only fixed 36-byte messages are accepted. Callers must rotate a signing
//! key before exceeding [SIGNATURE_LIMIT] distinct messages.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_hash::keccak256_parts;
use core::array::TryFromSliceError;

mod sign;
pub use sign::{PreparedKey, SecretKey, SignError, SigningScratch};
mod verify;
pub use verify::{
    VerifyScratch, WORKSPACE_ALIGN, WORKSPACE_BYTES, Workspace, verify, verify_bytes,
    verify_bytes_fixed, verify_bytes_paired, with_workspace,
};

pub const PUBLIC_KEY_SIZE: usize = 36;
pub const SIGNATURE_SIZE: usize = 5646;
pub const MESSAGE_SIZE: usize = 36;
pub const SECRET_KEY_SIZE: usize = 32;
pub const SIGNATURE_LIMIT: u64 = 340_000;
pub type Message = [u8; MESSAGE_SIZE];

const N: usize = 18;
type Node = [u8; N];
const HEIGHTS: [usize; 3] = [5, 5, 18];
const TREES: usize = 16;
const FORS_HEIGHT: usize = 10;
const OPENING: usize = (1 + FORS_HEIGHT) * N;
const CHAINS: usize = 36;
const TARGET_SUM: u16 = 340;
const FRAME: &[u8; 42] = b"\x00\x28leanSPHINCS:n18:h5.5.18:k16a10w16v36T340";
const _: () = {
    assert!(PUBLIC_KEY_SIZE == 2 * N && CHAINS == 2 * N && TREES * FORS_HEIGHT == 160);
    let paths = HEIGHTS[0] + HEIGHTS[1] + HEIGHTS[2];
    assert!(SIGNATURE_SIZE == N + TREES * OPENING + HEIGHTS.len() * (4 + CHAINS * N) + paths * N);
};

/// The seed followed by the hypertree root. Every 36-byte string is decodable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PublicKey([u8; PUBLIC_KEY_SIZE]);

impl PublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TryFromSliceError> {
        Ok(Self(bytes.try_into()?))
    }

    pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_SIZE] {
        &self.0
    }

    fn seed(&self) -> &Node {
        self.0.first_chunk().unwrap()
    }

    fn root(&self) -> &Node {
        self.0.last_chunk().unwrap()
    }
}

/// A length-checked borrow. Counters and paths are validated by [verify].
#[derive(Clone, Copy)]
pub struct Signature<'a>(&'a [u8; SIGNATURE_SIZE]);

impl<'a> Signature<'a> {
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self, TryFromSliceError> {
        Ok(Self(bytes.try_into()?))
    }

    pub fn as_bytes(&self) -> &'a [u8; SIGNATURE_SIZE] {
        self.0
    }
}

const CHAIN: u8 = 0;
const WOTS_PK: u8 = 1;
const TREE: u8 = 2;
const FORS_TREE: u8 = 3;
const FORS_ROOTS: u8 = 4;
const ENCODING: u8 = 7;

#[derive(Clone, Copy)]
struct Key {
    layer: u8,
    tree: u32,
    leaf: u32,
}

impl Key {
    fn at(index: u32, layer: usize) -> Self {
        let shifted = index >> HEIGHTS[..layer].iter().sum::<usize>();
        Self {
            layer: layer as u8,
            tree: shifted >> HEIGHTS[layer],
            leaf: shifted & ((1 << HEIGHTS[layer]) - 1),
        }
    }

    // The compressed address has an eight-byte tree field. Only 23 bits are used.
    fn address(self, domain: u8, height: u32, index: u32) -> [u8; 22] {
        let mut a = [0; 22];
        a[0] = self.layer;
        a[5..9].copy_from_slice(&self.tree.to_be_bytes());
        a[9] = domain;
        if domain != TREE {
            a[10..14].copy_from_slice(&self.leaf.to_be_bytes());
        }
        a[14..18].copy_from_slice(&height.to_be_bytes());
        a[18..].copy_from_slice(&index.to_be_bytes());
        a
    }
}

fn truncate(hash: [u8; 32]) -> Node {
    *hash.first_chunk().unwrap()
}

fn th<const FIXED: bool>(seed: &Node, address: &[u8; 22], values: &[u8]) -> Node {
    if FIXED && (values.len() == N || values.len() == 2 * N) {
        return verify::short_hash(seed, address, values);
    }
    truncate(keccak256_parts(&[seed, address, values]))
}

fn message_digest(pk: &PublicKey, message: &Message, r: &Node) -> (u32, [u32; TREES]) {
    let digest = keccak256_parts(&[r, pk.as_bytes(), FRAME, message]);
    digest_fields(digest.first_chunk().unwrap())
}

fn digest_fields(digest: &[u8; 24]) -> (u32, [u32; TREES]) {
    // Sixteen ten-bit fields, most significant bits first, then a 23-bit
    // tree from three bytes and a five-bit leaf from a separate byte.
    let leaves = core::array::from_fn(|i| {
        let start = 10 * i / 8;
        let pair = u16::from_be_bytes([digest[start], digest[start + 1]]);
        u32::from((pair >> (6 - 10 * i % 8)) & 1023)
    });
    let tree = u32::from_be_bytes([0, digest[20], digest[21], digest[22]]) & 0x7f_ffff;
    ((tree << 5) | u32::from(digest[23] & 31), leaves)
}

fn codeword(seed: &Node, key: Key, node: &Node, counter: &[u8; 4]) -> Option<[u8; CHAINS]> {
    let hash = keccak256_parts(&[seed, &key.address(ENCODING, 0, 0), node, counter]);
    let digits = core::array::from_fn(|i| (hash[i / 2] >> (4 - 4 * (i % 2))) & 15);
    (digits.iter().copied().map(u16::from).sum::<u16>() == TARGET_SUM).then_some(digits)
}
