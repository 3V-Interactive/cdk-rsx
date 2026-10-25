#![feature(arbitrary_self_types_pointers)]
#[path = "../../../src/memory/mod.rs"]
mod memory;
use memory::cell;
fn main() {
    let store = cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let cell = cell::Cell::new(0u64);
    store
        .read(|scope| {
            *cell.write(scope)? = 1;
            Ok(())
        })
        .unwrap();
}
