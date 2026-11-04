mod spec { include!("slab_support.rs"); }
use super::*;

#[kani::proof]
#[kani::unwind(80)]
fn negative_link_preserves_old_slab_predecessor() {
    let mut heap = HintedHeap::empty();
    let mut node = spec::slab(2);
    let mut head = spec::slab(2);
    head.previous = ptr::null_mut();
    heap.partial[2][CLASSES - 1] = &mut head;
    unsafe { heap.link_slab(&mut node, CLASSES - 1) };
    assert!(heap.partial[2][CLASSES - 1] == &mut node);
    assert!(node.next == &mut head && head.previous == &mut node);
    kani::cover!(head.previous == &mut node, "old head predecessor changes");
    assert!(head.previous.is_null(), "NEGATIVE_CONTROL_SLAB_PREDECESSOR");
}
