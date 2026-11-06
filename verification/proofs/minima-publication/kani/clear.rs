use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_complete_clear_zeroes_one_page_and_frames_its_neighbors() {
    let mut memory = Image::new(image());
    let q: u16 = kani::any(); let node: u8 = kani::any();
    kani::assume(node < NODES_PER_BLOCK as u8);
    let q = q as usize;
    let old = memory.bytes[BLOCK_BYTES as usize + q];
    let header = memory.bytes[q];
    let neighbor = memory.bytes[2 * BLOCK_BYTES as usize + q];
    let origin = memory.bytes.as_ptr();
    Shared::<Image<'_>>::clear(&mut memory, 1);
    assert!(memory.bytes[BLOCK_BYTES as usize + q] == 0);
    assert!(memory.bytes[q] == header && memory.bytes[2 * BLOCK_BYTES as usize + q] == neighbor);
    assert!(memory.bytes.as_ptr() == origin && memory.bytes.len() == 3 * BLOCK_BYTES as usize);
    assert!(memory.writes.get() == 16 && memory.grows.get() == 0);
    assert!(memory.offsets[node as usize] == BLOCK_BYTES + node as u64 * NODE_BYTES as u64);
    kani::cover!(old != 0, "actual complete clear admits dirty page bytes");
    kani::cover!(q == u16::MAX as usize && node == 15, "clear covers the last byte and final real 4KiB write");
}
