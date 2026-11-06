use super::*;
include!("publication_support.rs");
#[kani::proof]
#[kani::unwind(18)]
fn negative_partial_source_error_publishes_the_owner() {
    let source = PartialFailure { calls: Cell::new(0), changed: Cell::new(false) };
    let result = BytesView::<8>::new(&source, 0, 3).read_in(Global);
    assert!(source.calls.get() == 1 && source.changed.get() && matches!(result, Err(Error::Source)), "true partial write and source rejection retained before publication control");
    kani::cover!(source.changed.get(), "partial write publication control is reached");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_TRIPWIRE_PARTIAL_PUBLICATION");
}
#[kani::proof]
#[kani::unwind(18)]
fn negative_foreign_equal_length_span_publishes_the_destination() {
    let source = ForeignSource { calls: Cell::new(0) };
    let result = BytesView::<8>::new(&source, 0, 3).read_in(Global);
    assert!(source.calls.get() == 1 && matches!(result, Err(Error::Source)), "true foreign initialized span rejection retained before origin control");
    kani::cover!(result.is_err(), "foreign initialized origin control reached");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_TRIPWIRE_FOREIGN_PUBLICATION");
}
#[kani::proof]
#[kani::unwind(18)]
fn negative_same_start_short_span_publishes_the_full_destination() {
    let source = ShortSource { calls: Cell::new(0) };
    let result = BytesView::<8>::new(&source, 0, 3).read_in(Global);
    assert!(source.calls.get() == 1 && matches!(result, Err(Error::Source)), "true same-start short span rejection retained before length control");
    kani::cover!(result.is_err(), "short initialized length control reached");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_TRIPWIRE_SHORT_PUBLICATION");
}
