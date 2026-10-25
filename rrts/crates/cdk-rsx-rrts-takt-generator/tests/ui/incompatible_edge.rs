#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/domain.rs");
fixture_memory!(u32;);
mod generated {
    include!("../fixtures/controls.rs");
}
fn main() {}
