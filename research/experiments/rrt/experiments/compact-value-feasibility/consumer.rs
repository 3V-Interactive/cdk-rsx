//! Deliberately has no unstable feature flags or extra generic bounds.
use compact_probe::{CellHandle, Compact, GenericHead, Native, generic_head_size, generic_roundtrip};

struct NotCopy(String);
impl Native for NotCopy { type Slot = [u64; 38]; }
#[repr(align(524288))]
#[derive(Clone, Copy)]
struct HugeAlignment([u8; 1]);
impl Native for HugeAlignment { type Slot = Self; }

fn generic_inline<T: Native, const N: usize>(slot: T::Slot) -> T::Slot {
    let value = Compact::<T, N>::from_inline(slot);
    generic_roundtrip::<T, N>(value).inline()
}
fn generic_fallback<T: Native, const N: usize>(cell: CellHandle) -> CellHandle {
    let value = Compact::<T, N>::from_cell(cell);
    generic_roundtrip::<T, N>(value).cell()
}
fn row<T: Native>(name: &str, wanted: usize) {
    let bytes = size_of::<Compact<T, 384>>();
    assert_eq!(bytes, wanted, "{name}");
    assert_eq!(size_of::<GenericHead<T>>(), generic_head_size::<T>());
    println!("{name},{},{bytes},{},{}", size_of::<T::Slot>(), align_of::<Compact<T, 384>>(), size_of::<GenericHead<T>>());
}
fn main() {
    println!("case,slot_bytes,compact_bytes,compact_align,generic_head_bytes");
    row::<u64>("tiny", 8);
    row::<NotCopy>("noncopy_medium", 304);
    row::<[u64; 128]>("fallback", 32);
    row::<[u8; 1_048_512]>("maximum_fallback", 32);
    row::<HugeAlignment>("aligned_fallback", 32);
    row::<()>("empty", 0);
    assert_eq!(generic_inline::<u64, 384>(73), 73);
    assert_eq!(generic_inline::<NotCopy, 384>([19; 38]), [19; 38]);
    assert_eq!(generic_inline::<(), 384>(()), ());
    let cell = CellHandle { image: [4; 16], slot: 123, serial: 456 };
    assert_eq!(generic_fallback::<[u64; 128], 384>(cell), cell);
    assert_eq!(generic_fallback::<[u8; 1_048_512], 384>(cell), cell);
    assert_eq!(generic_fallback::<HugeAlignment, 384>(cell), cell);
    assert_eq!(generic_fallback::<NotCopy, 64>(cell), cell);
    assert_eq!(generic_inline::<[u64; 128], 2048>([23; 128]), [23; 128]);
}
