#[kani::proof]
fn negative_write_changes_excluded_neighbor() {
    let image = output_object();
    let input = input_object();
    kani::assume(image.len() >= 17 && image.len() <= PAGE as usize && input.len() >= 16);
    image[16] = 0xa5;
    unsafe { PRIMITIVE = Primitive { pages: 1, base: 0, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    assert!(outcome(memory.write(0, &input[..16])) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(p.writes == 1 && p.reads == 0 && p.size == 16);
    assert!(image[0] == input[0] && image[15] == input[15]);
    kani::cover!(image[16] == 0xa5, "symbolic frame control reaches a preserved excluded neighbor");
    assert!(image[16] != 0xa5, "NEGATIVE_CONTROL_SYMBOLIC_IO_NEIGHBOR_CHANGED");
}

#[kani::proof]
fn negative_capacity_endpoint_accepts_nonempty_write() {
    let image = output_object();
    let input = input_object();
    let pages: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES && image.len() as u128 <= pages as u128 * PAGE as u128);
    kani::assume(!input.is_empty());
    kani::assume(pages as u128 * PAGE as u128 + input.len() as u128 <= u64::MAX as u128);
    let query: usize = kani::any();
    kani::assume(query < input.len());
    let before = input[query];
    unsafe { PRIMITIVE = Primitive { pages, base: 0, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let result = outcome(memory.write(pages * PAGE, input));
    let p = unsafe { PRIMITIVE };
    assert!(p.writes == 0 && p.reads == 0 && input[query] == before);
    kani::cover!(input.len() > PAGE as usize && result == 1,
                 "symbolic bounds control rejects a nonempty multi-page endpoint request");
    assert!(result == 0, "NEGATIVE_CONTROL_SYMBOLIC_IO_ENDPOINT_ACCEPTED");
}

#[kani::proof]
fn negative_read_changes_excluded_output_tail() {
    let image = input_object();
    let output = output_object();
    kani::assume(image.len() >= 17 && output.len() >= 18);
    output[17] = 0x7b;
    unsafe { PRIMITIVE = Primitive { pages: MAX_PAGES, base: 0,
        image: image.as_ptr() as *mut u8, extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let memory = unsafe { StableMemory::acquire() };
    assert!(outcome(memory.read(0, &mut output[..17])) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(p.reads == 1 && p.writes == 0 && p.size == 17);
    assert!(output[0] == image[0] && output[16] == image[16]);
    kani::cover!(output[17] == 0x7b, "symbolic read control reaches an unchanged excluded output byte");
    assert!(output[17] != 0x7b, "NEGATIVE_CONTROL_SYMBOLIC_IO_READ_TAIL_CHANGED");
}
