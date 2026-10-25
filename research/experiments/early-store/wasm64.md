# Retained wasm64 and the hybrid Store

The SDK's only supported Wasm target is `wasm64-unknown-unknown`; native targets
serve tests and tools. The compiler,
checked final-Wasm transform and IC import signatures must agree on the pointer
width; changing an allocator's offset type alone is insufficient.

## Platform and build constraints

The repository's checked profile caps wasm64 main memory at 6 GiB and uses a
separate stable-memory backing. Retention does not create additional main-memory
capacity. Platform capacity and canister settings are separate constraints; see
the [IC resource limits](https://docs.internetcomputer.org/references/resource-limits/).

Rust's wasm64 target is tier 3 and has no distributed prebuilt standard library.
The repository pins `nightly-2026-10-15` and builds `std`/`panic_abort` from source
inside `ver1`. The pinned compiler exposes wasm64 memory intrinsics through its
`simd_wasm64` feature gate. Its pointers and `usize` are 64 bit. See the
[Rust target documentation](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html).

IC pointer/length system imports use i64 in a wasm64 canister, while parameters
such as the performance-counter selector remain i32. Memory64 startup has mixed
operand widths: `memory.fill` takes i64 destination, i32 byte, i64 length;
`memory.init` takes i64 destination, i32 segment offset, i32 length. Data-segment
lengths remain u32. See the [IC system API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
and [memory64 specification](https://github.com/WebAssembly/memory64/blob/main/proposals/memory64/Overview.md).

The [platform profile](../crates/cdk-rsx-platform/src/profile.rs) reserves 2 MiB
for stack/statics, a common control page at 2 MiB and the protected bootstrap page
at 16 MiB. Runtime and retained Store claim 64 KiB runs from one provider under the
shared 6 GiB maximum; there is no fixed runtime quota. Initial physical memory is
16 MiB + 64 KiB, with intervening pages available to either client. Runtime links
and physical pointers are full-width; compact provider indices count pages and
are checked against that shared maximum. Store offsets are relative 2 MiB, with
safe windows rejecting runtime/control/free holes. Admitted native collection
spans retain direct physical access.

## Sparse growth and qualification

`memory.grow` supplies zero-filled new pages. The provider clears only already
committed bytes in newly acquired Store runs, including recycled runtime bytes.
Untouched newly grown pages do not require a multi-gigabyte memset. Wholly free
runs return to the shared pool without reducing Wasm's address high-water.

The actual format 3 lifecycle gate at source `b4294990` uses a separate raw
physical-high canister mode to claim a small extent at absolute 4 GiB and touch
markers across both absolute and Store-relative 4 GiB boundaries. It verifies
zeroed release/reuse, failed access after release, rollback and changed-binary
KEEP without constructing a populated 4 GiB collection or dense gap writes. The
same campaign covers a sparse 1.5 GiB runtime run and decoded upgrade input held
through Store reopen. See [current verification](../docs/verification.md). These
checks establish ownership/addressing/lifecycle boundaries, not dense multi-GiB
application performance or exhaustive fragmentation behavior.

An initial allocator exhaustion fixture exposed a compiler-testing pitfall:
Rust's optimizer eliminated an unused global allocation/deallocation and reduced
the entrypoint to an unconditional failure. Inspecting generated Wasm identified
the cause. Allocation tests must make the allocator implementation's behavior
observable directly; an unused `std::alloc::alloc` call is not a reliable probe.

## Performance interpretation

The local IC checkout at `60344996b38c27481445fb45b8f4372cb2673768` differentiates
wasm32 and wasm64 charging:

- [Load/store instrumentation](../../../../ic/rs/embedders/src/wasm_utils/instrumentation.rs)
  charges ordinary loads/stores 1 for wasm32 and 2 for wasm64.
- [Embedder configuration](../../../../ic/rs/config/src/embedders.rs) defines a
  wasm64 dirty-page overhead multiplier of 4.
- [Subnet configuration](../../../../ic/rs/config/src/subnet_config.rs) defines
  a wasm64 instruction cycle-cost multiplier of 2.

These are facts about the inspected checkout. They are not a derivation of total
cost from our sampled counter values, and they do not establish exact charging
for every deployed replica revision. Compiler changes also alter generated code.
Consequently the earlier wasm32 comparison must not be reused as a wasm64 result.
The [measurement report](../benchmarks/results/REPORT.md) separates the evidence.

## One hybrid kernel

The current IC profile opens `Store<HybridMemory<RetainedMemory, StableMemory>>`.
Both physical backings validate one canister-local namespace. A resource's
persisted placement chooses the arena for its allocation blocks; its handle
remains usable from parents in either arena, within the same owner graph.
`ModuleRef` provides independent placement for child records and scopes later
allocations to their saved choice. Shared descriptors and allocator heads remain
retained. Store scopes perform access and ownership finalization; the IC supplies
execution-wide rollback across both arenas. There is no Store undo journal.

The [stable adapter](../crates/cdk-rsx-platform/src/wasm.rs) owns the whole
stable-memory address space and copies requested bytes with `stable64_read`.
Retained access can lend bounded slices directly. A separate adapter
could supply one library-managed virtual-memory slot. This does not add any
per-module slot assignments to the kernel.

All hybrid upgrades require `KEEP` main-memory persistence. Stable bytes cannot independently
recover a graph after discarding its retained descriptors and root metadata.
The [SDK host](../crates/cdk-rsx/src/wasm.rs) caches the Store between exclusive
access scopes; a cold reopen validates both anchors. Retained operations after
open avoid stable accesses unless they follow a stable resource. Generated root
hooks check quiescence before upgrade, reconstruct bindings afterward and restore
the declared runtime setup. These boundaries are
recorded in [backend selection](../docs/backends.md) and
[hybrid-memory findings](hybrid-memory.md).
