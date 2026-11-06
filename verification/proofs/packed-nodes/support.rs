// Supplied successful Storage implementation. This owns ordinary Vec bytes;
// it does not construct stable allocation authority or own nested Hylix values.
#[derive(Debug)]
pub enum Error { Bounds, Corrupt(&'static str) }
pub type Result<T> = core::result::Result<T, Error>;
const CODEC_POLICY: [u8; 32] = [0; 32]; // Unused interpretation hash projection.

struct Captured {
    left: Option<std::vec::Vec<u8>>,
    right: Option<std::vec::Vec<u8>>,
    allocated: Option<u64>,
    writes: usize,
}
impl Captured {
    fn new() -> Self { Self { left: None, right: None, allocated: None, writes: 0 } }
}
impl Storage for Captured {
    fn allocate(&mut self, len: u64) -> Result<Block> {
        assert!(self.allocated.is_none(), "CAPTURE_ONE_RIGHT_ALLOCATION");
        self.allocated = Some(len);
        Ok(Block { offset: 2, generation: 1 })
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        assert!(at == 0 && block.generation == 1, "CAPTURE_VALID_WRITE_IDENTITY");
        assert!(bytes.len() <= 582, "CAPTURE_WRITE_FITS_REAL_NODE");
        match block.offset {
            1 => {
                assert!(self.left.is_none() && self.right.is_some(), "CAPTURE_LEFT_WRITE_ONCE");
                self.left = Some(bytes.to_vec());
            }
            2 => {
                assert!(self.allocated == Some(582) && self.right.is_none(), "CAPTURE_RIGHT_WRITE_ONCE");
                self.right = Some(bytes.to_vec());
            }
            _ => panic!("unknown supplied block"),
        }
        self.writes += 1;
        Ok(())
    }
}

type M = Map<u8, u8>;
const MAX_BYTES: usize = NODE_HEADER + (M::CAPACITY + 1) * 2 + (M::CAPACITY + 2) * Block::SIZE;

fn supplied_node(count: usize, leaf: bool, raw: &[u8; MAX_BYTES]) -> EncodedNode {
    // A real reserved workspace; only the exact encoded prefix is initialized.
    // This avoids reopening allocator growth while checking plane movement.
    let mut bytes = std::vec::Vec::with_capacity(MAX_BYTES);
    bytes.extend_from_slice(&raw[..M::encoded_size(count, leaf)]);
    bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
    bytes[2] = u8::from(leaf);
    EncodedNode { bytes, count, leaf }
}

fn meta(node: &EncodedNode, count: usize, leaf: bool, reserved: u8, at: usize) {
    assert!(M::CAPACITY == 31 && M::DEGREE == 16 && M::NODE_SIZE == 582 && MAX_BYTES == 600,
        "REAL_PRODUCTION_GEOMETRY");
    assert!(node.count == count && node.leaf == leaf, "EXACT_NODE_METADATA");
    assert!(node.bytes.len() == 8 + count * 2 + if leaf { 0 } else { (count + 1) * 16 },
        "EXACT_INITIALIZED_PREFIX");
    assert!(u16::from_le_bytes([node.bytes[0], node.bytes[1]]) as usize == count && node.bytes[2] == u8::from(leaf),
        "EXACT_ENCODED_HEADER");
    assert!(node.bytes[at] == reserved, "RESERVED_HEADER_FRAME");
}

fn row(node: &EncodedNode, at: usize) -> (u8, u8) {
    (node.bytes[8 + at], node.bytes[8 + node.count + at])
}
fn old_row(raw: &[u8; MAX_BYTES], count: usize, at: usize) -> (u8, u8) {
    (raw[8 + at], raw[8 + count + at])
}
fn child_byte(node: &EncodedNode, at: usize, byte: usize) -> u8 {
    node.bytes[8 + node.count * 2 + at * 16 + byte]
}
fn old_child(raw: &[u8; MAX_BYTES], count: usize, at: usize, byte: usize) -> u8 {
    raw[8 + count * 2 + at * 16 + byte]
}
