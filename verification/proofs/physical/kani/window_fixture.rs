// This is an exclusive byte window, not a page_pool::Backing implementation.
// The runner appends the verbatim private read/write items in an impl Window.
use core::{marker::PhantomData, ptr};
const _: () = { assert!(usize::BITS == 64); assert!(cfg!(target_endian = "little")); };

struct WindowBacking<'a> {
    pointer: *mut u8,
    _loan: PhantomData<&'a mut [u8; 24]>,
}
impl WindowBacking<'_> {
    fn control_ptr(&self) -> *mut u8 { self.pointer }
}
struct Window<'a> { backing: WindowBacking<'a> }
impl<'a> Window<'a> {
    fn new(bytes: &'a mut [u8; 24]) -> Self {
        Self { backing: WindowBacking { pointer: bytes.as_mut_ptr(), _loan: PhantomData } }
    }
}
