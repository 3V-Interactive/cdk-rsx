use super::*;

fn geometry_and_origin() -> bool {
    assert!(slots(0) == 28 && span_order(0) == 0 && stride(0) == 8 && span_bytes(0) == 256,
        "fixed class zero imports match unchanged production geometry");
    assert!(core::mem::size_of::<SlabPageImage>() == PAGE
        && core::mem::align_of::<SlabPageImage>() == PAGE,
        "the actual typed slab page has whole page size and alignment");
    assert!(core::mem::offset_of!(SlabPageImage, slab) == 512
        && core::mem::offset_of!(SlabPageImage, cells) == 544
        && core::mem::offset_of!(SlabPageImage, free_suffix) == 768,
        "typed slab cells and free complement occupy their exact parent ranges");
    let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
    let raw = unsafe { std::alloc::alloc(layout) };
    assert!(!raw.is_null() && raw.addr().is_multiple_of(PAGE));
    let slab = unsafe { raw.add(512) };
    let slot: u8 = kani::any();
    let index = slot as usize % 28;
    let pointer = unsafe { slab.add(32 + 8 * index) };
    let recovered = span_base(pointer, 0);
    let correct = recovered == slab && page_base(recovered).cast::<u8>() == raw;
    assert!(correct, "production span and page masks preserve the same ultimate parent origin");
    kani::cover!(index == 0, "first live slot pointer is reachable");
    kani::cover!(index == 27, "last capacity slot pointer is reachable");
    unsafe { std::alloc::dealloc(raw, layout) };
    correct
}
#[kani::proof] #[kani::unwind(4)]
fn origin() { assert!(geometry_and_origin()); }

#[kani::proof] #[kani::unwind(4)]
fn origin_negative() {
    let correct = geometry_and_origin();
    assert!(!correct, "NEGATIVE_CONTROL_LAST_SLAB_ORIGIN");
}
