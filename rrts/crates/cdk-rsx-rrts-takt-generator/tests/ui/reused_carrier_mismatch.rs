#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/reused-domain.rs");
// Both graph edges still connect identical tags. Only the reused Rust handler's
// second call disagrees: Result carries u32 but run accepts &u64 and returns u32.
reused_memory!(u32);

fn main() {}
