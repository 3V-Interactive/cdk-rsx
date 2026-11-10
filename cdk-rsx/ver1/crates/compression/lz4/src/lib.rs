//! LZ4 block compression with borrowed input and caller-owned output.
//!
//! The implementation starts from the pinned, licensed upstream source recorded
//! in `UPSTREAM.json`. IC system calls and scratch allocation belong to callers.
#![no_std]

pub use lz4_flex::block;
