fn result_code(result: Result<()>) -> u8 {
    match result { Ok(()) => 0, Err(Error::Bounds) => 1, Err(Error::Overflow) => 2, _ => 3 }
}

#[kani::proof]
fn checked_full_domain() {
    let offset: u64 = kani::any();
    let size: usize = kani::any();
    let limit: u64 = kani::any();
    let result = result_code(checked(offset, size, limit));
    let end = offset as u128 + size as u128;
    let expected = if size as u128 > isize::MAX as u128 { 1u8 }
        else if end > u64::MAX as u128 { 2u8 }
        else if end > limit as u128 { 1u8 } else { 0u8 };
    assert!(result == expected);
    kani::cover!(size == 0 && offset == limit && result == 0, "empty range at capacity accepted");
    kani::cover!(size == 1 && offset == u64::MAX && result == 2, "offset addition overflow rejected");
    kani::cover!(size == usize::MAX && offset == u64::MAX && result == 1, "slice size bound precedes addition");
    kani::cover!(size != 0 && end == limit as u128 && result == 0, "nonempty exact end accepted");
}

#[kani::proof]
fn stable64_scalar_operands() {
    let offset: u64 = kani::any();
    let size: usize = kani::any();
    kani::assume(size <= isize::MAX as usize);
    let signed_offset = offset as i64;
    let signed_size = size as i64;
    assert!(signed_offset as u64 == offset);
    assert!(signed_size >= 0 && signed_size as u64 == size as u64);
    kani::cover!(offset > i64::MAX as u64 && size == isize::MAX as usize,
        "stable offset high bit preserves unsigned IC operand");
}

#[kani::proof]
#[kani::unwind(10)]
fn actual_read_window() {
    let pages: u64 = kani::any();
    kani::assume(1 <= pages && pages <= MAX_PAGES);
    let base: u64 = kani::any();
    kani::assume(base as u128 + WINDOW as u128 <= pages as u128 * 65_536);
    let start: u8 = kani::any();
    let length: u8 = kani::any();
    kani::assume(start as usize <= WINDOW && length as usize <= BUFFER
        && length as usize <= WINDOW - start as usize);
    let zero_image: bool = kani::any();
    let image: [u8; WINDOW] = if zero_image { [0; WINDOW] } else { kani::any() };
    let before: [u8; BUFFER] = kani::any();
    unsafe { PRIMITIVE = Primitive { pages, base, bytes: image, reads: 0, writes: 0,
        pointer: 0, offset: 0, size: 0 }; }
    let memory = unsafe { StableMemory::acquire() };
    let mut output = before;
    let pointer = output.as_mut_ptr() as usize as u64;
    let offset = base + start as u64;
    let result = memory.read(offset, &mut output[..length as usize]);
    let after = unsafe { PRIMITIVE };
    let query: u8 = kani::any();
    kani::assume((query as usize) < BUFFER);
    assert!(result_code(result) == 0);
    assert!(after.reads == 1 && after.writes == 0);
    assert!(after.pointer == pointer && after.offset == offset && after.size == length as u64);
    assert!(output[query as usize] == if query < length { image[start as usize + query as usize] }
        else { before[query as usize] });
    let stable_query: u8 = kani::any();
    kani::assume((stable_query as usize) < WINDOW);
    assert!(after.bytes[stable_query as usize] == image[stable_query as usize]);
    assert!(after.pages == pages && after.base == base);
    assert!(memory.len() == pages * 65_536);
    kani::cover!(length == 0 && start as usize == WINDOW, "empty read still imports exactly once");
    kani::cover!(base > i64::MAX as u64 && length as usize == BUFFER, "read keeps high stable offset bits");
    kani::cover!(zero_image && length as usize == BUFFER, "modeled zero bytes read as zero");
}

#[kani::proof]
#[kani::unwind(10)]
fn actual_write_window() {
    let pages: u64 = kani::any();
    kani::assume(1 <= pages && pages <= MAX_PAGES);
    let base: u64 = kani::any();
    kani::assume(base as u128 + WINDOW as u128 <= pages as u128 * 65_536);
    let start: u8 = kani::any();
    let length: u8 = kani::any();
    kani::assume(start as usize <= WINDOW && length as usize <= BUFFER
        && length as usize <= WINDOW - start as usize);
    let image: [u8; WINDOW] = kani::any();
    let input: [u8; BUFFER] = kani::any();
    unsafe { PRIMITIVE = Primitive { pages, base, bytes: image, reads: 0, writes: 0,
        pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let pointer = input.as_ptr() as usize as u64;
    let offset = base + start as u64;
    let result = memory.write(offset, &input[..length as usize]);
    let after = unsafe { PRIMITIVE };
    let query: u8 = kani::any();
    kani::assume((query as usize) < WINDOW);
    assert!(result_code(result) == 0);
    assert!(after.reads == 0 && after.writes == 1);
    assert!(after.pointer == pointer && after.offset == offset && after.size == length as u64);
    assert!(after.bytes[query as usize] == if start <= query && query - start < length {
        input[(query - start) as usize]
    } else { image[query as usize] });
    assert!(after.pages == pages && after.base == base);
    assert!(memory.len() == pages * 65_536);
    kani::cover!(length == 0 && start as usize == WINDOW,
        "empty write imports once and frames all modeled bytes");
    kani::cover!(start == 0 && length as usize == BUFFER, "write first modeled bytes");
    kani::cover!(start as usize + length as usize == WINDOW && length != 0, "write last modeled byte");
}

#[kani::proof]
#[kani::unwind(10)]
fn actual_invalid_io_frames() {
    let pages: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    let offset: u64 = kani::any();
    let length: u8 = kani::any();
    kani::assume(length as usize <= BUFFER);
    let end = offset as u128 + length as u128;
    kani::assume(end > pages as u128 * 65_536);
    let image: [u8; WINDOW] = kani::any();
    let before: [u8; BUFFER] = kani::any();
    unsafe { PRIMITIVE = Primitive { pages, base: 0, bytes: image, reads: 0, writes: 0,
        pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let mut output = before;
    let read = memory.read(offset, &mut output[..length as usize]);
    let write = memory.write(offset, &before[..length as usize]);
    let after = unsafe { PRIMITIVE };
    let expected = if end > u64::MAX as u128 { 2u8 } else { 1u8 };
    assert!(result_code(read) == expected && result_code(write) == expected);
    assert!(after.reads == 0 && after.writes == 0);
    let query: u8 = kani::any();
    let output_query: u8 = kani::any();
    kani::assume((query as usize) < WINDOW && (output_query as usize) < BUFFER);
    assert!(after.bytes[query as usize] == image[query as usize]);
    assert!(output[output_query as usize] == before[output_query as usize]);
    assert!(after.pages == pages && memory.len() == pages * 65_536);
    kani::cover!(length != 0 && end > u64::MAX as u128, "overflow rejects both imports");
    kani::cover!(length == 0 && offset > pages * 65_536, "empty out of bounds rejects both imports");
}

#[kani::proof]
#[kani::unwind(10)]
fn actual_empty_zero_capacity() {
    unsafe { PRIMITIVE = Primitive { pages: 0, base: 0, bytes: [0x5a; WINDOW], reads: 0, writes: 0,
        pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let mut output = [];
    assert!(result_code(memory.read(0, &mut output)) == 0);
    assert!(result_code(memory.write(0, &[])) == 0);
    let after = unsafe { PRIMITIVE };
    assert!(after.reads == 1 && after.writes == 1 && after.size == 0);
    let query: u8 = kani::any();
    kani::assume((query as usize) < WINDOW);
    assert!(after.bytes[query as usize] == 0x5a && memory.len() == 0);
    kani::cover!(after.reads == 1 && after.writes == 1, "zero capacity admits two empty imports");
}
