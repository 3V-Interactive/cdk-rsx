# IC backing-memory adapters

`cdk-rsx-platform` supplies three wasm64 components:

- `RetainedMemory`: checked byte access and growth in a protected durable arena,
  reopened through a versioned anchor after a keep-memory upgrade.
- `RuntimeAllocator`: reusable, bounded allocation for ordinary Rust runtime
  values. Allocations survive messages until freed; binary startup reconstructs
  this domain only after the host's safe upgrade boundary.
- `StableMemory`: public `ic0.stable64_*` access implementing the same `Memory`
  trait, with exclusive authority over the stable address space.

The canonical host combines the two physical adapters as
`Store<HybridMemory<RetainedMemory, StableMemory>>`. One root, resource catalog,
write scopes and ownership graph cover both domains. A resource's saved
placement routes its storage access; typed handles can connect retained and
stable objects within that graph. The kernel keeps its catalog and allocation
metadata in retained memory and validates a matching stable anchor on reopen.

The retained profile caps total linear memory at 6 GiB and reserves the first
16 MiB for runtime use. Both adapters use 64-bit pointers and the IC's wasm64
system-import signatures. Retained access can lend a checked byte slice for one
shared-borrow scope; stable access copies bounded ranges into caller buffers.
Neither adapter persists native Rust references. Stable allocations use the
public stable-memory address space directly, without a 255-slot memory manager.

`RuntimeAllocator` uses segregated size bins and a two-level bitmap to select a
free block without scanning a free list. The free extent at the arena end stays
outside those bins: ordinary temporary allocation and release move that frontier
directly, while interior holes retain bounded bitmap lookup. Physical sizes below
1 KiB use exact
eight-byte classes; larger sizes use eight classes per power of two, adding less
than 12.5% class rounding beyond headers and alignment padding. Boundary tags let
release merge adjacent free blocks directly. Reallocation shrinks in place or
grows into a free successor when possible, otherwise allocating, copying and
releasing the old block. Failure preserves the old allocation. This remains a
single-threaded, bounded 14-MiB runtime heap; it neither resets between messages
nor collects application state. Its metadata is reconstructed by the existing
binary-startup transform.

`StableMemory::acquire` reads the physical stable size once and caches it for the
exclusive lease. Bounds checks use that capacity; successful growth updates it,
and failed growth leaves it unchanged. No other stable allocator or raw grower
may change that address space while the capability is live. This removes size
queries from individual reads and writes without removing bounds checks. IC
rollback applies to both backing memory and runtime state.

The [cdk-rsx Store host](../cdk-rsx/src/wasm.rs) owns both physical
adapters under one exclusive lease. `initialize()` formats both domains only at
installation, and `reopen()` validates their existing graph without a fallback
format. Applications mark their root with `#[cdk_rsx::root]` and use its
generated `root::read` / `root::with` accessors. The SDK owns the lower-level
`Module::create` / `Module::open` plumbing. Every upgrade of this
graph must retain Wasm memory, including when an application's payloads live
mostly in stable memory: stable data alone is not a complete recovery image.

A retained host must install the provided allocator, use the required linker
layout and pass its final artifact through [the checked Wasm transform](../../tools/wasm-retain/README.md).
Calling `RetainedMemory::initialize`/`reopen` without that profile violates their
unsafe preconditions. The methods are unsafe because arbitrary host allocations
or raw accesses must not alias the durable domain. `StableMemory::acquire`
requires exclusive ownership of the entire stable address space. `Store` and
collection APIs above that boundary remain safe Rust.

The adapter identity is canister-local, not a global identity suitable for
importing handles or independently swapping memory images between canisters.
Whole-graph snapshots must preserve the retained and stable images together.
The kernel's paired anchors reject a missing anchor or a mismatched identity or
format. They do not carry a transaction epoch: independently restoring the two
images from different moments of the same graph can pass these checks. Restore
both images from one consistent snapshot. The fixed adapter identity also does
not establish provenance of an imported image from another canister.

The synchronous [demo canister](../../canisters/memory-demo/src/lib.rs) qualifies
the memory system's IC behavior. Its raw IC imports are a small test harness,
not a replacement executor or callback system. Integrating a different host
runtime requires proving its startup and allocator use conform to this profile;
the final-Wasm transformer cannot prove arbitrary code's memory ownership.
Runtime start functions are deliberately rejected until qualified.

See [backend placement](../../docs/backends.md) for choosing storage within one
graph and [IC smoke tests](../../tests/ic/README.md) for actual retained upgrades,
negative deployment/anchor checks, and instruction samples.

Native platform tests cover size-class and bitmap boundaries, alignment,
coalescing, exhaustion and reuse, realloc preservation, and stable-capacity
failure paths. A deterministic mixed-allocation test checks physical block
coverage, bin membership, payloads and nonoverlap after every operation. These
are allocator correctness checks, not IC performance measurements; changes still
require the rebuilt Wasm and lifecycle qualification described above.
