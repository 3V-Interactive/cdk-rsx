use super::*;
use std::cell::Cell;

struct LengthSource { length: usize, copies: Cell<usize> }
impl Source for LengthSource {
    fn len(&self) -> usize { self.length }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> {
        self.copies.set(self.copies.get() + 1);
        Err(Error::Source)
    }
}

#[kani::proof]
fn actual_nested_windows_keep_original_source_and_checked_extents() {
    let source = LengthSource { length: kani::any(), copies: Cell::new(0) };
    let a: usize = kani::any();
    let b: usize = kani::any();
    let c: usize = kani::any();
    let d: usize = kani::any();
    let offset: usize = kani::any();
    let count: usize = kani::any();
    let whole = SourceWindow::from_source(&source);
    assert!(whole.start == 0 && whole.length == source.length, "whole window carries source length without copying");
    let parent = SourceWindow::new(&source, a..b);
    let parent_valid = a <= b && b <= source.length;
    assert!(parent.is_ok() == parent_valid, "new accepts exactly ordered contained source ranges");
    if let Ok(parent) = parent {
        assert!(parent.start == a && parent.length as u128 == b as u128 - a as u128
            && core::ptr::addr_eq(parent.source, &source as &dyn Source), "parent retains exact original source and extent");
        let child = parent.slice(c..d);
        kani::cover!(c > d && child.is_err(), "reversed nested slice is rejected");
        kani::cover!(c <= d && d > parent.length && child.is_err(), "out of parent nested slice is rejected");
        let child_valid = c <= d && d as u128 <= b as u128 - a as u128;
        assert!(child.is_ok() == child_valid, "nested slice accepts exactly ordered contained relative ranges");
        if let Ok(child) = child {
            assert!(child.start as u128 == a as u128 + c as u128
                && child.length as u128 == d as u128 - c as u128
                && child.start as u128 + child.length as u128 <= source.length as u128
                && core::ptr::addr_eq(child.source, parent.source), "child arithmetic and identity refer to the same original source");
            let absolute = child.absolute(offset, count);
            let allowed = offset as u128 + count as u128 <= child.length as u128;
            assert!(absolute.is_ok() == allowed, "absolute accepts exactly a contained nonwrapping relative extent");
            assert!(absolute.is_err() || absolute.unwrap() as u128 == child.start as u128 + offset as u128,
                "successful absolute offset has the original source origin");
            kani::cover!(child.length == 0 && offset == 0 && count == 0 && absolute.is_ok(), "empty nested boundary is reachable");
            kani::cover!(a != 0 && c != 0 && count != 0 && absolute.is_ok(), "nonzero parent child and read origins are reachable");
            kani::cover!(offset.checked_add(count).is_none() && absolute.is_err(), "relative end overflow is rejected");
        }
    }
    assert!(source.copies.get() == 0, "constructing slicing and arithmetic never fetch source bytes");
    kani::cover!(a == usize::MAX && b == usize::MAX && source.length == usize::MAX && parent.is_ok(), "maximum empty source boundary is reachable");
    kani::cover!(a > b && parent.is_err(), "reversed parent is rejected");
    kani::cover!(a <= b && b > source.length && parent.is_err(), "out of source parent is rejected");
}

#[kani::proof]
fn actual_checked_arithmetic_rejects_overflow_even_for_unadmitted_internal_seed() {
    let source = LengthSource { length: usize::MAX, copies: Cell::new(0) };
    let start: usize = kani::any();
    let length: usize = kani::any();
    // An explicit arithmetic-only seed, not a claim of public constructor reachability.
    let window = SourceWindow { source: &source, start, length };
    let a: usize = kani::any();
    let b: usize = kani::any();
    let offset: usize = kani::any();
    let count: usize = kani::any();
    let sliced = window.slice(a..b);
    let permitted = a <= b && b <= length && start as u128 + a as u128 <= usize::MAX as u128;
    assert!(sliced.is_ok() == permitted, "slice checks every arithmetic guard on the explicit internal seed");
    let absolute = window.absolute(offset, count);
    let allowed = offset as u128 + count as u128 <= length as u128
        && start as u128 + offset as u128 <= usize::MAX as u128;
    assert!(absolute.is_ok() == allowed, "absolute checks both additions on the explicit internal seed");
    assert!(absolute.is_err() || absolute.unwrap() as u128 == start as u128 + offset as u128,
        "absolute never returns a wrapped offset");
    kani::cover!(a <= b && b <= length && start.checked_add(a).is_none() && sliced.is_err(), "internal slice origin overflow is rejected");
    kani::cover!(offset.checked_add(count).is_some() && offset + count <= length
        && start.checked_add(offset).is_none() && absolute.is_err(), "internal absolute origin overflow is rejected");
}
