# Typed private wide-value slots, 2026-10-19

The isolated `IndirectMap<K,V>` candidate owns one resource for a compact sorted
index and every wide V slot. It eliminates the per-value resource without the
large B-tree slack of storing full V slots in its nodes. This is a native
mechanism proof, with no Takt adoption, app build, IC qualification or Motoko
throughput claim yet. The baseline is exact `3a2c1606`; Store and all Takt runtime
source remain byte-identical to that baseline. The pending SDK singleton-edge
replacement experiment is not included.

The [collection](../../../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs)
reuses native Map's B-tree algorithms through private typed-contract helpers.
Existing Map retains its format, ABI, schema, rank and behavior. Safe public
callers cannot supply arbitrary kind/schema/rank claims. The new collection's
contract includes actual K/V descendants, its compact index geometry and private
slot geometry. Its rank describes actual V references, rather than the scalar
addresses stored in the index. K must have a compiled reference-free graph;
nonempty V slots must fit `MAX_PRIVATE_SLOT`, checked during compilation.

An existing value is found through the current admitted index before any private
read or write. Insert/replacement reconciles V's complete reference multiset with
ordinary `ReferenceChanges`, including repeated aliases, attaching positive
deltas before releasing negative ones. A new slot is zero-initialized by the
existing private allocator. V writes directly into that initialized extent under
one exclusive arena loan; existing padding remains initialized for valid custom
writers that leave padding untouched. The private index link is published only
after V initialization. The normal empty checked write batch publishes a fresh
revision from the current descriptor after any index-root growth. Every mutation
failure aborts; no backing pointer, slice or address escapes to application code.

Removal copies the old V, removes its index link, releases its owning references
and frees the private slot. Scope-bound disposal still permits child detach and
reattach within that command. Whole-container retirement uses the aggregated
owning graph and Store's existing bounded graph/block/private-pool reclamation.
It does not walk all V values during command finalization. This is internal
collection storage, not a general externally retained local-key arena.

One earlier wrapper kept a separate owner resource plus a native index resource.
It improved populated cases but regressed singleton admission, and is archived
under [two-resource evidence](evidence/two-resource/). A later staging-buffer
version correctly zeroed its complete byte extent after independent review
caught valid custom-writer padding, but added a head copy; its passing tests and
mixed singleton performance remain under [staged evidence](evidence/staged-slots/).
The final candidate writes directly in the already initialized private slot.
Neither superseded implementation is a live compatibility path.

The corrected direct candidate passes all **551 Collections tests/doctests in 87
groups, with no failures or ignored tests**, including seven new lifetime and
contract tests. Gates cover exact 2,000,000-byte bodies with nine owning aliases,
partial removals and replacements across reopen, last-reference retirement,
detach/reattach and slot reuse, zero and maximum u32 keys, scoped projections,
bounded whole-container reclaim, stale handles, owner/store/type rejection,
native host rollback, large Native Cell fallback sharing, and an over-aligned
custom writer that writes only its logical byte. The oversize-slot compile-fail
doctest proves the static limit executes. Native rollback restores a saved image;
it is not an IC rollback qualification.

The 16-job content-mode full Collections gate took 21.94 seconds on the exclusive
warm target. All 484 guarded build inputs remained unchanged. The prior full
staging gate is preserved separately and took 75.90 seconds; it must not be
confused with the final direct source. Source/fingerprint receipts and full
verbose output are in [direct evidence](evidence/direct-slots/).

Seven pairs use a fresh process for **every** width/population/body/model case,
rotating the three model orders. All 252 processes pass exact final bytes,
checksums, payload construction/materialization counts and final disposal
assertions. Each sequence includes module/map/head creation, 100 queries, 12 full
body queries, 100 scalar commands, 12 payload replacements, and removal plus
bounded reclaim. There is an untimed no-op update after population. The totals
sum all six measured phases with no exclusions. Head count, work, payload bounds,
command boundaries and reclaim budget are identical. Those weights model a
mechanism, not Takt's actual engine mix.

Ratios are paired median host time, indirect / Cell map. Allocated bytes are the
Store statistic after creation. They are not peak Rust heap or IC instructions.

| Slot / heads / body | Complete sequence | Query | Scalar | Allocated bytes, Cell → indirect |
|---|---:|---:|---:|---:|
| 1632 / 1 / 0 | 0.978 | 0.884 | **1.084** | 23,296 → 24,064 |
| 1632 / 1 / 304 | 0.940 | 0.806 | **1.115** | 24,576 → 25,344 |
| 1632 / 16 / 0 | 0.396 | 0.187 | 0.419 | 64,768 → 53,760 |
| 1632 / 16 / 304 | 0.584 | 0.198 | 0.448 | 77,568 → 70,400 |
| 1632 / 128 / 0 | 0.275 | 0.156 | 0.348 | 416,256 → 292,096 |
| 1632 / 128 / 304 | 0.518 | 0.168 | 0.382 | 547,840 → 456,192 |
| 968 / 1 / 0 | 0.943 | 0.749 | 0.971 | 23,296 → 24,064 |
| 968 / 1 / 304 | 0.943 | 0.763 | **1.017** | 24,576 → 25,344 |
| 968 / 16 / 0 | 0.418 | 0.188 | 0.434 | 64,768 → 37,376 |
| 968 / 16 / 304 | 0.614 | 0.204 | 0.462 | 77,568 → 54,016 |
| 968 / 128 / 0 | 0.277 | 0.158 | 0.355 | 416,256 → 161,024 |
| 968 / 128 / 304 | 0.539 | 0.162 | 0.378 | 547,840 → 325,120 |

The singleton Node scalar phase is **8–12% slower**, and singleton allocation is
768 bytes higher. The model's Cell setter retains a found Cell identity, whereas
indirect put looks up its key again. Actual Takt has both captured Cell setters
and helpers that already look up a key; their counts must be measured in the
engine. Pooling also aggregates distinct payloads under one owner, changing trie
degree and multiplicity compared with per-head Cell ownership. Future graph
optimizations must be measured separately and together.

At 128 external-body heads, full body-query ratios are 0.571/0.597 and replacement
ratios are 0.955/0.947 for the 1632/968-byte models. Typed Retained head read/write
bytes match the Cell model during query/scalar/replacement. Indirect removal
must additionally read V to release its exact references. Counters also record
requested Rust allocation bytes, backend read/write bytes, retained region and
window loans, and full payload bytes constructed/materialized. Typed slot I/O
does not count every compiler stack/register copy; loans do not count every
memory access. Initialization includes first backing-arena growth. These limits
remain explicit alongside the raw per-phase results.

Motoko stores ordinary shared native records, with its compiler/runtime supplying
ownership and collection barriers. This inspires removing Rust's resource per
private head; it does not justify dropping ownership, tracing, notifications or
recovery work. Exact RRT behavior and complete incoming-batch→workflow→reducer→
block costs still require a real engine adaptation and matched actual IC runs.

Before adoption, a thin **Native domain adapter** should keep ordinary engine
methods on typed Node/Execution values. Its proposed representation is
`NativeMap<K,T:Native> { slots: IndirectMap<K,T::Slot> }`, with the existing scoped
Binding/MemoryField author interface. Get lifts inside the collection's read
scope. Put lowers once inside the mutation scope and calls the same private
storage implementation; it must not lift an unused old value. Range lifts
selected owned slots after the immutable index loan. No Store argument, unsafe
offset, new per-head arena implementation or Slot conversion enters engine.rs.
The saved contract delegates to the actual Native slot graph, as Cell already
does. Large Data/Error ValueSlots keep their ordinary immutable fallback Cells
and complete existing bounds.

The adapter's focused model must precede Takt adaptation. Audit every Node and
Execution Cell owner, alias and captured-handle lifetime first. Preserve saved
execution publication elision and avoid recreating a removed head merely because
an old synchronous operation finishes later. Workflow execution/node/visit keys,
callback routing, physical call ownership, KEEP, deadlines, fair order, limits,
bytes and tracing must remain unchanged. Those source/behavior gates and actual
IC qualification are still outstanding.
