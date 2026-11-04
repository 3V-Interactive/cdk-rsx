use super::*;

const _: [(); 64] = [(); usize::BITS as usize];

#[kani::proof]
fn small_layout_geometry() {
    let size: u16 = kani::any();
    let exponent: u8 = kani::any();
    kani::assume(size as usize <= SMALL_MAX);
    kani::assume(exponent <= 5);
    let alignment = 1usize << exponent;
    let layout = Layout::from_size_align(size as usize, alignment).unwrap();
    let class = small_class(layout).expect("every admitted small layout has a class");
    assert!(class < CLASSES);
    let stride = stride(class);
    let span = span_bytes(class);
    assert!(stride >= layout.size().max(1));
    assert!(stride.is_multiple_of(alignment));
    assert!(SLAB_HEADER.is_multiple_of(alignment));
    assert!(span.is_power_of_two() && span >= MIN_BLOCK && span <= PAGE / 2);
    assert!(span_order(class) < ORDERS);
    assert!(block_bytes(span_order(class)) == span);
    assert!(slots(class) > 0 && slots(class) <= u16::MAX as usize);
    assert!(slots(class) >= if stride <= 4096 { 2 } else { 1 });
    let slot: u16 = kani::any();
    kani::assume((slot as usize) < slots(class));
    let offset = SLAB_HEADER + slot as usize * stride;
    assert!(offset.is_multiple_of(alignment));
    assert!(offset + layout.size().max(1) <= span);
    // Arithmetic header recovery, separate from the pointer-model fit harness.
    assert!(offset & !(span - 1) == 0);
    kani::cover!(size == 0, "zero-size small layout");
    kani::cover!(
        size as usize == SMALL_MAX && alignment == 32,
        "largest small layout"
    );
}

#[kani::proof]
fn classifier_covers_valid_layouts() {
    let size: usize = kani::any();
    let exponent: u8 = kani::any();
    kani::assume(exponent < usize::BITS as u8);
    let Ok(layout) = Layout::from_size_align(size, 1usize << exponent) else {
        return;
    };
    assert!(small_class(layout).is_some() == (size.max(1) <= SMALL_MAX && layout.align() <= 32));
    kani::cover!(
        size == SMALL_MAX + 1 && layout.align() == 1,
        "large direct-run request"
    );
    kani::cover!(
        size == 1 && layout.align() == 64,
        "overaligned direct-run request"
    );
}

#[kani::proof]
fn direct_run_geometry() {
    let size: usize = kani::any();
    let exponent: u8 = kani::any();
    kani::assume(exponent < usize::BITS as u8);
    let Ok(layout) = Layout::from_size_align(size, 1usize << exponent) else {
        return;
    };
    // Independent wide-integer specification: ceil(bytes / 65536).
    let logical = size.max(1) as u128;
    let pages = logical.div_ceil(PAGE as u128);
    let rounded = pages * PAGE as u128;
    let actual = run_geometry(layout);
    assert!(actual.is_some() == (rounded <= isize::MAX as u128));
    if let Some((count, alignment_pages)) = actual {
        assert!(count as u128 == pages);
        assert!(count > 0);
        assert!(count * PAGE >= size.max(1));
        assert!(count * PAGE <= isize::MAX as usize);
        assert!(alignment_pages > 0 && alignment_pages.is_power_of_two());
        assert!(alignment_pages * PAGE == layout.align().max(PAGE));
    }
    kani::cover!(size == 0 && exponent == 63, "zero-size extreme alignment");
    kani::cover!(actual.is_none(), "rounded run exceeds isize bound");
    kani::cover!(
        actual.is_some_and(|(count, _)| count == isize::MAX as usize / PAGE),
        "largest admitted run count"
    );
}

#[kani::proof]
fn priority_band_roundtrip() {
    let priority = crate::allocation::WritePriority(kani::any());
    let band = priority.band();
    assert!(band < BANDS);
    assert!(crate::allocation::WritePriority::from_band(band).band() == band);
    assert!(page_band::<1>(band) == 0);
    assert!(page_band::<2>(band) < PAGE_BANDS);
}
