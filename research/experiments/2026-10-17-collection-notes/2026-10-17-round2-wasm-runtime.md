# Wasm64 code generation on the IC

The next shared optimization should make fixed metadata accesses visible to LLVM,
then inspect and measure the submitted Wasm. The IC already runs our SIMD and
bulk-memory instructions. Its inspected runtime deliberately disables Cranelift
optimization, so source-level abstractions that survive Rust compilation can
remain costly. The isolated scalar-decoder experiment now shows a small broad instruction
improvement; combined release qualification remains separate.

## Evidence boundary

| Source | Identity | Meaning |
| --- | --- | --- |
| Current RSX baseline | `d8635bfe951e98561d0b25703155a030d6e7054d`, run `005041` | Accepted ordinary Wasm measurements |
| Read-only local IC | `/srv/shared/ic`, `60344996b38c27481445fb45b8f4372cb2673768` | March implementation; Wasmtime 42.0.1 |
| Pinned October IC source | `ef2369f7abab66b2254995e73355002a8130987f` | Wasmtime 48.0.1 with Cranelift; explains plausible mechanisms |
| Measured runtime | PocketIC 16.0.0, SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` | Actual benchmark target; exact replica revision not recovered |

The October dependency comes from the pinned [workspace manifest](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/Cargo.toml#L1003).
Fetched source hashes are in [source-manifest.json](../../archive/artifacts/2026-10-17-round2-wasm-runtime/source-manifest.json).
Do not apply an arbitrary new Wasmtime option to our SDK: the replica owns that
configuration. The separate [IC memory-cost investigation](2026-10-17-ic-memory-cost-model.md)
explains tracking regions and stable first-access behavior.

## What the replica does with our Wasm

IC validation and instruction instrumentation precede Wasmtime compilation.
Changing native Cranelift scheduling alone therefore cannot remove the original
Wasm's assigned metering charges. Submitted code shape, copying lengths and
access footprints can change them. Native wall time remains a separate outcome:
a transformation can reduce billed instructions while doing less efficient host
work. [Compilation path](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils.rs#L241)

Both inspected IC revisions explicitly select `OptLevel::None`. The October
configuration enables bulk memory, memory64 and tail calls; it disables relaxed
SIMD, exceptions and Wasm GC. NaN canonicalization remains enabled. Execution
adds multi-memory for replica-managed native stable memory; application
multi-memory is disabled at validation. These are runtime facts, not an invitation
to expose another stable pointer or alter our async executor.
[Validation configuration](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/validation.rs#L1733)

Representative October metering weights:

| Submitted operation | Assigned cost |
| --- | ---: |
| Wasm64 scalar load/store or SIMD load/store | 2 |
| Direct / indirect call | 5 / 10 |
| Direct / indirect tail call | 3 / 60 |
| Local get/set/tee | 1 |
| Conditional branch / branch table | 2 |
| `memory.copy`, `memory.fill` | 100 plus length |
| `memory.size` / `memory.grow` | 20 / 300 |

These weights exclude system API, access/dirty tracking and surrounding code.
Instrumentation also inserts counter updates at basic blocks and checks at
reentrant entries. Fewer calls/branches can reduce native instrumentation work
as well as original Wasm work; do not count the inserted bookkeeping as another
identical set of billed source instructions. Bulk operations have an explicit
dynamic charge. Tail calls are not uniformly cheaper, particularly indirect ones.
[Weights and injection](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/instrumentation.rs#L358)

Wasm64 still needs host bounds protection. Reserving stable address space does
not cover its complete 64-bit address domain. Wasmtime's pinned documentation
says guard regions can consolidate related constant-offset native checks; that
is distinct from Rust slice checks in submitted Wasm. Keep safe slices and let
constant sizes eliminate redundant source checks. We have not disassembled the
exact PocketIC native machine code, so cannot claim which host checks it merges.
[Wasmtime 48 memory configuration](https://github.com/bytecodealliance/wasmtime/blob/v48.0.1/crates/wasmtime/src/config.rs#L1824)

## What our compiler actually emits

The local pinned toolchain is nightly-2026-10-15: rustc 1.101.0-nightly
`7df81381d`, LLVM 23.1.3. Both workspaces already use thin LTO and one codegen
unit. Wasm builds use release optimization, aborting panics, SIMD128, a 1-MiB
stack, and the fixed retained-memory linker layout. This investigation changes
none of those defaults. [Build flags](../../../ver1/.cargo/config.toml),
[workspace profile](../../../ver1/Cargo.toml), [bench profile](../../../bench/Cargo.toml)

The accepted final RTree Wasm is 1,010,878 bytes, SHA-256
`cc1143c34ce6534f6994ec41ac6e002fe6d5f626989412b4b972db0f8330c656`.
Its static inventory includes 857 `memory.copy`, 40 `memory.fill`, 3,305 SIMD
loads and 3,481 SIMD stores. The Map artifact likewise already uses both bulk
memory and SIMD. These are code-site counts, not runtime frequencies or cost
shares. Merely enabling those target features cannot be the next optimization.
[Reproducible WAT inventory](../2026-10-17-round2-scalar-inline/inspect.py),
[RTree evidence](../2026-10-17-round2-scalar-inline/baseline-rtree-codegen.json)

The same artifact contains a 28-line `storage::get64` function with overflow and
slice-length branches, called from 25 static sites. Ordinary `decode_block`
passes a known 64-byte header and constant offsets, but still emits six calls to
this generic decoder. `put64` and `id_at` also survive out of line. This creates
a concrete opportunity to expose static bounds to LLVM without removing a single
source-level safety check. The separately owned ordinary-read experiment already
inlines `live_arena` and `decode_block`; do not mix its gain into this experiment.
[Decoder extract](../2026-10-17-round2-scalar-inline/baseline-rtree-get64-0.wat.txt),
[ordinary-read experiment](../2026-10-17-round2-read-codegen/README.md)

The standalone scalar candidate has now built: all 25 `get64` calls disappear,
constant header reads become direct offset loads, and the duplicate offset-16
load is shared. Dynamic `id_at` still contains slice-failure branches. RTree and
Map retained Wasms each shrink 375 bytes, with unchanged bulk-copy site counts.
Native qualification passed 88 checks. The exploratory PocketIC screen improves
all 470 API cases (one trial) and all 104 Map point cases (three trials), with
228 unchanged population-memory comparisons. Map hit/miss/single-insert medians
save 304 instructions in either backing. At 100k, full RTree paged traversals
save exactly 5,657,828 across the tested budgets and both backings (0.54–1.22%).
That uniform delta is consistent with shared decoder work, not a changed memory
layout; it does not attribute every emitted instruction individually. Root
shortlisted the patch for combined qualification.
[Standalone screen](../../archive/artifacts/2026-10-17-round2/scalar-inline/report.md).
[Candidate RTree evidence](../2026-10-17-round2-scalar-inline/candidate-rtree-retained-codegen.json)

## Ranked experiments

1. **Inline the tiny shared scalar decoder.** Add `#[inline(always)]` only to
   `storage::get64`. Fixed callers can become direct loads and dynamic callers
   retain checks. The isolated patch is
   [source.patch](../2026-10-17-round2-scalar-inline/source.patch), SHA-256
   `efd72f68d8c2fce10813fee0bf4d9efbbcc525ba547a844603beeb55827655c8`.
   Check generated code, all shared consumers and malformed-storage tests.
   Extra code growth or changed instruction placement can offset the gain.
2. **Preserve fixed copy widths at shared metadata boundaries.** A 400-byte
   `memory.copy` has a different metering model from compiler-generated SIMD
   loads/stores. Try const-sized safe copies only where an ordinary profile
   identifies repeated bulk operations. Keep variable-length and overlapping
   semantics intact. Compare tiny, node-sized and large copies, same/cross-region
   cases, both backings, and native wall time; no blanket custom `memcpy`.
3. **One matched fat-LTO build after the source winners settle.** It may expose
   more constant propagation across crates than thin LTO; it may also enlarge
   functions, increase install/compile costs or hurt hot paths. Measure complete
   final Wasms, not Rust IR size. Keep one canonical build if it wins; no permanent
   feature matrix or global inlining threshold guessed from native Rust advice.
4. **Reduce transient copies and stack spills where final Wasm shows them.**
   Prefer short borrowed views and fixed arrays in shared admission/codec helpers.
   Large returned records can introduce stack traffic and `memory.copy`, including
   metadata we just decoded. This needs dynamic attribution before an API change;
   preserving ownership/capability boundaries is more valuable than removing an
   unproven copy.

SIMD-aware codecs, branchless searches and narrower internal indexes are later
options. They belong in a codec or collection with suitable type/range proofs;
custom `Ord`, arbitrary references and region-sensitive stable reads cannot be
replaced by unconditional vector operations. Enabling tail calls globally, using
unchecked loads, adding PGO/build generators, or changing host runtime settings
is not justified by the evidence here.

## Acceptance

The scalar experiment must preserve payloads, errors, handle admission, reference
ownership and committed memory. First inspect the final Wasm for removed helper
calls; then run matched PocketIC Map/NodeStore/RTree and sequence cases, both
placements and all three sizes. Separate cold point operations from warm loops.
Native tests cover malformed/stale inputs; the combined accepted artifact still
needs upgrade, trap/query rollback and growth qualification.

Use method-body and inner counters, committed memory, Wasm bytes and build/install
costs separately. Current API read cases execute in an update endpoint, not a
nonreplicated query. This screen does not isolate native execution time or end-to-end cycle savings.
Counter savings do not directly equal end-to-end cycles or latency: transport, install/compilation, replica work and memory capacity have
additional costs. Final-artifact transformation must preserve the startup rewrite,
retained bounds and Candid/root metadata, followed by the existing validator and
PocketIC qualification. No raw postprocessor should bypass `cdk-rsx-wasm`.

The final combined [014045 run](../../archive/benchmarks/reports/bench-2026-10-17-014045.md) includes the scalar
attribute alongside the other selected changes. Read-only inspection of its
archived RTree and Map Wasms, both placements, confirms that Store `get64` calls
remain absent and dynamic `id_at` keeps bounds-failure branches. The combined
helper changes also eliminate Store `decode_block` as a separate function;
Map's unrelated collection decoder still exists. Exact hashes and extracts are
in [combined codegen evidence](../2026-10-17-round2-scalar-inline/combined-rtree-retained-codegen.json).
The full combination improves 1,986 of 2,004 API cases and leaves 18 regressions;
its three-trial results must not be presented as the isolated scalar saving.
