# wasm32 runtime port audit

Read-only audit of SDK base `f72ff17`,18October2026. The requested option retains
wasm64 as the default; it does not restore the upstream storage system.

* Store addresses, memory lengths, resource identities and stable allocator
  offsets already use64-bit values. StableMemory uses `stable64_*`, whose memory
  offset arguments remain64-bit on wasm32; a32-bit transient pointer is widened
  only for that system API. No255-region or256GiB limit follows from pointer width.
* The ordinary SDK/sys/executor and endpoint/root derives currently deliberately
  select only wasm64. Their target gates must admit both Wasm targets, keeping
  native descriptor generation separate. Pointer-shaped ic0 arguments use
  `usize`; fixed-width time/cycles/instruction values remain unchanged.
* The retained profile hardcodes a6GiB `usize` end. Exact4GiB must be represented
  as a64-bit exclusive end, including memory-size arithmetic. The existing
  bootstrap words can bind width32/64 and address limit without changing the
  64-bit profile's bytes. Cross-profile KEEP must reject before runtime reset.
* Runtime memory intrinsics, trap pointer arguments, linker flags and the final
  transformer must select the compiled target. The transformer also currently
  assumes i64 globals/data offsets and memory64 startup instructions. The tool
  lane owns this typed transformation and its validation tests.
* A significant safety blocker is the current native collection author API:
  `with_retained_arena` lends the whole arena as one Rust slice. On32-bit Rust a
  slice or individual allocation cannot exceed `isize::MAX`; total addressable
  Wasm memory can still be4GiB. A bounded arena capability must expose individual
  valid windows, never create a greater-than2GiB Rust slice, and preserve native
  collection node/segment access without scanning or copying the whole arena.
* Persisted native values are already pointer-free fixed-width primitives or
  explicit records; the derive includes size, alignment and offsets in their
  ABI. Raw pointers, Vec, bool and usize are not Retained scalars. The physical
  profile guard additionally prevents adopting another pointer-width image.

The implementation must qualify wasm32 high-address small-window access,
ordinary retained/stable operations, same-width KEEP, incompatible-width
rejection before reset, postfailure continued use and IC rollback. Existing64
behavior and instruction costs must be checked rather than assumed unchanged.
A single2GiB `Vec<u8>` is not a valid32-bit Rust allocation; this does not imply
that aggregate main-memory capacity is limited to2GiB.

## Implementation candidate

The shared platform profile preserves the existing wasm64 anchor bytes and adds
a wasm32 width/boundary profile. Its declared 4 GiB maximum stays u64; retained
windows stop one 64 KiB page earlier. Native traversal now receives a borrowed
`RetainedRegion`/`RetainedRegionMut`, with no whole-arena Rust slice. The raw
constructor validates u64 addresses once, then stores a pointer-sized extent.
Individual windows remain bounded to `isize::MAX`; high offsets use wrapping
pointer arithmetic only after complete-backing bounds/provenance admission.
Native collection algorithms, encodings and persisted geometry are unchanged.

Compile-fail examples cover callback escape, overlapping mutable windows and
mutation during a shared reborrow. Pure arithmetic tests exercise 2/4 GiB
boundaries without constructing invalid host pointers. Actual high-address IC
access, KEEP, rollback and matched target performance remain qualification gates.

The subsequent [actual IC qualification](runtime-qualification.md) passed the
large-window, shifted native Store, stable64 high-offset, KEEP and rollback gates.
Generated-root application checks and paired target performance remain separate
evidence, not inferred from this low-level fixture.
