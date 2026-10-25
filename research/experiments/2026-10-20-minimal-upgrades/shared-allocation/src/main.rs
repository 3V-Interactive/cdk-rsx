#![feature(arbitrary_self_types_pointers)]
use srrt_arena::{RetainedData, SharedSlice, SharedString};

#[repr(C)]
#[repr(align(256))]
#[derive(Clone, Copy, RetainedData)]
struct Aligned(u64);
#[repr(C)]
#[derive(RetainedData)]
struct Root {
    bytes: SharedSlice<u8>,
    children: SharedSlice<u32>,
    route: SharedString,
    aligned: SharedSlice<Aligned>,
}
const PHYSICAL: srrt_abi::Physical = srrt_abi::physical::<Root>();
fn main() {
    let mut headers = 0;
    PHYSICAL.visit(|name, _, _| {
        headers += usize::from(name.starts_with("srrt_arena::shared::Header<"));
    });
    assert_eq!(headers, 3, "actual headers for all element types");
    assert_ne!(PHYSICAL.digest(), [0; 32]);
    let value = Root {
        bytes: SharedSlice::from_slice(&[3, 5, 8]),
        children: SharedSlice::from_slice(&[1, 2]),
        route: "replay.\u{3b1}".into(),
        aligned: SharedSlice::copy_from_slice(&[Aligned(7)]),
    };
    let alias = value.bytes.clone();
    assert!(SharedSlice::ptr_eq(&value.bytes, &alias));
    let start = alias.as_ptr() as usize;
    assert!(srrt_arena::contains(start..start + alias.len()));
    assert_eq!(&*value.route, "replay.\u{3b1}");
    assert_eq!(value.aligned.as_ptr() as usize % 256, 0);
    assert_eq!(value.aligned[0].0, 7);
    println!("actual shared headers, full element graph, retained alias and UTF-8 pass");
}
