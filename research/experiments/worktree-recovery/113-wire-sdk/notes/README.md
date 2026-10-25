# cdk-rsx

A Rust canister SDK and persistent Store for the Internet Computer, using wasm64.
One actor root owns composable module memory across retained and stable storage,
with typed collections, scoped service access and explicit root upgrades.
The `cdk-rsx-store` crate supplies persistence and lifecycle machinery;
`cdk-rsx-collections` supplies the standard data structures. Independent crates
can implement structures through the same public Store interface.
This is an unreleased prototype; its internal formats and APIs may change.

- [Implementation and build instructions](ver1/README.md)
- [Build an independent application](ver1/BUILDING.md)
- [Memory organization and upgrade conventions](convention.md)
- [Store architecture whitepaper](ver1/design/kernel.md)
- [Working-set placement proposal and simulations](memorywhitepaper.md)
- [Example canisters](ver1/docs/examples.md) and [scoped collection APIs](ver1/docs/collections.md)
- [Direct retained Map, HashMap and Vec](ver1/docs/retained.md), composed with stable collections
- [Runtime memory and serialization costs](ver1/docs/runtime-memory.md)
- [Opt-in page profiling](ver1/docs/page-profile.md) and [IC page-charge research](research/page-profiling/README.md)
- [Bounded public Wire interfaces and clients](ver1/docs/wire.md)
- [Application testing with PocketIC clients](ver1/docs/testing.md)
- [Hash tables, byte-prefix maps and approximate membership](ver1/docs/hash-and-prefix.md)
- [Benchmarks](bench/README.md), [selected results](bench-2026-10-18-bulk-comparison.md)
- [Historical application target comparison](bench-2026-10-18-143100-app-targets.md)
- [Representative Map call averages](research/2026-10-18-representative-map-traces.md)
- [Native retained component measurements](bench/retained-native/benchmark-2026-10-18.md)
- [Research and design evidence](research/README.md)

The implementation, SDK crates and example canisters live in `ver1/`.
`bench/` contains the benchmark canisters and runners. `research/` contains
investigations, isolated experiments, textual source snapshots and recorded data.
The SDK fork retains its [upstream provenance](ver1/crates/cdk-rsx/UPSTREAM.md)
and package license files.

The selected [bulk construction and migration](research/2026-10-18-bulk-construction.md)
changes come from isolated experiments and matched IC gates.
The Map writer preserves ordinary allocation history; allocator trimming avoids
repeated searches. Hash conversion reads its frozen source directly and keeps
ordinary target insertion. Source-consuming migration and Hash regrouping remain
rejected research. All final native/static checks and thirty fresh correctness
Wasms pass; the report preserves measured tradeoffs and exact source boundaries.

The SDK includes ordered maps and sets, hash maps and sets, byte-prefix maps,
spatial trees, sequences, cells, blobs and Bloom filters. See
[verification](ver1/docs/verification.md) for exact qualified source revisions,
actual IC tests and remaining limits. Historical reports preserve measured
tradeoffs separately from current implementation documentation.

## What is versioned

Git includes source code, build configuration, lockfiles, documentation,
benchmark JSON/CSV results and artifact manifests. Build targets, downloaded
toolchains, dependency caches, temporary files, logs, compiled Wasm/native
executables and packaged snapshots are ignored. They remain on the original
development machine; ignoring them does not delete them.

Historical evidence manifests retain the hashes and paths recorded during each
run. Some referenced binaries, archives and logs are therefore intentionally
absent from a Git checkout. Consult each cohort's reproduction instructions to
build artifacts; reading the committed results does not require those binaries.
Historical experiments may also refer to the original workspace or neighboring
read-only checkouts. Use the implementation guide for the supported build setup.
