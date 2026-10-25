#![feature(arbitrary_self_types_pointers)]
#[path = "../../../src/memory/mod.rs"]
mod memory;
use memory::cell;
fn main() {
    let store = cdk_rsx_store::Store::default();
    let cell = cell::Cell::new(0u64);
    let guard = store.read(|scope| cell.read(scope)).unwrap();
    let _ = *guard;
}
