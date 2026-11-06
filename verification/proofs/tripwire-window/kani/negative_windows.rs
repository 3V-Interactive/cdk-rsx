use super::*;
struct LengthSource;
impl Source for LengthSource {
    fn len(&self) -> usize { usize::MAX }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
}
#[kani::proof]
fn negative_nested_absolute_loses_the_original_source_origin() {
    let source = LengthSource;
    let parent = SourceWindow::new(&source, 7..19).unwrap();
    let child = parent.slice(3..8).unwrap();
    assert!(child.absolute(2, 1) == Ok(12), "true nested arithmetic retained before wrong-origin control");
    kani::cover!(child.absolute(2, 1).is_ok(), "valid nested negative-control read reached");
    assert!(child.absolute(2, 1) == Ok(2), "NEGATIVE_CONTROL_TRIPWIRE_WINDOW_ORIGIN");
}
#[kani::proof]
fn negative_absolute_wraps_the_relative_end() {
    let source = LengthSource;
    let window = SourceWindow::from_source(&source);
    assert!(window.absolute(usize::MAX, 1) == Err(Error::Bounds), "true overflow refusal retained before control");
    kani::cover!(window.absolute(usize::MAX, 1).is_err(), "overflow refusal negative-control reached");
    assert!(window.absolute(usize::MAX, 1).is_ok(), "NEGATIVE_CONTROL_TRIPWIRE_WINDOW_OVERFLOW");
}
