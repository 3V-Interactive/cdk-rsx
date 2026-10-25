# Controlled retained wasm64 profile

cdk-rsx supports wasm64 canisters with one checked memory profile. Generated-root
application lifecycles have a separate [qualification suite](../../tests/apps/README.md).
The transformer rejects memory32 inputs and validates the actual memory64
layout; there is no target-selection option. It does not preserve the
ordinary Rust heap across upgrades. cdk-rsx provides the separate async runtime.

| Range | Authority | Lifetime |
| --- | --- | --- |
| 0–1 MiB | Wasm stack | Invocation-local frames |
| 1–2 MiB | Compiler statics/BSS | Current binary/runtime |
| 2–1026 MiB | `RuntimeAllocator`, except the fixed 64-byte bootstrap | Until individually freed; survives messages |
| 16 MiB, 64 bytes | Fixed bootstrap, outside allocator ownership | Durable |
| 1026 MiB–6 GiB | `RetainedMemory` and Store allocator | Durable |

The 6-GiB profile is also subject to canister settings (3 GiB by default). A high
retained base raises accounted linear-memory size even when heap pages remain
untouched. See the runtime guide for usable versus contiguous allocation limits.

The runtime separately proves each Rust slice's range and lifetime; the IC
memory maximum alone does not establish Rust slice validity.

The 1-GiB runtime address span includes the 32-KiB codec area and allocator metadata. The 6-GiB address cap matches
the current IC wasm64 limit; usable payload capacity is smaller because runtime,
anchor and collection metadata share that space. Allocation failure returns null
to Rust, whose allocation failure traps. The single-threaded transient allocator
uses segregated free bins with bitmap selection, so allocation does not scan a
free list. The free end extent stays outside bins, allowing allocation and release
to move its frontier directly without repeatedly classifying the large remainder.
Interior holes still use the bounded bin lookup. The fixed bootstrap divides
general allocation into lower and upper arenas, each with its own free end
extent. Requests try the lower arena before the lazily initialized upper arena;
free and realloc route by origin. No allocator metadata is stored inside the
bootstrap. Physical sizes below 1 KiB use
exact eight-byte classes; larger sizes
use eight classes per power of two (less than 12.5% class rounding, excluding
headers and alignment padding). Boundary tags identify adjacent blocks directly
for coalescing. Reallocation can shrink in place or consume a free successor;
otherwise it allocates and copies, preserving the original allocation on failure.
The allocator never resets at a message boundary. Its size and fragmentation
limits still apply; this is not an unbounded runtime heap.

Normal SDK codec paths select a reusable 32-KiB partition at the beginning of
this runtime range; general allocation starts immediately after it. Both use
the allocator described above. Codec allocation falls back to general memory,
and free/realloc route by pointer origin so returned values may outlive the
selection scope. This is not a message arena reset. It reduces general contiguous
capacity by 32 KiB within the 1-GiB runtime span. See
[runtime memory and serialization costs](../../docs/runtime-memory.md).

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
The raw-byte canister interface exists only for qualification. Applications use
typed cdk-rsx endpoints and the generated root lifecycle.

Source `tools/wasm-retain/env.sh` to select the pinned compiler, wasm64 Cargo
target and matching linker flags. The shell entrypoint clears inherited encoded
flags so they cannot override that profile. Application and benchmark builders
use wasm64 and validate final artifacts. The raw memory-demo smoke includes
retained addresses above 4 GiB.

[`../build-app.py`](../build-app.py) builds any application selected by
`--manifest-path`, with `--features` and `--out-dir` options; see
[BUILDING](../../BUILDING.md) for the standalone command. `build-apps.sh` invokes
that same builder for four application canisters and an async fixture, each in
two revisions. A temporary native driver generates each `.wire.json` from the app's
`root::wire_interface()` using that revision's exact Cargo features. `cdk-rsx-wasm prepare`
embeds it as `icp:public cdk-rsx:wire`; `check-wire` checks exact bytes and
method name/mode agreement with the final exports. There are no handwritten app
interfaces, hidden queries or runtime interface generators. Target-dependent
transport DTO definitions are outside this authoring contract.
The exact SDK timer executor is a private raw self-call, excluded from public
Wire. Validation requires its global-timer hook and rejects other reserved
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

1. On upgrade, proves the fixed bootstrap anchor fits memory and compares its
   compiled profile words using raw Wasm loads. Mismatch traps before any reset,
   data replay or Rust function call. Fresh installation skips this old-image check.
2. Clears exactly the stack/static range `[0, 2 MiB)` before any Rust frame exists.
3. Replays the new binary's initialized data into the static range.
4. Invokes the original `canister_init` or `canister_post_upgrade` entrypoint.

The fixed anchor at 16 MiB and retained data at 1026 MiB remain untouched. Runtime
heap payloads are not cleared: resetting statics drops all old ownership roots,
and allocator initialization rebuilds the lower arena. The upper arena starts
only on first use. Neither arena includes the protected anchor.
Ordinary zeroed allocations explicitly zero their payload; the reset is not
secure erasure. This keeps startup clearing independent of runtime heap capacity.
The new binary
supplies new globals and function tables. BSS, allocator roots and runtime globals
are reconstructed only during binary startup. Existing pending native futures or
callback contexts are **not** made upgrade-safe by preserving arena bytes: the
host must establish its existing safe upgrade boundary before rebuilding runtime
memory. This tool supplies no callback compatibility layer.

The build emits the IC's private `enhanced-orthogonal-persistence` section, plus a
public memory profile. The anchor also stores the profile identity, base, limit,
static boundary, explicit platform format, logical length and complemented length;
the adapter and transformer share the constants in `cdk-rsx-platform::profile`.
The custom section is not the sole
source of durable interpretation. Post-upgrade rejects absent/corrupt anchors
and never initializes empty storage as a fallback.
The bootstrap remains at 16 MiB with an invariant 64-byte shape. Moving it needs
a distinct physical migration protocol. Old retained boundaries and platform formats
are rejected before reset; this prototype change requires a fresh installation. Failed upgrades retain the old
executable and memory through the IC's rollback boundary.

cdk-rsx installs `RuntimeAllocator` as the global allocator. Raw qualification
hosts install it explicitly, as the demo does. Every allocator must use the same
zone authority and avoid raw accesses to another domain. The transformer checks
the declared binary layout; it cannot prove arbitrary linked code respects allocator ownership. A
default Rust allocator with these linker flags is **not** a supported profile.

The transformer requires one nonshared memory64 with an explicit 6-GiB maximum.
Stack/address globals and active-data offsets must use the wasm64 ABI. Startup
instructions and saved anchor words use that same ABI, including the checked
pointer-width word. System-import pointers and all `stable64_read`/`stable64_write`
arguments are i64. Deprecated stable32 imports are absent.
It fails closed on imported memory/globals,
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
