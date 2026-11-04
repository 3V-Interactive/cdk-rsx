// Actual production intrusive slab-list effects, both supported heap policies.
mod spec { include!("slab_support.rs"); }
use super::*;

fn link<const B: usize, const P: usize>() {
    let (domain, class, qd, qc, qb, qo) = spec::coordinates::<B, P>();
    let mut heap = spec::heap::<B, P>();
    let mut node = spec::slab(domain as u8);
    let mut head = spec::slab(kani::any());
    head.previous = ptr::null_mut();
    let present: bool = kani::any();
    let old_head = if present { &mut head as *mut _ } else { ptr::null_mut() };
    heap.partial[domain][class] = old_head;
    let queried = heap.partial[qd][qc];
    let page = heap.pages[qb][qo];
    let node_before = spec::copied(&node);
    let head_before = spec::copied(&head);
    unsafe { heap.link_slab(&mut node, class) };
    assert!(heap.partial[domain][class] == &mut node);
    assert!(heap.partial[qd][qc] == if qd == domain && qc == class {
        &mut node
    } else { queried });
    assert!(heap.pages[qb][qo] == page);
    assert!(node.previous.is_null() && node.next == old_head);
    assert!(head.previous == if present { &mut node } else { head_before.previous });
    assert!(head.next == head_before.next);
    spec::payload(&node_before, &node);
    spec::payload(&head_before, &head);
    kani::cover!(present, "link before existing slab");
    kani::cover!(!present, "link into empty partial list");
    kani::cover!(domain == B - 1 && class == CLASSES - 1, "last domain and class");
}

fn unlink<const B: usize, const P: usize>() {
    let (domain, class, qd, qc, qb, qo) = spec::coordinates::<B, P>();
    let mut heap = spec::heap::<B, P>();
    let mut node = spec::slab(domain as u8);
    let mut previous = spec::slab(kani::any());
    let mut next = spec::slab(kani::any());
    let has_previous: bool = kani::any();
    let has_next: bool = kani::any();
    let prev_ptr = if has_previous { &mut previous as *mut _ } else { ptr::null_mut() };
    let next_ptr = if has_next { &mut next as *mut _ } else { ptr::null_mut() };
    node.previous = prev_ptr;
    node.next = next_ptr;
    previous.next = &mut node;
    next.previous = &mut node;
    // The prefix before a nonnull predecessor is opaque to unlink. Its
    // selected head may be any raw value and must remain exactly unchanged.
    let old_head = if has_previous { heap.partial[domain][class] } else { &mut node };
    heap.partial[domain][class] = old_head;
    let queried = heap.partial[qd][qc];
    let page = heap.pages[qb][qo];
    let node_before = spec::copied(&node);
    let prev_before = spec::copied(&previous);
    let next_before = spec::copied(&next);
    unsafe { heap.unlink_slab(&mut node, class) };
    let new_head = if has_previous { old_head } else { next_ptr };
    assert!(heap.partial[domain][class] == new_head);
    assert!(heap.partial[qd][qc] == if qd == domain && qc == class { new_head } else { queried });
    assert!(heap.pages[qb][qo] == page);
    assert!(previous.previous == prev_before.previous);
    assert!(previous.next == if has_previous { next_ptr } else { prev_before.next });
    assert!(next.previous == if has_next { prev_ptr } else { next_before.previous });
    assert!(next.next == next_before.next);
    assert!(node.previous == node_before.previous && node.next == node_before.next);
    spec::payload(&node_before, &node);
    spec::payload(&prev_before, &previous);
    spec::payload(&next_before, &next);
    kani::cover!(has_previous && has_next, "unlink middle slab");
    kani::cover!(!has_previous && has_next, "unlink head slab");
    kani::cover!(has_previous && !has_next, "unlink tail slab");
    kani::cover!(!has_previous && !has_next, "unlink sole slab");
}

fn roundtrip<const B: usize, const P: usize>() {
    let (domain, class, qd, qc, qb, qo) = spec::coordinates::<B, P>();
    let mut heap = spec::heap::<B, P>();
    let mut node = spec::slab(domain as u8);
    let mut head = spec::slab(kani::any());
    head.previous = ptr::null_mut();
    let present: bool = kani::any();
    let old_head = if present { &mut head as *mut _ } else { ptr::null_mut() };
    heap.partial[domain][class] = old_head;
    let queried = heap.partial[qd][qc];
    let page = heap.pages[qb][qo];
    let node_before = spec::copied(&node);
    let head_before = spec::copied(&head);
    unsafe { heap.link_slab(&mut node, class); heap.unlink_slab(&mut node, class); }
    assert!(heap.partial[domain][class] == old_head);
    assert!(heap.partial[qd][qc] == queried);
    assert!(heap.pages[qb][qo] == page);
    assert!(head.previous == head_before.previous && head.next == head_before.next);
    // Removed nodes keep inactive links; these are not restored by unlink.
    assert!(node.previous.is_null() && node.next == old_head);
    spec::payload(&node_before, &node);
    spec::payload(&head_before, &head);
    kani::cover!(present, "roundtrip occupied list");
    kani::cover!(!present, "roundtrip empty list");
}

#[kani::proof] #[kani::unwind(80)]
fn slab_link_heap() { link::<2, 1>(); }
#[kani::proof] #[kani::unwind(80)]
fn slab_link_hinted() { link::<3, 2>(); }
#[kani::proof] #[kani::unwind(80)]
fn slab_unlink_heap() { unlink::<2, 1>(); }
#[kani::proof] #[kani::unwind(80)]
fn slab_unlink_hinted() { unlink::<3, 2>(); }
#[kani::proof] #[kani::unwind(80)]
fn slab_roundtrip_heap() { roundtrip::<2, 1>(); }
#[kani::proof] #[kani::unwind(80)]
fn slab_roundtrip_hinted() { roundtrip::<3, 2>(); }
