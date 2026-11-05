//! Native control for the difference between a raw place and a function argument.
#[derive(Default)]
struct Header { words: [u64; 8] }
fn switch(pointer: &mut *mut Header, replacement: *mut Header) -> usize {
    *pointer = replacement;
    0
}
unsafe fn reborrow<'a>(pointer: *mut Header) -> &'a mut Header { unsafe { &mut *pointer } }
fn main() {
    let mut first = Header::default();
    let mut second = Header::default();
    let mut pointer = &mut first as *mut Header;
    unsafe { (*pointer).words[switch(&mut pointer, &mut second)] = 7; }
    assert_eq!(first.words[0], 0);
    assert_eq!(second.words[0], 7);
    pointer = &mut first;
    unsafe { (*reborrow(pointer)).words[switch(&mut pointer, &mut second)] = 9; }
    assert_eq!(first.words[0], 9);
    assert_eq!(second.words[0], 7);
    println!("RAW_PLACE_DEFERS_BASE; FUNCTION_ARGUMENT_CAPTURES_BASE");
}
