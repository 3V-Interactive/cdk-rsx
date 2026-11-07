# Nyxus allocator entry, batch 12

Starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No product code changes.
This extends the source boundary in the
[fixed direct fallback](resize-entry-batch8.md) toward actual Nyxus
Allocator initialization and resize dispatch.

The [runner](../../tools/nyxus_allocator_entry.py) retains complete exact Nyxus
Allocator allocate/deallocate/grow/grow_zeroed/shrink and resize items, plus the
complete native backend allocation/deallocation/resize function bodies. It
stages the full actual platform Heap and priority source unchanged. It does not
supply a resize-result stub or replace the copy/classifier/zeroing algorithm.

An explicit local authority fixture supplies the backend `with` operation,
current placement priority and PageSource. Its unique context borrows a real
UnsafeCell owner; noncopy application owners borrow that context and consume
themselves through resize. The provider obtains actual Global allocations and
checks exact issued pointer/layout return before releasing physical storage.
The fixture replaces the production native global lock/TLS/BTreeMap topology;
that representation and its Rust permission refinement remain open. Kani
bounds/pointer checks do not prove the Rust alias model.

Initial feasibility checks cover zero-size entry at all native valid
power-of-two alignments, then source-owned initial allocation and equal-run
resize for symbolic old sizes 1–8/new sizes 1–16, changing alignment 64 to 128.
An arbitrary byte mask initializes only selected old logical bytes. Tests read
only those known initialized bytes and the newly zeroed extent; all remaining
logical bytes and spare page capacity may be uninitialized. This supplies no
initialization-state detector or proof that previously uninitialized bytes
remain uninitialized.

The actual static backend connection, general Layout domain, same-class and
moving/refusal composition, exact semantic/source/move controls, deductive
byte-state export and separate actual product native complement are pending.
The initial checks are feasibility work, not closure of the complete target.
Kani retains 90 seconds per harness, default safety/unwinding checks, one job,
and explicit unwind bounds 20 (zero) and 80 (physical-run caller). Toolchains
and caches are separate from the product compiler; no tool installation occurs.
