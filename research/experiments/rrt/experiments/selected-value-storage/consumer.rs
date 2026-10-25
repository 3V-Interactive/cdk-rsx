//! Deliberately no compiler feature flags, extra generic bounds or new trait impl items.
use selected_buffer_probe::*;

struct Custom(String);
impl Native for Custom { type Slot = u64; }
// Custom unsafe Retained implementation keeps the trait's fixed-buffer default.
#[derive(Clone, Copy)]
struct CustomSlot(u64);
unsafe impl Retained for CustomSlot {}

fn generic<T: Native>(slot: T::Slot) -> T::Slot {
    generic_roundtrip(ValueSlot::<T>::inline(slot)).read_inline()
}
fn fallback<T: Native>(image: CellImage) -> CellImage {
    generic_roundtrip(ValueSlot::<T>::cell(image)).read_cell()
}
fn row<T: Native>(name: &str, wanted: usize, wanted_align: usize) {
    assert_eq!(size_of::<ValueSlot<T>>(), wanted, "{name}");
    assert_eq!(align_of::<ValueSlot<T>>(), wanted_align, "{name}");
    assert_eq!(size_of::<Head<T, u32>>(), generic_head_size::<T, u32>());
    println!("{name},{},{wanted},{wanted_align},{}", size_of::<T::Slot>(), size_of::<Head<T, u32>>());
}
fn main() {
    println!("case,slot_bytes,value_bytes,value_alignment,generic_head_bytes");
    row::<u64>("scalar", 8, 1);
    row::<Medium>("concrete_noncopy304", 304, 1);
    row::<Maximum>("maximum_fallback", 32, 1);
    row::<OverAligned>("overaligned_fallback", 32, 1);
    row::<()>("empty", 0, 1);
    row::<Generic<u64>>("generic_fixed", 384, 8);
    row::<Custom>("custom_native_existing_slot", 8, 1);
    row::<CustomSlot>("custom_retained_fixed", 384, 8);
    row::<Recursive>("recursive_cell", 32, 1);
    row::<[u64; 38]>("generic_array_fixed", 384, 8);
    assert_eq!(generic::<u64>(7), 7);
    assert_eq!(generic::<Medium>(MediumSlot([9; 38])).0, [9; 38]);
    assert_eq!(generic::<()>(()), ());
    assert_eq!(generic::<Generic<u64>>(GenericSlot { counter: 3, value: 5 }).value, 5);
    assert_eq!(generic::<Custom>(11), 11);
    assert_eq!(generic::<CustomSlot>(CustomSlot(13)).0, 13);
    assert_eq!(generic::<[u64; 38]>([17; 38]), [17; 38]);
    let image = CellImage { store: [19; 16], slot: 23, serial: 29 };
    assert_eq!(fallback::<Maximum>(image), image);
    assert_eq!(fallback::<OverAligned>(image), image);
    assert_eq!(generic::<Recursive>(RecursiveSlot { next: Cell::new(image) }).next.image, image);
}
