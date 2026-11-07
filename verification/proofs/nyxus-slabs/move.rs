// This private affine capability must not be released twice by ordinary Rust.
fn moved_cell_is_rejected() {
    let mut image=LiveSpan {header:slab(0,Fields {free:NO_SLOT,bump:28,live:28,reserved:[0;SLAB_RESERVED]}),
        payload:[core::mem::MaybeUninit::uninit();224]};
    let pointer=&mut image.header as *mut Slab;
    let mut heap=Heap::empty();
    let live=LiveCell {bytes:&mut image.payload[..8]};
    let _first=live.release(&mut heap,pointer);
    let _duplicate=live.release(&mut heap,pointer);
}
