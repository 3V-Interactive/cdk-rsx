#[kani::proof]
#[kani::unwind(10)]
fn negative_write_changes_neighbor() {
    unsafe { PRIMITIVE = Primitive { pages: 1, base: 0, bytes: [0x5a; WINDOW], reads: 0, writes: 0,
        pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    assert!(memory.write(1, &[0xa5]).is_ok());
    let after = unsafe { PRIMITIVE };
    assert!(after.bytes[1] == 0xa5 && after.bytes[0] == 0x5a);
    kani::cover!(after.writes == 1, "actual one-byte write reaches import");
    assert!(after.bytes[0] == 0xa5, "NEGATIVE_CONTROL_STABLE_NEIGHBOR_CHANGED");
}
