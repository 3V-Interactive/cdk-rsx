# IC wasm64 memory adapters

The platform supplies RetainedMemory, RuntimeAllocator and StableMemory. It also owns the byte Memory/retained-window interfaces and the shared Heap
algorithm, with no dependency on Store. Native retained containers use an
explicit allocator from cdk-rsx-memory; stable collections are not yet integrated.
Runtime Rust objects retain their ordinary transient lifetimes.

Runtime and retained Store claims share one allocation-free 64 KiB page provider.
It records owner and exact run boundaries in the common control page at 2 MiB.
The Store root occupies only its first 512 bytes; safe retained windows reject
provider controls, runtime pages and free holes. The known bootstrap page at
16 MiB remains protected. Initial memory is 16 MiB+64 KiB, with intervening pages
available to either client. The existing 6 GiB platform maximum is shared capacity,
not a runtime quota or a request to grow to that size. Canister settings also apply.

Runtime small/medium layouts share compact spans within pages. Layout determines
class and free/realloc geometry; no per-object external descriptor/tag is needed.
Codec scope chooses partial-slab preference in the same engine, without a fixed
partition. Whole empty pages return to the provider; large/over-aligned layouts
use direct runs. Live pointers remain pinned across calls, await and unrelated
growth. Failure preserves realloc ownership. Zeroed allocation initializes its
payload; recycled retained claims are zeroed before exposure.

Quiescent KEEP first executes the final transform's raw format 3 guard at the
protected bootstrap. Only then are stack/statics reset and replayed. Lazy runtime
startup validates provider bounds and exact ownership, reclaims only old runtime
runs and marks recovery complete before any new allocation. Store reopening
cannot reclaim newly decoded upgrade arguments. Missing/incompatible saved
state is rejected, never reformatted as an upgrade fallback.

The provider engine is shared with native Vec byte-image backends, so reopen,
extent lookup, reuse and safe sparse-window tests use the same authority. Wasm
pages remain physically pinned across memory.grow; native Vec growth can relocate
only outside a payload loan. Exact-run release is a trusted unsafe contract;
owner/boundary checks reject partial, double and wrong-owner releases. No native
reference is persisted. StableMemory separately caches its exclusive stable64
capacity; runtime or Store page claims do not change stable ownership.

Use the pinned compiler and[checked final transform](../../tools/wasm-retain/README.md).
The compiler profile and final validator require the matching initial/maximum
memory declarations. A default Rust allocator with these linker flags is not a
supported host. Applications use generated root lifecycle/access APIs; the
platform's raw capabilities are trusted host infrastructure.

Native tests establish allocator/provider invariants, not IC throughput.
See the [experiment record](../../../research/experiments/2026-10-19-shared-pages/README.md)
for current qualification status and the [backend guide](../../docs/backends.md)
for byte-backend details. StableMemory is an independent byte provider; the
removed object-engine placement API is not retained.
