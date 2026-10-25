# Controlled retained wasm64 profile

This toolchain qualifies one explicit memory layout. It does not preserve the
ordinary Rust heap. cdk-rsx provides the separate async runtime.

| Range | Authority | Lifetime |
| --- | --- | --- |
| 0–1 MiB | Wasm stack | Invocation-local frames |
| 1–2 MiB | Compiler statics/BSS | Current binary/runtime |
| 2–16 MiB | `RuntimeAllocator` | Until individually freed; survives messages |
| 16 MiB–6 GiB | `RetainedMemory` and kernel allocator | Durable |

The 14-MiB transient capacity is a prototype choice. The 6-GiB address cap matches
the current IC wasm64 limit; usable payload capacity is smaller because runtime,
anchor and collection metadata share that space. Allocation failure returns null
to Rust, whose allocation failure traps. The single-threaded transient allocator
uses segregated free bins with bitmap selection, so allocation does not scan a
free list. The free end extent stays outside bins, allowing allocation and release
to move its frontier directly without repeatedly classifying the large remainder.
Interior holes still use the bounded bin lookup. Physical sizes below 1 KiB use
exact eight-byte classes; larger sizes
use eight classes per power of two (less than 12.5% class rounding, excluding
headers and alignment padding). Boundary tags identify adjacent blocks directly
for coalescing. Reallocation can shrink in place or consume a free successor;
otherwise it allocates and copies, preserving the original allocation on failure.
The allocator never resets at a message boundary. Its size and fragmentation
limits still apply; this is not an unbounded runtime heap.

Run from `ver1`:

```sh
tools/wasm-retain/build.sh
tools/wasm-retain/smoke.sh
```

The scripts confine Cargo downloads, build products, server downloads and process
temporary files to `ver1`. The build uses `nightly-2026-10-15`, installed locally
in `.rustup/`, with `rust-src` and `-Z build-std=std,panic_abort`: Rust does not ship
prebuilt wasm64 standard libraries. No global toolchain is changed. The smoke
runner uses PocketIC **16.0.0**, not whichever
server happens to be installed. Set `POCKET_IC_BIN` to supply that server yourself.
The raw-byte canister interface exists only for qualification; application APIs
can use the host's normal Candid/IC stack.

`build-apps.sh` builds four application canisters and an async fixture, each in
two revisions. `cdk-rsx-candid` generates each `.did` from typed endpoint and root
constructor descriptors using that revision's features. `cdk-rsx-wasm prepare`
embeds it as `icp:public candid:service`; `check-candid` checks exact bytes and
method name/mode agreement with the final exports. There are no handwritten app
interfaces, hidden queries or runtime interface generators. Target-dependent
transport DTO definitions are outside this authoring contract.
The exact SDK timer executor is a private raw self-call, excluded from public
Candid. Validation requires its global-timer hook and rejects other reserved
SDK names; the runtime authenticates the caller before decoding the timer ID.

The native `cdk-rsx-wasm` tool uses pinned wasmparser/wasm-encoder, validating complete
modules before and after transformation against an explicit IC feature profile.
It verifies exact system import and lifecycle signatures, reserved entrypoints,
method uniqueness, metadata uniqueness and the Store layout. SIMD128 is enabled
in the compiler profile and qualified with matched PocketIC measurements;
relaxed SIMD, user multi-memory, threads, exceptions and Wasm GC are rejected.
Generic Wasm validity is checked in addition to our startup/layout contract.

The compiler-injected `must_not_suspend` feature and deny lint diagnose advanced
Store leases held across suspension without application architecture attributes.
Native tools are compiled separately from Wasm linker flags. The workspace uses
edition 2024 and resolver 3; all compiler paths come from `rust-toolchain.toml`.

## Why the Wasm transform is necessary

With `wasm_memory_persistence=keep`, the new binary must not mistake retained old
runtime bytes for freshly initialized statics. The transform converts active data
to passive data and appends a Wasm initializer that:

1. Clears exactly the runtime range `[0, 16 MiB)` before any Rust frame exists.
2. Replays the new binary's initialized data into the static range.
3. Invokes the original `canister_init` or `canister_post_upgrade` entrypoint.

The anchor and durable arena begin at 16 MiB and remain untouched. The new binary
supplies new globals and function tables. BSS, allocator roots and runtime globals
are reconstructed only during binary startup. Existing pending native futures or
callback contexts are **not** made upgrade-safe by preserving arena bytes: the
host must establish its existing safe upgrade boundary before rebuilding runtime
memory. This tool supplies no callback compatibility layer.

The build emits the IC's private `enhanced-orthogonal-persistence` section, plus a
public memory profile. The anchor also stores the profile identity, base, limit,
logical length and complemented length; the custom section is not the sole
source of durable interpretation. Post-upgrade rejects absent/corrupt anchors
and never initializes empty storage as a fallback.

The host must install `RuntimeAllocator` as its global allocator (as the demo
does), route every other allocator through the same zone authority, and avoid
raw accesses to another domain. The transformer checks the declared binary
layout; it cannot prove arbitrary linked code respects allocator ownership. A
default Rust allocator with these linker flags is **not** a supported profile.

The transformer requires one nonshared memory64 with an explicit 6-GiB maximum,
i64 stack/address globals and i64 active-data offsets. It emits memory64-typed
startup instructions. It fails closed on imported memory/globals, memory32,
multiple or shared memories, start functions, unknown initializer forms, excessive
stack/statics, repeated transformation, missing lifecycle exports or unbounded
maximum memory. It expects this project's linker flags. It is not a general
transform for arbitrary third-party canister binaries. Constructors requiring a
Wasm start function need separate qualification before they are supported.

## Evidence and limits

`tests/ic` performs actual PocketIC executions with two separately compiled Rust
binaries. It checks preserved durable bytes, changed initialized statics, cleared
BSS, transient allocations surviving messages, reuse beyond transient capacity,
IC trap rollback, rejection of omitted `keep`, and corrupted-anchor rejection.
The IC also validates the transformed artifact. See the test runner's output for
the executed result; creating an artifact alone does not establish these claims.

A separate canister grows beyond 4 GiB, writes markers across and above the
32-bit boundary, and verifies them after a retained upgrade. Fresh Wasm pages
already contain zeroes: the backend clears only newly exposed bytes in memory
that existed before growth, avoiding a multi-gigabyte write just to expose a
sparse address range. The test raises the fixture's configured Wasm memory limit
and checks that the runtime reports 64-bit pointers and a heap above 4 GiB.

The physical `Memory` API copies bounded byte ranges or lends checked retained
bytes within a shared-borrow scope. Retained reads avoid stable64 calls; stable
reads copy into caller buffers. `StableMemory` caches physical capacity once per
exclusive acquisition and updates it only after successful growth, so individual
reads and writes retain bounds checks without another `stable64_size` call.
These adapters do not persist native Rust references. Store access scopes and
codecs govern interpretation and mutation above the physical adapters.

Native platform tests independently walk the transient block layout and compare
it with free-bin membership after each operation in a deterministic mixed
allocation/reallocation trace. They check alignment, payload preservation,
nonoverlap, coalescing, exhaustion/reuse, size-class and bitmap boundaries, failed
realloc, and failed stable growth. These checks do not establish IC instruction
savings or replace qualification of the rebuilt artifacts.

The separate cdk-rsx fixture covers pending async allocations, drain, callback
trap cleanup and timer reconstruction. Long-running fragmentation, independent
compiler versions, more aggressive static layout changes, exhaustive cancellation
and checkpoint-abort/restart remain qualification work.

## Matched IC instruction samples

The build emits `memory-demo-v1.wasm`, `memory-demo-v2.wasm`, and
`memory-demo-stable-placement.wasm`. All three use one hybrid kernel spanning
retained and stable memory. The last artifact places the benchmark map in stable
memory while its root and the shared catalog remain retained. Collection format,
runtime allocator and startup profile are identical. The smoke runner applies
ordered inserts, repeated reads, and repeated replacements to both placements. Its raw results and exact compiler,
server, layout and artifact hashes are saved in
[`tests/ic/measurements.json`](../../tests/ic/measurements.json).

The counter interval includes kernel/root reopening and the operation loop; it
ends before the reply and any post-return accounting. It is not whole replicated
cost, cycle usage, a broad performance conclusion, or a native-pointer benchmark.
"Hot" means the same key repeated within one execution, not cache preservation
between queries. Each replacement uses a separate Store write scope; empty-map construction
occurred during installation. The IC owns rollback; these scopes do not add a
local transaction journal. One execution is sampled per workload.
The stable-placement variant also reopens successfully after a real binary
replacement. Earlier whole-stable-kernel measurements describe a different
design and do not isolate the cost of changing placement in this kernel.

A separate mixed-graph fixture follows handles from retained root to stable
module and back to retained cell, exercises whole-execution IC rollback across both arenas,
checks actual stable bytes after IC trap rollback, keeps the graph across a
changed binary, and upgrades the root while preserving its stable child. Both
placements retire through one reclaim queue. See
[`tests/ic`](../../tests/ic/README.md) for the complete qualification.

Additional negative tests cover an explicit `replace` upgrade (missing retained
anchor must reject), removal of the IC retention section, allocation failure,
alignments up to 4096 bytes, and freeing nonadjacent blocks before coalescing.
V2 adds 8192 bytes of initialized statics as well as changing existing static
values, so the test exercises a changed runtime layout rather than only a value
change at the same address.
