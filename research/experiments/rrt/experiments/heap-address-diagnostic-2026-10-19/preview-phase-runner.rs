// Reuse the qualified typed runner and exact workload; build.rs applies the
// bounded diagnostic patch to a compiler-tracked source input.
include!(concat!(env!("OUT_DIR"), "/runner.rs"));
