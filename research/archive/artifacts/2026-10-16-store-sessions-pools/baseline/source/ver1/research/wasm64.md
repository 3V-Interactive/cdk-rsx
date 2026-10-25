# Retained wasm64 and the hybrid Store

The retained implementation now targets `wasm64-unknown-unknown`. The compiler,
checked final-Wasm transform and IC import signatures must agree on the pointer
width; changing an allocator's offset type alone is insufficient.

## Platform and build constraints

The IC currently allows 6 GiB of wasm64 main memory and 500 GiB of separate stable
memory per canister, subject to capacity and settings. Main-memory retention uses
the same main-memory limit. See the [IC resource limits](https://docs.internetcomputer.org/references/resource-limits/).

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

The profile reserves the first 16 MiB for runtime memory and retains the rest up
to the 6-GiB address ceiling. Transient allocator links fit in u32 because all
their targets remain below 16 MiB; persistent addressing and actual Wasm pointers
are 64 bit. The implementation enforces this distinction with a constant bound.

## Sparse growth and qualification

`memory.grow` supplies zero-filled new pages. Explicitly clearing all newly grown
bytes would touch and dirty several gigabytes just to reach one high address.
The adapter therefore clears only unexposed capacity that already existed before
growth. A partial-page test deliberately dirties this hidden tail and checks it
is cleared before exposure. New pages remain sparse until accessed.

The IC harness uses a separate canister with a 6-GiB configured memory limit to
test both absolute addresses and arena-relative offsets beyond 4 GiB. It checks
boundary-crossing writes, physical memory size, rollback and retained upgrades.
The ordinary benchmark canisters stay small. This proves address width and
retention behavior, not full-capacity live-graph or fragmentation qualification.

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
retained, and one journal covers returned-error rollback across both arenas.

The stable adapter owns the whole stable-memory address space. A separate adapter
could supply one library-managed virtual-memory slot. This does not add any
per-module slot assignments to the kernel.

All hybrid upgrades require keep-memory. Stable bytes cannot independently
recover a graph after discarding its retained descriptors and root metadata.
Each host reopen validates both anchors; retained operations after open avoid
stable accesses unless they follow a stable resource. These boundaries are
recorded in [backend selection](../docs/backends.md) and
[hybrid-memory findings](hybrid-memory.md).
