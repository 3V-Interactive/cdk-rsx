// Exact local contracts for the production intrusive page-bin operations.
mod spec { include!("buddy_support.rs"); }
use super::*;

// Keep literal proof instantiations tied to the actual product aliases.
const _: fn() -> Heap = heap::<2,1>;
const _: fn() -> HintedHeap = heap::<3,2>;

fn coordinate<const P: usize>() -> (usize, usize) {
    let band: u8 = kani::any();
    let order: u8 = kani::any();
    kani::assume((band as usize) < P && order < 8);
    (band as usize, order as usize)
}
fn heap<const B: usize, const P: usize>() -> AllocatorHeap<B, P> {
    let mut heap = AllocatorHeap::<B, P>::empty();
    // Other bins are arbitrary, never dereferenced by these local operations.
    // Preserving them is a frame claim, not a claim that these raw values form
    // a well-formed allocator. The selected bin uses distinct initialized objects.
    for band in 0..P {
        for order in 0..8 { heap.pages[band][order] = kani::any::<usize>() as *mut PageHeader; }
    }
    heap
}
fn payload(before: &PageHeader, after: &PageHeader) {
    for word in 0..8 { assert!(before.free[word] == after.free[word]); }
    assert!(before.live_spans == after.live_spans);
    assert!(before.available == after.available);
    assert!(before.nonempty_words == after.nonempty_words);
    assert!(before.band == after.band);
}
fn bin_frame<const B: usize, const P: usize>(before: [[*mut PageHeader; 8]; P], heap: &AllocatorHeap<B, P>,
             band: usize, order: usize, head: *mut PageHeader) {
    for b in 0..P {
        for o in 0..8 {
            assert!(heap.pages[b][o] == if b == band && o == order { head } else { before[b][o] });
        }
    }
}

fn link<const B: usize, const P: usize>() {
    let (band, order) = coordinate::<P>();
    let mut heap = heap::<B, P>();
    let mut node = spec::page(kani::any());
    let mut head = spec::page(kani::any());
    node.band = band as u8;
    head.previous = ptr::null_mut();
    let present: bool = kani::any();
    let old_head = if present { &mut head as *mut _ } else { ptr::null_mut() };
    heap.pages[band][order] = old_head;
    let bins = heap.pages;
    let node_before = spec::copied(&node);
    let head_before = spec::copied(&head);
    unsafe { heap.link_page(&mut node, order) };
    bin_frame(bins, &heap, band, order, &mut node);
    assert!(node.previous.is_null() && node.next == old_head);
    assert!(head.previous == if present { &mut node } else { head_before.previous });
    assert!(head.next == head_before.next);
    payload(&node_before, &node);
    payload(&head_before, &head);
    kani::cover!(present, "link before existing head");
    kani::cover!(!present, "link into empty bin");
}

fn unlink<const B: usize, const P: usize>() {
    let (band, order) = coordinate::<P>();
    let mut heap = heap::<B, P>();
    let mut node = spec::page(kani::any());
    let mut previous = spec::page(kani::any());
    let mut next = spec::page(kani::any());
    node.band = band as u8;
    let has_previous: bool = kani::any();
    let has_next: bool = kani::any();
    let prev_ptr = if has_previous { &mut previous as *mut _ } else { ptr::null_mut() };
    let next_ptr = if has_next { &mut next as *mut _ } else { ptr::null_mut() };
    node.previous = prev_ptr;
    node.next = next_ptr;
    previous.next = &mut node;
    next.previous = &mut node;
    let old_head = if has_previous { prev_ptr } else { &mut node };
    heap.pages[band][order] = old_head;
    let bins = heap.pages;
    let node_before = spec::copied(&node);
    let prev_before = spec::copied(&previous);
    let next_before = spec::copied(&next);
    unsafe { heap.unlink_page(&mut node, order) };
    bin_frame(bins, &heap, band, order, if has_previous { old_head } else { next_ptr });
    assert!(previous.previous == prev_before.previous);
    assert!(previous.next == if has_previous { next_ptr } else { prev_before.next });
    assert!(next.previous == if has_next { prev_ptr } else { next_before.previous });
    assert!(next.next == next_before.next);
    // Unlinked nodes deliberately retain their now-inactive link fields.
    assert!(node.previous == node_before.previous && node.next == node_before.next);
    payload(&node_before, &node);
    payload(&prev_before, &previous);
    payload(&next_before, &next);
    kani::cover!(has_previous && has_next, "unlink middle node");
    kani::cover!(!has_previous && has_next, "unlink head");
    kani::cover!(has_previous && !has_next, "unlink tail");
    kani::cover!(!has_previous && !has_next, "unlink sole node");
}

fn rebin<const B: usize, const P: usize>() {
    let (band, _) = coordinate::<P>();
    let old: u8 = kani::any();
    kani::assume(old <= 8);
    let old = old as usize;
    let mut heap = heap::<B, P>();
    let mut node = spec::page(kani::any());
    let mut previous = spec::page(kani::any());
    let mut next = spec::page(kani::any());
    let mut head = spec::page(kani::any());
    node.band = band as u8;
    let new = (0..8).rev().find(|&o| node.available & (1 << o) != 0).unwrap_or(8);
    let has_previous: bool = kani::any();
    let has_next: bool = kani::any();
    let has_head: bool = kani::any();
    let prev_ptr = if has_previous { &mut previous as *mut _ } else { ptr::null_mut() };
    let next_ptr = if has_next { &mut next as *mut _ } else { ptr::null_mut() };
    let head_ptr = if has_head { &mut head as *mut _ } else { ptr::null_mut() };
    node.previous = prev_ptr;
    node.next = next_ptr;
    previous.next = &mut node;
    next.previous = &mut node;
    head.previous = ptr::null_mut();
    let old_head = if has_previous { prev_ptr } else { &mut node };
    if old != 8 { heap.pages[band][old] = old_head; }
    if new != 8 && new != old { heap.pages[band][new] = head_ptr; }
    let bins = heap.pages;
    let node_before = spec::copied(&node);
    let prev_before = spec::copied(&previous);
    let next_before = spec::copied(&next);
    let head_before = spec::copied(&head);
    unsafe { heap.rebin_page(&mut node, old) };
    for b in 0..P {
        for o in 0..8 {
            let expected = if b == band && new != old {
                if o == new { &mut node as *mut _ }
                else if o == old { if has_previous { old_head } else { next_ptr } }
                else { bins[b][o] }
            } else { bins[b][o] };
            assert!(heap.pages[b][o] == expected);
        }
    }
    let unlink = old != new && old != 8;
    let link = old != new && new != 8;
    assert!(node.previous == if link { ptr::null_mut() } else { node_before.previous });
    assert!(node.next == if link { head_ptr } else { node_before.next });
    assert!(previous.previous == prev_before.previous);
    assert!(previous.next == if unlink && has_previous { next_ptr } else { prev_before.next });
    assert!(next.previous == if unlink && has_next { prev_ptr } else { next_before.previous });
    assert!(next.next == next_before.next);
    assert!(head.previous == if link && has_head { &mut node } else { head_before.previous });
    assert!(head.next == head_before.next);
    payload(&node_before, &node);
    payload(&prev_before, &previous);
    payload(&next_before, &next);
    payload(&head_before, &head);
    kani::cover!(old == new && old != 8, "same bin preserves links");
    kani::cover!(old == 8 && new != 8 && has_head, "absent page becomes a bin head");
    kani::cover!(old != 8 && new == 8 && has_previous && has_next, "exhausted middle page leaves bin");
    kani::cover!(old != new && old != 8 && new != 8 && has_head, "move page between occupied bins");
}

// Both supported heap policies instantiate the same unchanged proof bodies.
#[kani::proof] #[kani::unwind(10)]
fn page_link_exact_local_contract() { link::<3,2>(); }
#[kani::proof] #[kani::unwind(10)]
fn page_unlink_exact_local_contract() { unlink::<3,2>(); }
#[kani::proof] #[kani::unwind(10)]
fn page_rebin_exact_local_contract() { rebin::<3,2>(); }
#[kani::proof] #[kani::unwind(10)]
fn page_link_heap() { link::<2,1>(); }
#[kani::proof] #[kani::unwind(10)]
fn page_unlink_heap() { unlink::<2,1>(); }
#[kani::proof] #[kani::unwind(10)]
fn page_rebin_heap() { rebin::<2,1>(); }
