# Storage engines

Store provides two engines beneath one actor-owned module tree.

| Engine | Data representation | Memory declaration |
| --- | --- | --- |
| Nyxus | Native retained values in preserved target main memory | Default |
| Hylix | Positional records and offset-backed collections in IC stable memory | Explicit `hylix` option |

Engine selection belongs to each Memory declaration and its complete Data record.
One service may own several private memories with different engines and attach
that composition beneath any parent, at any depth. Each part retains its own
owner key, access contract and version conversion. Per-collection selectors
inside one Data record are not required for this composition.

[Minima](../cdk-rsx/ver1/crates/cdk-rsx-collections-minima/docs/guide.md) is an implemented experimental foundation for collection-controlled
stable storage. Its scalar control fields and owning descriptors are Nyxus Data;
fixed-width payloads live in private stable blocks. It is available through
`cdk-rsx-collections-minima`, with explicit provider setup, rather than a third
Memory declaration selector.

## Nyxus

Nyxus uses an explicit retained allocator. Its typed containers operate directly
on native values under their module's data guard. Map and Set use native B-trees;
Vec and Queue use retained buffers. Owning carriers include Box, Rc, Weak,
String, SharedSlice and SharedString. See [collections](../cdk-rsx/ver1/crates/cdk-rsx-collections/docs/guide.md).

Owned data recursively satisfies `NyxusData`. A separate compiled certificate
covers complete physical layouts and interpretation policies, including private
collection nodes. Ordinary Global-allocated std containers remain transient;
placing their headers in retained memory does not adopt their allocations.

Nyxus and the SDK's transient allocator claim main-memory pages from the same
platform authority. There is no fixed payload partition between them. KEEP
preserves the bytes; checked admission and explicit restoration determine which
native values the new executable can safely use.

## Hylix

Hylix owns the stable64 arena and fixed positional codec contract. The ordinary
Store module cell holds a `hylix::Record<Data>` descriptor. Domain fields and
offset-backed collections live in stable memory; directory, attachment and
record descriptors remain retained kernel anchors.

Hylix therefore uses the checked KEEP lifecycle. Discarding preserved heap is
not supported or required by this design. Both engines share one Store tree
and actor frame, rather than opening separate roots.

The arena validates allocations through protected slab descriptors. Partially
occupied slabs serve their size class; empty extents can split and coalesce for
reuse across classes, subject to live allocations and protected metadata
boundaries. See the [allocator contract](../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/README.md).

An actor frame decodes each accessed module record once and reuses its current
value. Successful finalization publishes dirty records before the arena flushes
dirty byte spans. Collection row edits publish into the same coherent bytes.
Provider finalization failure after the callback traps for IC rollback.
Only bounded clean cache segments may survive committed frames; queries discard
without flushing and provider teardown releases cache backing before KEEP.

Stable ownership is explicit. Insert transfers an owner; remove/pop returns one;
sharing creates an additional counted edge. Displaced owners must move or retire.
Ordinary handle Drop is inert. Scoped temporary owners help dispose unused
values, and frame/allocation loans prevent delayed publication or live-guard
retirement. See [conventions](../cdk-rsx/ver1/crates/cdk-rsx-store/docs/authoring.md) and [upgrades](../cdk-rsx/ver1/crates/cdk-rsx-store/docs/upgrades.md).

Stable access copies bytes into transient workspace and can incur stable and
heap tracking costs. A cold descriptor can require a metadata-segment read in
addition to payload access; the last decoded descriptor is cached transiently.
A cache hit can avoid provider work; a miss still pays for copying and buffering.
Cache geometry does not itself establish IC charge geometry. See
[runtime memory](runtime-memory.md) and [profiling](profiling.md).

## Selection and measurement

Choose an engine for the owner's complete representation and access pattern.
Nyxus uses native Rust ownership and direct retained access; Hylix uses explicit
stable ownership and encoded values. A service can compose both without sharing
private Data or introducing a second actor root.

Correctness, lifecycle support and performance are separate questions. Measure
populated application behavior, including encoding, copies, caches, retirement
and page charges. A collection probe does not establish total application cost.
See [benchmarks](benchmarks.md) for matched comparisons and [status](status.md)
for current limits.

## Minima: specialized stable access

[Minima](../cdk-rsx/ver1/crates/cdk-rsx-collections-minima/docs/guide.md) gives collections exclusive aligned 64 KiB stable blocks,
fixed-width records and caller-borrowed workspace. Collections choose narrow
point reads or grouped 4 KiB node reads; there is no automatic universal cache.
The retained `Root` and move-only collection descriptors stay beneath the
ordinary Store root, with explicit interpretation dependencies and KEEP teardown.

When Minima and Hylix coexist, Minima owns the sole physical stable capability.
Its Hylix adapter maps a virtual contiguous byte image onto separate blocks from
the same authority, acquiring missing blocks in one bulk growth operation. Two
independent stable allocators must never claim the same physical domain.
The [foundation setup](../cdk-rsx/ver1/crates/cdk-rsx-engine-minima/README.md#hylix-composition-and-keep)
shows this provider composition. Keep native provider tests separate from actual
canister install, KEEP and rollback verification; see [testing](sdk-testing.md).
