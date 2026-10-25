//! Collections selected explicitly by their storage engine.
//! Nyxus carriers use persistent heap allocation; Hylix carriers use stable bytes.
//! Module ownership and lifecycle belong to Store.
#![feature(allocator_ext, btreemap_alloc)]
#![deny(unsafe_op_in_unsafe_fn)]
pub mod hylix;
pub mod nyxus;
include!(concat!(env!("OUT_DIR"), "/source_policy.rs"));
