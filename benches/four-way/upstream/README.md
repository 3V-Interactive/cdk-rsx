# Upstream four-way comparison fixture

This isolated fixture preserves the released upstream runtime and stable storage.
It uses **ic-cdk 0.20.3**, **ic-stable-structures 0.7.2**, **ic0 1.2.0** and
**candid 0.10.38**, following the read-only sibling `/srv/shared/code/cdk-rs-bench`.
The exact dependencies are locked. The compiler is nightly-2026-10-15, matching
RSX, with release thin LTO, one codegen unit and SIMD128.

The target is **wasm32-unknown-unknown**. Upstream stable-structures 0.7.2 selects
`Ic0StableMemory` only for wasm32; its other targets select host `VectorMemory`.
Using wasm32 keeps the published library unmodified and measures real IC stable
memory. This is a comparison of deployed stacks; pointer width and runtime also
differ from RSX. There is no RSX runtime, allocator, storage or macro dependency.

`Kind::StableMap` selects `StableBTreeMap<u64,u64,DefaultMemoryImpl>` directly,
without a virtual-memory manager. `Kind::HeapBTreeMap` is a supplementary
`std::collections::BTreeMap<u64,u64>` control in the same upstream runtime.
The protocol source is copied byte-for-byte from the qualified RSX commit
`b12e473` and uses only Candid/Serde. Shared driver population order, batches and
key traces determine the workload. Normal measurements use ordinary ic-cdk
endpoints and include thread-local access in their body timer.

V1 and `business-two` V2 have identical persisted map types. Init and post-upgrade
eagerly call the normal `StableBTreeMap::init`; post-upgrade reopens the persisted
header/allocator without copying or traversing entries. There is no pre-upgrade
hook. Heap state disappears during normal upgrade. `hook_statistics` exposes
only the post-upgrade map-reopen interval; host-observed total upgrade debit is
the complete cost. A non-default sentinel can be saved with `qualification_put`
and checked after the first measured post-upgrade read.

`benchmark_warmup` is an empty update and accesses neither collection. The driver
must call it before each isolated measurement or 32-call sequence and take its
cycle baseline afterwards, without extra calls between the 32 measured calls.
It must not verify or query state before the first measured post-upgrade lookup.

`diagnostic_get` and `diagnostic_heap` are separate fixed-stack transport probes:
canonical one-Nat64 Candid request (15 bytes), three-Nat64 reply (33 bytes) holding
value/start/end. They bypass Candid decoding and executor allocation deliberately;
these results must remain separate from normal application endpoint measurements.
They load the same populated collections and do not prewarm data before timing.

All endpoints are unauthenticated local benchmark fixtures. Mutation/trap,
post-upgrade and full-value checks are performed by the shared PocketIC16 driver.

## Build and provenance

Run `bash benches/four-way/upstream/build.sh` from the repository checkout. It uses
the repository-local compiler, builds both revisions with `--locked --offline`,
checks unchanged compiled source inputs, and writes `artifacts/v1.wasm`,
`artifacts/v2.wasm` plus their hashes and compiler/dependency receipts. Artifacts
and target caches are ignored. `fingerprint.py` can verify the deployed input
manifest again immediately before and after a run.

The checked-in evidence records the initial build at
`tmp/2026-10-18-four-way-comparison/upstream`. The source files in this directory
are byte-identical to those compiled inputs. Its two Wasms are each 797,509 bytes;
V1 SHA-256 is `8504565c26f12055ac89802e0e64763687c250d04c58cde5980789a77a763cb4`,
V2 is `e12f164c8c241bb1fdee78a5f49d683f8ca85b28d0e5b77d29e91b56f2c4a1b0`.
The complete 75 registry dependency versions and checksums match the sibling's
original lockfile. An independent cached-source audit compared all 3,084 extracted
files with their `.crate` archive entries and verified every archive SHA-256
against the lockfile; no modifications or mismatches were found. The compressed
per-package receipt is `evidence/registry-source-audit.json.gz`.
These are build receipts, not a claim that the comparison or
lifecycle tests have already passed; those results belong to the shared runner.
