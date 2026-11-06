use super::*;
use crate::SliceSource;
use std::{alloc::Global, cell::Cell};

struct PartialFailure { calls: Cell<usize>, changed: Cell<bool> }
impl Source for PartialFailure {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        if let Some(first) = out.first_mut() { first.write(93); self.changed.set(true); }
        Err(Error::Source)
    }
}
struct ForeignSource { calls: Cell<usize> }
impl Source for ForeignSource {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        // Safe source: return a fully initialized, live equal-length foreign span.
        // Leaking this small fixture allocation supplies its lifetime explicitly.
        Ok(Box::leak(vec![71; out.len()].into_boxed_slice()))
    }
}
struct ShortSource { calls: Cell<usize> }
impl Source for ShortSource {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        let length = out.len() - 1;
        for byte in &mut out[..length] { byte.write(37); }
        Ok(unsafe { out[..length].assume_init_mut() })
    }
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_read_in_publishes_exact_slice_source_bytes() {
    let input: [u8; 8] = kani::any();
    let source = SliceSource::new(&input);
    let offset: usize = kani::any();
    let count = kani::any::<usize>() % 5;
    let view = BytesView::<8>::new(&source, offset, count);
    let result = view.read_in(Global);
    // Empty read_in returns its empty owner before fetching the source.
    let permitted = count == 0 || offset as u128 + count as u128 <= input.len() as u128;
    assert!(result.is_ok() == permitted, "read_in publishes only empty owners or a complete admitted SliceSource range");
    if let Ok(bytes) = result {
        assert!(bytes.len() == count, "published Vec has exactly the initialized source length");
        for i in 0..count {
            assert!(bytes[i] == input[offset + i], "published Vec bytes come from the original source range");
        }
    }
    kani::cover!(count > 0 && offset > 0 && permitted, "nonzero-origin owned SliceSource publication is reachable");
    kani::cover!(count == 0 && offset == usize::MAX, "empty owner fetches no out-of-range source bytes");
    kani::cover!(count > 0 && offset.checked_add(count).is_none(), "owned source overflow rejection is reachable");
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_read_in_rejects_partial_error_without_publishing_an_owner() {
    let source = PartialFailure { calls: Cell::new(0), changed: Cell::new(false) };
    let count = 1 + kani::any::<usize>() % 4;
    let result = BytesView::<8>::new(&source, 0, count).read_in(Global);
    assert!(source.calls.get() == 1 && source.changed.get(), "partial-write error is actually invoked after modifying spare storage");
    assert!(matches!(result, Err(Error::Source)), "partial source error publishes no successful Vec owner");
    kani::cover!(source.changed.get() && result.is_err(), "modified unpublished storage on source error is reachable");
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_read_in_rejects_equal_length_foreign_origin() {
    let source = ForeignSource { calls: Cell::new(0) };
    let count = 1 + kani::any::<usize>() % 4;
    let result = BytesView::<8>::new(&source, 0, count).read_in(Global);
    assert!(source.calls.get() == 1, "safe equal-length foreign initialized source is actually called");
    assert!(matches!(result, Err(Error::Source)), "foreign initialized bytes never publish the uninitialized destination owner");
    kani::cover!(result.is_err(), "equal-length wrong-origin source rejection is reachable");
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_read_in_rejects_same_start_short_initialized_span() {
    let source = ShortSource { calls: Cell::new(0) };
    let count = 2 + kani::any::<usize>() % 3;
    let result = BytesView::<8>::new(&source, 0, count).read_in(Global);
    assert!(source.calls.get() == 1, "safe same-start short source is actually called");
    assert!(matches!(result, Err(Error::Source)), "short initialized destination prefix never publishes the full Vec owner");
    kani::cover!(result.is_err(), "same-origin incomplete source rejection is reachable");
}
