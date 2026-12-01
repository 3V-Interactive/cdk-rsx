# IC target memory adapters

The platform supplies RetainedMemory, RuntimeAllocator and StableMemory. It also owns the byte Memory/retained-window interfaces and the shared Heap
algorithm, with no dependency on Store. Native retained containers use an
explicit allocator from the Nyxus engine, `cdk-rsx-engine-nyxus`. The Hylix engine,
`cdk-rsx-engine-hylix`,
uses the exclusive stable64 provider for fixed records and offset-backed
collections attached to the same Store tree.
Runtime Rust objects retain their ordinary transient lifetimes.

Runtime and retained Store claims share one allocation-free 64 KiB page provider.
It records owner and exact run boundaries in the common control page at 16 MiB.
The Store root occupies only its first 512 bytes; safe retained windows reject
provider controls, runtime pages and free holes. The known bootstrap page at
30 MiB remains protected. Initial memory is 30 MiB+64 KiB, with intervening pages
available to either client. The selected platform maximum is shared capacity,
not a runtime quota or a request to grow to that size. Canister settings also apply.

Runtime small/medium layouts share compact spans within pages. Layout determines
class and free/realloc geometry; no per-object external descriptor/tag is needed.
Numeric Nyxus allocation priorities choose three partial-slab origins. Write-hot
spans use their own page bins; mixed/default and read-mostly spans share bins.
Global ignores the context. These are placement hints with no reserved capacity,
ownership or lifetime meaning. Whole empty pages return to the provider; large/over-aligned layouts
use direct runs. Live pointers remain pinned across calls, await and unrelated
growth. Failure preserves realloc ownership. Zeroed allocation initializes its
payload; recycled retained claims are zeroed before exposure.
Direct runs keep no priority header; a later shrink to a small allocation uses
the default band. Synchronous scopes restore before returning, including before
a returned future is polled. Existing-buffer reads need no scope.

Quiescent KEEP first executes the final transform's matching platform guard at the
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

Use the pinned compiler and [checked final transform](../../tools/wasm-retain/README.md).
The compiler profile and final validator require the matching initial/maximum
memory declarations. A default Rust allocator with these linker flags is not a
supported host. Applications use generated root lifecycle/access APIs; the
platform's raw capabilities are trusted host infrastructure.
The [target memory profiles](../../../docs/runtime-memory.md#target-memory-profiles)
define the default memory64 and explicit memory32 limits and image boundaries.

Native tests establish allocator/provider invariants, not IC throughput.
See [testing](../../../docs/sdk-testing.md) for qualification requirements and the
[engine guide](../../../docs/engines.md) for engine boundaries.
StableMemory is an independent byte provider.

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
