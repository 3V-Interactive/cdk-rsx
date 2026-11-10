#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/reused-remote-domain.rs");
// send and every next-node input stay u64. The second node's declared Output
// becomes u32, so only an explicit check of that declaration can reject it.
reused_remote_memory!(u32);

fn main() {}
