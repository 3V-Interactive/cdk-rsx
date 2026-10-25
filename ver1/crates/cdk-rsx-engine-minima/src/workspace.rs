use crate::NODE_BYTES;

/// One node buffer, borrowed sequentially by any number of collections.
/// Owns no heap backing and never becomes persistent application data.
///
/// Only the stable source address requires node alignment. Keeping this byte
/// buffer at byte alignment avoids forcing a whole page allocation when callers
/// put it on the ordinary heap.
#[repr(transparent)]
pub struct NodeBuffer(pub [u8; NODE_BYTES]);
impl NodeBuffer {
    pub const fn new() -> Self {
        Self([0; NODE_BYTES])
    }
    pub fn workspace(&mut self) -> Workspace<'_> {
        Workspace::borrowed(self)
    }
}
impl Default for NodeBuffer {
    fn default() -> Self {
        Self::new()
    }
}
const _: () = assert!(core::mem::size_of::<NodeBuffer>() == NODE_BYTES);
const _: () = assert!(core::mem::align_of::<NodeBuffer>() == core::mem::align_of::<u8>());

/// A thin synchronous loan of the caller's reusable node buffer.
/// Views cannot outlive this loan or survive its next mutable overwrite.
pub struct Workspace<'a> {
    buffer: &'a mut NodeBuffer,
}
impl<'a> Workspace<'a> {
    pub fn borrowed(buffer: &'a mut NodeBuffer) -> Self {
        Self { buffer }
    }
    pub fn bytes(&self) -> &[u8; NODE_BYTES] {
        &self.buffer.0
    }
    pub fn bytes_mut(&mut self) -> &mut [u8; NODE_BYTES] {
        &mut self.buffer.0
    }
}
const _: () = assert!(core::mem::size_of::<Workspace<'static>>() == core::mem::size_of::<usize>());
