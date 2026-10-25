# Native value publication: next discriminating compute probe

Read-only review of main `296f6309` and the unchanged collection/publication
sources in small-slab candidate `67a893de`. No new API, runtime change, build or
timing experiment is proposed for integration before the two allocator screens.

The [prior Heavy8 profile](post-wire-heavy8-profile-2026-10-19.md) places much
work in workflow command/completion bodies; its 927,914 command count is that
historical eight-canister run, not a new Heavy16 frequency. The
current size screen (`67a893de:rrt/research/retained-first-slab-2026-10-19.md`)
compiles Node slots of 1,400–1,568 bytes. Neither observation assigns the whole body cost to copies.

The concrete publication path has these properties:

- [NativeMap::replace:98](../../ver1/crates/cdk-rsx-collections/src/retained/native_map.rs#L98)
  lowers first, then looks up the current key through IndirectMap. Preserve this:
  custom lowering may allocate or mutate; a previously cached address is invalid
  authority across that boundary. Missing-key replace must remain false.
- [IndirectMap::assign:195](../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L195)
  reads an owned old `V`, compares references, and carries `Option<V>` to a
  result selector, including put/replace which discard the old value. Choosing
  the selector inside the mutation already avoids returning a discarded wide
  value through the outer callback. This source-level local old read remains.
- [ReferenceChanges::replace:192](../../ver1/crates/cdk-rsx-store/src/retained.rs#L192)
  already skips collection when `same_references` proves the same complete edge
  multiset. An empty delta vector does not allocate. This optimization is present.
- [Native derive:51](../../ver1/crates/cdk-rsx-store-derive/src/native.rs#L51)
  lowers fields, but [Retained identity lowering:45](../../ver1/crates/cdk-rsx-store/src/retained/value.rs#L45)
  means Node's ValueSlots/handles do not materialize or re-lower application Data.
  Copying the head and explicit `Data::lift` are separate costs.

First hypothesis: compare references directly from the admitted initialized slot
when put/replace discard the old value. A trusted `Retained::same_references_at`
operation could default to today's read-and-compare, while generated record,
option and enum implementations read only active tags and owning fields. The
generated [current comparison:277](../../ver1/crates/cdk-rsx-store-derive/src/native.rs#L277)
already knows which fields can own references; it currently accepts two owned
values. If comparison succeeds, put/replace need not stage unrelated old scalar
or immutable payload fields. Insert returning the old value keeps ordinary read.
If comparison cannot prove equality, retain the existing complete old read,
canonical cancellation, positive-before-negative accounting and mutation path.
False remains a conservative result, never evidence that references differ.

The read loan must end before reference application, allocation or mutation.
Current resource/kind/schema/index admission still establishes the private value
extent. No pointer, borrowed region or attachment proof survives a callback,
lowerer, retirement, collector, growth or await. This would change a trusted
author method and generated code, not any saved layout, identity or format.

Optimizer uncertainty is material: LLVM may already eliminate some old-field
copies after specializing the result selector, or load only fields consumed by
the inlined reference comparison. Source widths and host read counters do not
prove emitted memcpy volume. This hypothesis does not eliminate the full next
value write, its lowering or its revision publication.

Second hypothesis: avoid refreshing an unrelated tree directory after writing a
bounded private value. [IndirectMap::assign:219](../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L219)
uses the whole-arena mutation API for one known value range.
[Store::with_retained_arena_mut:3983](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3983)
then resolves the resource root, admits its block, refreshes overlapping root
control copies, and reads/caches that root, even when the index was unchanged.
A bounded private mutation author operation could refresh only its actual range;
existing range-aware control refresh already skips disjoint entries. It must
keep checked current resource/storage/bounds, the collection's exact private-link
proof, lexical exclusive access, coherent snapshots and explicit revision tail.
`write_private_blocks` is already range-aware but requires prepared byte slices;
it is not a direct typed native writer. This smaller API opportunity is distinct
from a full field-projection framework and is not implemented here.

The [join-parent publication:677](../crates/cdk-rsx-takt/src/engine.rs#L677)
illustrates a later scalar-patch opportunity: after publishing a branch result
and removing its child, most branches change only `remaining`, with final queue
flags when ready. A generic generated patch must lower before fresh lookup,
batch owning deltas across all changed fields, validate active optional/enum
paths, and publish once. Do not introduce this larger API until the simpler
copy/cache hypotheses have measured support. Raw byte equality cannot compare
Rust padding or inactive union storage safely.

Minimal next qualification, if the allocator screens do not resolve the gap:

1. Inspect emitted canonical wasm64 for current put/replace at actual head
   widths, unchanged-owning and changed-owning cases. Count remaining bulk copies,
   zeroing, old-slot staging and root-control reads before choosing a change.
2. On one isolated branch, test only the selected hypothesis with current custom
   Retained defaults, native Option/enum tag changes, duplicate aliases, owning
   fallback, custom lowering removing/replacing the key, and native late rollback.
   Match outputs, reference counts, resource identities and bounded cleanup.
3. Run a small populated application rejection screen, then matched complete
   Heavy16 ordinary/observer evidence and selected IC KEEP/rollback gates. Keep
   compute instructions, absolute per-entry region unions, memory, throughput,
   latency and completed work separate. No new retained business maps are added.
