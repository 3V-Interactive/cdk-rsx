//! Experimental leanXMSS verification matching leanVM 05d8a464.
//! Variable time on public inputs only. No signing or persistent state.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_hash::keccak::{keccak256_fixed, keccak256x2_fixed};

/// Merkle root followed by public parameter, both 18 bytes.
pub const PUBLIC_KEY_BYTES: usize = 36;
/// The only supported message length.
pub const MESSAGE_BYTES: usize = 36;
/// Little-endian leaf index, randomizer, WOTS+C values and authentication path.
pub const SIGNATURE_BYTES: usize = 1894;

const N: usize = 18;
const HEIGHT: usize = 32;
const CHAINS: usize = 72;
const LAST: u8 = 3;
const TARGET_SUM: usize = 147;
const STEPS: usize = CHAINS * LAST as usize - TARGET_SUM;
const FRAME: &[u8; 28] = b"\x00\x1aleanXMSS:n18:h32:w4v72T147";
const PREFIX: usize = N + 22;
const CHAIN: u8 = 0;
const WOTS_PK: u8 = 1;
const TREE: u8 = 2;
type Node = [u8; N];
type Digits = [u8; CHAINS];

const _: () = {
    assert!(PUBLIC_KEY_BYTES == 2 * N && CHAINS == 4 * N);
    assert!(SIGNATURE_BYTES == 4 + N + (CHAINS + HEIGHT) * N);
    assert!(STEPS == 69 && STEPS / 2 >= LAST as usize && CHAINS <= 256);
};

#[derive(Clone, Copy)]
struct Input<'a> {
    root: &'a Node,
    param: &'a Node,
    message: &'a [u8; MESSAGE_BYTES],
    index: u32,
    randomizer: &'a Node,
    values: &'a [u8; CHAINS * N],
    path: &'a [Node; HEIGHT],
}

impl<'a> Input<'a> {
    fn parse(pk: &'a [u8], message: &'a [u8], sig: &'a [u8]) -> Option<Self> {
        let (root, param) = pk.as_array::<PUBLIC_KEY_BYTES>()?.split_first_chunk()?;
        let (index, rest) = sig.as_array::<SIGNATURE_BYTES>()?.split_first_chunk()?;
        let (randomizer, rest) = rest.split_first_chunk()?;
        let (values, path) = rest.split_first_chunk()?;
        Some(Self {
            root,
            param: param.as_array()?,
            message: message.as_array()?,
            index: u32::from_le_bytes(*index),
            randomizer,
            values,
            path: path.as_chunks::<N>().0.as_array()?,
        })
    }

    fn digest_input(&self) -> [u8; 122] {
        let mut block = [0; 122];
        block[..18].copy_from_slice(self.randomizer);
        block[18..36].copy_from_slice(self.param);
        block[36..54].copy_from_slice(self.root);
        block[54..82].copy_from_slice(FRAME);
        block[82..118].copy_from_slice(self.message);
        // Only the serialized index is little endian.
        block[118..].copy_from_slice(&self.index.to_be_bytes());
        block
    }

    // Public parameter plus the compressed address. Layer and tree are zero.
    fn prefix(&self, domain: u8) -> [u8; PREFIX] {
        let mut bytes = [0; PREFIX];
        bytes[..N].copy_from_slice(self.param);
        bytes[27] = domain;
        if domain != TREE {
            bytes[28..32].copy_from_slice(&self.index.to_be_bytes());
        }
        bytes
    }

    fn parent_input(&self, height: usize, node: Node) -> [u8; 76] {
        let child = self.index >> (height - 1);
        let mut block = [0; 76];
        block[..PREFIX].copy_from_slice(&self.prefix(TREE));
        block[35] = height as u8;
        block[36..40].copy_from_slice(&(child >> 1).to_be_bytes());
        let sibling = self.path[height - 1];
        let pair = if child & 1 == 0 {
            [node, sibling]
        } else {
            [sibling, node]
        };
        block[PREFIX..].copy_from_slice(pair.as_flattened());
        block
    }
}

fn truncate(hash: [u8; 32]) -> Node {
    *hash.first_chunk().unwrap()
}

fn codeword(hash: [u8; 32]) -> Option<Digits> {
    // Two-bit digits, most significant first. Check the sum before scheduling.
    let digits: Digits = core::array::from_fn(|i| (hash[i / 4] >> (6 - 2 * (i % 4))) & 3);
    (digits.iter().copied().map(usize::from).sum::<usize>() == TARGET_SUM).then_some(digits)
}

// Maintain the WOTS+C values in place in the final leaf hash input.
struct Chains {
    block: [u8; PREFIX + CHAINS * N],
    positions: Digits,
}

impl Chains {
    fn new(input: &Input<'_>, positions: Digits) -> Self {
        let mut block = [0; PREFIX + CHAINS * N];
        block[..PREFIX].copy_from_slice(&input.prefix(WOTS_PK));
        block[PREFIX..].copy_from_slice(input.values);
        Self { block, positions }
    }

    fn schedule(&self) -> [u8; STEPS] {
        let mut ids = [0; STEPS];
        let mut next = 0;
        for (i, &position) in self.positions.iter().enumerate() {
            let end = next + usize::from(LAST - position);
            ids[next..end].fill(i as u8);
            next = end;
        }
        debug_assert_eq!(next, STEPS);
        ids
    }

    fn step_input(&self, id: usize) -> [u8; 58] {
        let mut block = [0; 58];
        block[..PREFIX].copy_from_slice(&self.block[..PREFIX]);
        block[27] = CHAIN;
        // The chain and step each fit the low byte of a big-endian address word.
        block[35] = id as u8;
        block[39] = self.positions[id];
        block[PREFIX..].copy_from_slice(&self.block[PREFIX..].as_chunks::<N>().0[id]);
        block
    }

    fn advance(&mut self, id: usize, hash: [u8; 32]) {
        self.block[PREFIX..].as_chunks_mut::<N>().0[id] = truncate(hash);
        self.positions[id] += 1;
    }

    fn finish<const PAIRED: bool>(&mut self) {
        if PAIRED {
            // A run of equal IDs has length <= 3. IDs 34 slots apart cannot
            // alias. A chain crossing the split always uses its current value
            // and position, regardless of which lane processes the next step.
            let ids = self.schedule();
            let (left, right) = ids.split_at(STEPS / 2);
            for (&a, &b) in left.iter().zip(right) {
                let [a, b] = [a, b].map(usize::from);
                let blocks = [self.step_input(a), self.step_input(b)];
                let [x, y] = keccak256x2_fixed(blocks.each_ref());
                self.advance(a, x);
                self.advance(b, y);
            }
            let tail = usize::from(ids[STEPS - 1]);
            self.advance(tail, keccak256_fixed(&self.step_input(tail)));
        } else {
            for id in 0..CHAINS {
                for _ in self.positions[id]..LAST {
                    self.advance(id, keccak256_fixed(&self.step_input(id)));
                }
            }
        }
    }
}

fn recover<const PAIRED: bool>(input: &Input<'_>, digits: Digits) -> bool {
    let mut chains = Chains::new(input, digits);
    chains.finish::<PAIRED>();
    let mut node = truncate(keccak256_fixed(&chains.block));
    for height in 1..=HEIGHT {
        node = truncate(keccak256_fixed(&input.parent_input(height, node)));
    }
    node == *input.root
}

fn verify<const PAIRED: bool>(input: Input<'_>) -> bool {
    codeword(keccak256_fixed(&input.digest_input()))
        .is_some_and(|digits| recover::<PAIRED>(&input, digits))
}

/// Verify one exact-length record using scalar fixed-size Keccak-256.
pub fn verify_bytes(pk: &[u8], message: &[u8], sig: &[u8]) -> bool {
    Input::parse(pk, message, sig).is_some_and(verify::<false>)
}

/// Verify one record, pairing independent WOTS+C steps within it.
/// Enable `wasm-simd` and target `+simd128` for Wasm SIMD128.
pub fn verify_bytes_paired(pk: &[u8], message: &[u8], sig: &[u8]) -> bool {
    Input::parse(pk, message, sig).is_some_and(verify::<true>)
}

/// Verify two independent records. Each verdict depends only on that lane.
/// Malformed lengths or an off-sum digest leave the other lane fully checked.
pub fn verify_bytes_x2(pks: [&[u8]; 2], messages: [&[u8]; 2], signatures: [&[u8]; 2]) -> [bool; 2] {
    let parsed = [0, 1].map(|i| Input::parse(pks[i], messages[i], signatures[i]));
    let [Some(a), Some(b)] = parsed else {
        return parsed.map(|lane| lane.is_some_and(verify::<true>));
    };
    let inputs = [a, b];
    let blocks = inputs.map(|input| input.digest_input());
    let words = keccak256x2_fixed(blocks.each_ref()).map(codeword);
    let [Some(x), Some(y)] = words else {
        return [0, 1].map(|i| words[i].is_some_and(|digits| recover::<true>(&inputs[i], digits)));
    };

    // Both checked sums imply exactly 69 steps, even for different digits.
    let mut chains = [Chains::new(&a, x), Chains::new(&b, y)];
    let schedules = chains.each_ref().map(Chains::schedule);
    for step in 0..STEPS {
        let ids = schedules.each_ref().map(|s| usize::from(s[step]));
        let blocks = [0, 1].map(|i| chains[i].step_input(ids[i]));
        let hashes = keccak256x2_fixed(blocks.each_ref());
        for i in 0..2 {
            chains[i].advance(ids[i], hashes[i]);
        }
    }
    let mut nodes = keccak256x2_fixed(chains.each_ref().map(|chain| &chain.block)).map(truncate);
    for height in 1..=HEIGHT {
        let blocks = [0, 1].map(|i| inputs[i].parent_input(height, nodes[i]));
        nodes = keccak256x2_fixed(blocks.each_ref()).map(truncate);
    }
    [0, 1].map(|i| nodes[i] == *inputs[i].root)
}

#[cfg(test)]
mod tests;
