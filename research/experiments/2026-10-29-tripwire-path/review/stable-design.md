# Tripwire bytes into final persistent storage

2026-10-29. Source review began at SDK
`2b4884840bb97e8851d8d8a4b4a3203848e83606`. The subsequently authorized Hylix
constructor and its tests landed in SDK `392ad86`; Tripwire's allocator reader
optimization is a separate change owned by the other agent. This note records
source contracts and the selected implementation scope, not measured savings.
No Cargo, compiler, server, staging or commit commands were run by this author.

## Finding and selected scope

Retained Nyxus bytes can be the IC argument-copy destination itself: allocate
with `Nyxus`, read into that allocation, then move the same buffer into
`nyxus::Vec::from_std`. Hylix and Minima store payload in stable memory, so a
bounded heap span is needed between the IC argument read and stable write.
The IC reviewer confirmed there is no argument-storage-to-stable system call.

For this round, implement Hylix's storage-owned reader constructor and qualify
Nyxus/Hylix uploads. Keep Minima's current zeroing and owner contracts intact;
its byte-specific append improvement is a distinct follow-up. Tripwire remains
independent of all storage engines: it lends checked source ranges or allocates
through a caller-selected allocator; collections own destination creation,
initialization, publication and retirement.

## Current APIs and their actual costs

| Destination | Existing API | Bounded ingest implication |
| --- | --- | --- |
| Nyxus retained vector | [`Vec::from_std`](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs), allocator `Nyxus` | Adopts a `std::vec::Vec<u8, Nyxus>` without copying; a Global vector cannot be relabeled |
| Hylix immutable bytes | [`Blob::from_slice`, `read_range`](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/shared.rs) | Original constructor requires the full input borrow; range reads are already bounded |
| Hylix vector | [`Vec::reserve_exact`, `push`; `Queue::push_back`](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/sequence.rs) | Reservation avoids geometric relocation, but per-byte pushes still allocate/encode/write each element; this is an inefficient byte-stream adapter |
| Minima byte vector | [`FixedVec<u8>::extend_from_slice`](../../cdk-rsx/ver1/crates/cdk-rsx-collections-minima/src/indexed.rs) | Already permits bounded chunks, but requires source scratch plus a separate 4 KiB encoding workspace and encodes/copies each u8 |
| Minima collection storage | [`Collection::ensure_nodes`, `write_at`](../../cdk-rsx/ver1/crates/cdk-rsx-engine-minima/src/storage.rs) | Supplies the checked contiguous-byte sink needed by a future byte-specialized collection method; raw offsets do not grant ownership |

Do not use `SharedSlice::from_std_vec` as a claimed zero-copy Nyxus adoption:
its [implementation](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus/shared.rs)
allocates another building and moves the values. The retained vector wrapper is
the correct target for the direct-allocation claim.

## Hylix constructor now implemented

```rust,ignore
Blob::from_reader(
    len: usize,
    scratch: &mut [u8],
    fill: impl FnMut(usize, &mut [u8]) -> cdk_rsx_engine_hylix::Result<()>,
) -> Blob
```

The [implementation](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/shared.rs)
allocates exactly one logical block, then repeats:

1. Select `min(remaining, scratch.len())` initialized destination bytes.
2. Invoke the reader at the exact blob-relative offset, outside the provider
   borrow.
3. Take one short `with_storage` borrow and write that initialized span.
4. Construct the immutable `Blob { block, len }` only after full initialization.

Empty input creates the existing empty carrier without allocation or callback.
Nonempty input with empty scratch rejects before allocation. This constructor
changes no persisted carrier or encoding. It avoids assembling an additional
complete transient payload. The reader may use Tripwire, a byte slice or another
bounded source, without any collection dependency on Tripwire.

The provider-borrow ordering is deliberate: Hylix's
[`with_storage`](../../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/context.rs)
rejects reentrant access while its exclusive operation is borrowed. A general
reader callback must not run under that borrow. Actual module write guards still
obey their normal owner/alias checks.

## Initialization, zeroing and residual buffering

Hylix [`Storage`](../../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/arena.rs)
explicitly leaves new/reexposed allocation bytes unspecified and does not zero
unused capacity. A complete blob must initialize every logical byte before its
owning carrier is published. Partial initialization is not a valid empty/short
blob and cannot be exposed through a success result.

Hylix's [working set](../../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs)
still buffers storage writes. Defaults are 4 KiB segments and 256 segments;
resident payload can therefore be about 1 MiB plus metadata. A full-slice write
crossing segments currently creates an initialized temporary of the whole write
length; bounded constructor writes reduce that temporary to the chunk size.
Even a 4 KiB chunk may cross a segment boundary and need another bounded edit
buffer. The new API does **not** promise that total Hylix heap use is only 4 KiB,
that every stable write bypasses buffering, or that old-byte fetches disappear.

Minima [`Storage::allocate`](../../cdk-rsx/ver1/crates/cdk-rsx-engine-minima/src/storage.rs)
instead promises exclusive, all-byte-zero 64 KiB blocks. Fresh growth supplies
zeroes; reused blocks are explicitly cleared using a static 4 KiB zero span.
Removing those writes would break the current allocation contract. One-byte
`FixedVec<u8>` values densely fill 4 KiB nodes, so a future specialized
`extend_bytes(storage, bytes)` could reuse that exact representation and call
the private `Collection::write_at` without per-u8 encoding or a second workspace.
Known-length construction could also reserve its full block directory once.
Neither optimization requires exposing uninitialized stable data or changing
the provider's ownership checks.

## Ownership and failure boundary

Store the bytes beneath the service's own private memory key. Nyxus owns a
`Map<id, Vec<u8>>`; Hylix owns `Map<id, Blob>`. Construct the next complete value
before insertion. Moving the new owner into the map publishes it; an actual old
Hylix owner returned by insertion must be explicitly retired. Decoded `Read`
snapshots never manufacture another owner. Normal Hylix `Drop` is inert;
Minima `Collection::drop` returns only its own blocks through retained authority.

Check authorization, field bounds, declared sizes and normal business rejection
before destination mutation. Hylix's
[`using`](../../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/context.rs)
finalizes ordinary returned errors just like success; returning `Err` is not
rollback. The constructor traps/panics on reader or write failure after allocation.
The IC restores the whole execution. A native test host must restore complete
provider bytes **and** dependent retained/allocation state before reuse. No local
journal or retry identity is introduced. The
[native ownership tests](../../cdk-rsx/ver1/crates/cdk-rsx-collections/tests/hylix_ownership.rs)
exercise bounded fill, provider-borrow release, zero scratch, reader failure with
explicit host restoration, and replacement retirement.

Tripwire source/view lifetimes, Store guards, provider borrows and scratch loans
end within the same synchronous execution. A stored payload contains only its
engine's owning carrier and fully materialized bytes, never the request handle.

## Layering and qualification

The minimal layering is `Tripwire checked field → generic fill callback →
storage-owned constructor`. An engine-independent chunk pump can be convenience
code, but it must reject empty progress buffers for nonempty input and preserve
source versus sink failure boundaries. A callback does not permit assuming that
a safe arbitrary `Source` initialized uninitialized Rust memory; only an audited
IC/slice capability can justify such an optimization.

The fixture lives at
[`bench/protocols/tripwire-storage`](../../bench/protocols/tripwire-storage/CONTRACT.md).
Both codecs use the identical bounded Hylix constructor; only the source differs.
Nyxus compares ordinary decoded Global input moved into retained storage with
Tripwire's direct final allocation. Uploads perform no checksum or scan.
Verification reads every stored byte outside captured updates. First inserts
and replacements are separate measured cohorts; same-candidate KEEP and
post-publication trap rollback are additional checks, not assumed properties.
Root owns compilation, exact artifacts, IC execution and measurements.

Opaque byte ingestion is the initial scope. Streaming validated text requires
handling UTF-8 code points that straddle chunks; a `TextView` range that splits
a code point intentionally rejects. Do not silently treat independent 4 KiB
text chunks as complete text validation. Retained admission/source policy and
normal KEEP teardown remain required even where persisted field layouts match.
