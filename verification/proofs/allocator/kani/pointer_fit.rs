use super::*;

// Feasibility gate for the verifier's pointer model. This is not Wasm validation.
#[kani::proof]
fn real_arena_header_recovery() {
    let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
    let raw = unsafe { std::alloc::alloc(layout) };
    assert!(!raw.is_null());
    assert!(raw.addr().is_multiple_of(PAGE));
    let class: u8 = kani::any();
    kani::assume((class as usize) < CLASSES);
    let class = class as usize;
    let slot: u16 = kani::any();
    kani::assume((slot as usize) < slots(class));
    // Put the span in the upper half, away from the reserved page header.
    let span = unsafe { raw.add(PAGE / 2) };
    let cell = unsafe { span.add(SLAB_HEADER + slot as usize * stride(class)) };
    unsafe { cell.write(0x7b) };
    assert!(span_base(cell, class) == span);
    assert!(page_base(cell).cast::<u8>() == raw);
    assert!(
        unsafe {
            span_base(cell, class)
                .add(SLAB_HEADER + slot as usize * stride(class))
                .read()
        } == 0x7b
    );
    kani::cover!(
        class == CLASSES - 1 && slot as usize + 1 == slots(class),
        "last slot of final class"
    );
    unsafe { std::alloc::dealloc(raw, layout) };
}
