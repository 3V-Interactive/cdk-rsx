use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_complete_clear_calls_cover_one_page_with_zero_sources() {
    let mut memory = MemoryCalls::new(); let node: u8 = kani::any();
    kani::assume(node < NODES_PER_BLOCK as u8);
    Shared::<MemoryCalls>::clear(&mut memory, 1);
    assert!(memory.writes.get() == 16 && memory.grows == 0);
    assert!(memory.offsets[node as usize] == BLOCK_BYTES + node as u64 * NODE_BYTES as u64);
    assert!(memory.sizes[node as usize] == NODE_BYTES);
    assert!(memory.offsets[0] == BLOCK_BYTES && memory.offsets[15] + memory.sizes[15] as u64 == 2 * BLOCK_BYTES);
    kani::cover!(node == 0, "complete clear starts at the exact physical page base");
    kani::cover!(node == 15, "complete clear ends at the exact physical page boundary");
}
