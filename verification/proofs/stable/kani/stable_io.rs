#[kani::proof]
fn symbolic_native_copy_qualification() {
    let input = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    let output = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let count: usize = kani::any();
    kani::assume(count <= input.len() && count <= output.len());
    let query: usize = kani::any();
    kani::assume(query < output.len());
    let before = output[query];
    let expected = if query < count { input[query] } else { before };
    unsafe { core::ptr::copy_nonoverlapping(input.as_ptr(), output.as_mut_ptr(), count); }
    assert!(output[query] == expected);
    kani::cover!(count > PAGE as usize && query < count,
                 "native symbolic copy exceeds a complete Wasm page");
    kani::cover!(count > 8 && query >= count,
                 "native symbolic copy preserves an arbitrary output tail byte");
}

#[kani::proof]
fn actual_read_symbolic_length() {
    let image = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    let output = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let pages: u64 = kani::any();
    let base: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    kani::assume(base as u128 + image.len() as u128 <= pages as u128 * PAGE as u128);
    let start: usize = kani::any();
    let count: usize = kani::any();
    kani::assume(start <= image.len() && count <= image.len() - start && count <= output.len());
    let query: usize = kani::any();
    let stable_query: usize = kani::any();
    kani::assume(query < output.len() && stable_query < image.len());
    let expected = if query < count { image[start + query] } else { output[query] };
    let stable_before = image[stable_query];
    let pointer = output.as_mut_ptr() as u64;
    unsafe { PRIMITIVE = Primitive { pages, base, image: image.as_ptr() as *mut u8, extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let memory = unsafe { StableMemory::acquire() };
    let offset = base + start as u64;
    assert!(outcome(memory.read(offset, &mut output[..count])) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(output[query] == expected);
    assert!(image[stable_query] == stable_before);
    assert!(p.reads == 1 && p.writes == 0 && p.pointer == pointer && p.offset == offset && p.size == count as u64);
    assert!(p.pages == pages && p.base == base && p.image == image.as_ptr() as *mut u8 && p.extent == image.len());
    assert!(memory.len() == pages * PAGE);
    kani::cover!(count > PAGE as usize && query < count,
                 "actual read copies more than a page without a copy loop bound");
    kani::cover!(offset > i64::MAX as u64 && count > 8,
                 "symbolic read retains high stable-offset bits");
    kani::cover!(count > 8 && query >= count,
                 "actual symbolic read preserves the output tail");
}

#[kani::proof]
fn actual_write_symbolic_length() {
    let image = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let input = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    let pages: u64 = kani::any();
    let base: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    kani::assume(base as u128 + image.len() as u128 <= pages as u128 * PAGE as u128);
    let start: usize = kani::any();
    let count: usize = kani::any();
    kani::assume(start <= image.len() && count <= image.len() - start && count <= input.len());
    let query: usize = kani::any();
    let source_query: usize = kani::any();
    kani::assume(query < image.len() && source_query < input.len());
    let expected = if start <= query && query - start < count { input[query - start] } else { image[query] };
    let source_before = input[source_query];
    let pointer = input.as_ptr() as u64;
    unsafe { PRIMITIVE = Primitive { pages, base, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let offset = base + start as u64;
    assert!(outcome(memory.write(offset, &input[..count])) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(image[query] == expected);
    assert!(input[source_query] == source_before);
    assert!(p.reads == 0 && p.writes == 1 && p.pointer == pointer && p.offset == offset && p.size == count as u64);
    assert!(p.pages == pages && p.base == base && p.image == image.as_mut_ptr() && p.extent == image.len());
    assert!(memory.len() == pages * PAGE);
    kani::cover!(count > PAGE as usize && start <= query && query - start < count,
                 "actual write copies more than a page without a copy loop bound");
    kani::cover!(offset > i64::MAX as u64 && count > 8,
                 "symbolic write retains high stable-offset bits");
    kani::cover!(count > 8 && (query < start || query - start >= count),
                 "actual symbolic write frames a byte outside its target range");
}

#[kani::proof]
fn actual_symbolic_write_then_read() {
    let image = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let input = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    let output = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let pages: u64 = kani::any();
    let base: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    kani::assume(base as u128 + image.len() as u128 <= pages as u128 * PAGE as u128);
    let start: usize = kani::any();
    let count: usize = kani::any();
    kani::assume(start <= image.len() && count <= image.len() - start
        && count <= input.len() && count <= output.len());
    let query: usize = kani::any();
    kani::assume(query < output.len());
    let expected = if query < count { input[query] } else { output[query] };
    unsafe { PRIMITIVE = Primitive { pages, base, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let offset = base + start as u64;
    assert!(outcome(memory.write(offset, &input[..count])) == 0);
    assert!(outcome(memory.read(offset, &mut output[..count])) == 0);
    assert!(output[query] == expected);
    let p = unsafe { PRIMITIVE };
    assert!(p.reads == 1 && p.writes == 1 && p.offset == offset && p.size == count as u64);
    assert!(p.pages == pages && p.base == base && p.image == image.as_mut_ptr() && p.extent == image.len());
    assert!(memory.len() == pages * PAGE);
    kani::cover!(count > PAGE as usize && query < count,
                 "symbolic write-read roundtrip crosses a full page");
    kani::cover!(count > 8 && query >= count,
                 "symbolic write-read roundtrip preserves the output tail");
}

#[kani::proof]
fn actual_rejected_symbolic_io_has_no_effect() {
    let image = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let output = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let pages: u64 = kani::any();
    let offset: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    kani::assume(image.len() as u128 <= pages as u128 * PAGE as u128);
    let end = offset as u128 + output.len() as u128;
    kani::assume(end > pages as u128 * PAGE as u128);
    let query: usize = kani::any();
    let stable_query: usize = kani::any();
    kani::assume(query < output.len() && stable_query < image.len());
    let before = output[query];
    let stable_before = image[stable_query];
    unsafe { PRIMITIVE = Primitive { pages, base: 0, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let read = outcome(memory.read(offset, output));
    let write = outcome(memory.write(offset, output));
    let expected = if end > u64::MAX as u128 { 2 } else { 1 };
    assert!(read == expected && write == expected);
    assert!(output[query] == before && image[stable_query] == stable_before);
    let p = unsafe { PRIMITIVE };
    assert!(p.reads == 0 && p.writes == 0 && p.pages == pages && memory.len() == pages * PAGE);
    kani::cover!(end > u64::MAX as u128 && output.len() > 8,
                 "symbolic overflow rejects both imports without effects");
    kani::cover!(end <= u64::MAX as u128 && output.len() > PAGE as usize,
                 "symbolic out-of-bounds rejects a multi-page request without effects");
}

#[kani::proof]
fn actual_empty_symbolic_io_frames_objects() {
    let image = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let output = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let input = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    let pages: u64 = kani::any();
    let base: u64 = kani::any();
    kani::assume(pages <= MAX_PAGES);
    kani::assume(base as u128 + image.len() as u128 <= pages as u128 * PAGE as u128);
    let query: usize = kani::any();
    let stable_query: usize = kani::any();
    let before = if query < output.len() { output[query] } else { 0 };
    let stable_before = if stable_query < image.len() { image[stable_query] } else { 0 };
    unsafe { PRIMITIVE = Primitive { pages, base, image: image.as_mut_ptr(), extent: image.len(),
        reads: 0, writes: 0, pointer: 0, offset: 0, size: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let offset = base + image.len() as u64;
    assert!(outcome(memory.read(offset, &mut output[..0])) == 0);
    assert!(outcome(memory.write(offset, &input[..0])) == 0);
    if query < output.len() { assert!(output[query] == before); }
    if stable_query < image.len() { assert!(image[stable_query] == stable_before); }
    let p = unsafe { PRIMITIVE };
    assert!(p.reads == 1 && p.writes == 1 && p.size == 0 && p.offset == offset);
    assert!(p.pages == pages && p.base == base && p.image == image.as_mut_ptr() && p.extent == image.len());
    kani::cover!(pages == 0 && image.is_empty() && input.is_empty() && output.is_empty(),
                 "all-empty objects admit exactly two zero-capacity imports");
    kani::cover!(image.len() > PAGE as usize && query < output.len() && stable_query < image.len(),
                 "empty endpoint imports frame arbitrary multi-page objects");
}
