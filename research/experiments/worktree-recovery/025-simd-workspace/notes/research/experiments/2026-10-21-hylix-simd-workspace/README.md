# Hylix initialized workspace SIMD screen

21 October 2026. Candidate based on `a093354ca8ef32d26437b8cd1b004410ad8fbfcb`.
This is a source, safety and emitted-opcode screen. No candidate IC instruction,
latency or complete Heavy16 result is claimed here. The root qualification lane
owns the final linked-artifact and workload comparisons.

Scope: Hylix's private WorkingSet copied reads/writes, crossing-range scratch,
all-pinned scratch and first initialization of pooled slots. Stable providers,
allocation identities, cache geometry/policy, frame hooks, collection algorithms,
workload settings and persisted layouts are unchanged. The source policy includes
the new helper. Codec constant-prefix initialization is unchanged: its current
stores can disappear when a fixed codec overwrites the complete record, whereas
opaque out-of-line initialization would obstruct that optimization.

The wasm64 helper copies fixed 256/128/64-byte blocks with explicit unaligned
`v128` loads/stores. It initializes 64-byte blocks with four vector stores. These
small helpers are out of line; the enclosing loops amortize their call overhead.
Both operations consume exact 32/16/8/4/2/1-byte tails. The safe copy API first
checks equal slice lengths, and Rust's disjoint mutable/shared loans establish
nonoverlap. It is not an overlapping move API. No vector crosses the requested
range. Raw initialization precedes constructing any initialized slice or setting
a vector's initialized length. Native production tools retain ordinary byte
operations; native unit tests additionally exercise the vector loop/tail
algorithm with unaligned 16-byte array primitives.

## Why this screen

At IC source pin `ee8086a9773725fd1058832a9400297cf0990112`, guest bulk operations
cost [100 statically](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L414)
plus [their runtime length](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L1260).
Wasm64 [vector loads and stores cost two each](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L464).
Calls, locals, arithmetic and control flow also cost instructions. Constant
memarg offsets in fixed helpers avoid the repeated address arithmetic emitted
inside the first direct vector-loop experiment. This is a cost hypothesis,
not an IC measurement or a claim that all copy lengths benefit equally.

The IC's injected stable transport copies are separate. Nonempty
`stable64_read/write` retain their [fixed overhead](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs#L100)
and requested-byte debits for [reads](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L590)
and [writes](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L1067).
This Hylix code does not change that path. Source/destination access and dirty
page charges also remain. The helpers preserve the requested bounds required by
[Wasm memory semantics](https://webassembly.github.io/spec/core/exec/instructions.html#exec-memory-copy).

## Evidence

External, gitignored diagnostic artifacts are under
`rrt/tmp/hylix-round1-20261021/simd-workspace-probe/` in the main checkout, outside
the sparse candidate worktree. `candidate.rs` contains the exact safe copy/raw
initializer and vector module extracted from the candidate source;
`candidate-source.sha256` identifies that source. It supplies raw diagnostic
exports rather than application/lifecycle behavior. The probe does not exercise
Hylix allocation or SDK wrappers and cannot qualify KEEP, rollback or Heavy16.

Pinned compiler: Rust `1.101.0-nightly (7df81381d 2026-10-14)`, toolchain
`nightly-2026-10-15`. Direct rustc reads the matching current `const-sha`
build-std core/compiler-builtins artifacts. `build-probe.sh` records exact paths
and uses wasm64, `-O`, ThinLTO, one codegen unit, abort panic and `+simd128`.
No shared target is written by that probe.

- Plain SIMD zero loops re-coalesced into `memory.fill`; fixed 128/256-byte zero
  helpers also coalesced. Those implementations were discarded.
- Fixed 64-byte zero and 64/128/256-byte copy helpers retain vector operations
  with constant memarg offsets. Candidate exports and their complete callees
  contain no `memory.copy` or `memory.fill`; the probe's two baseline exports
  retain those instructions. No black-box spill or volatile operation is used.
- Actual wasm64 execution in Node `v24.11.1` passed **66,700 calls**. The checks
  cover lengths 0..1025 at offsets 1..31, unchanged source bytes and destination
  sentinels, source and destination ranges ending at linear-memory bounds, and
  4095/4096/4097/65535/65536-byte ranges. `check.mjs` and `check.json` retain the
  checks and result. This is a bounds/contents test, not IC metering evidence.
- Focused native qualification passed **61 unit/integration tests and four
  compile-fail doc tests**, including frame/discard/reopen, stale generations,
  failed fills, pinned buffers and exact initialization. Command:
  `source ver1/tools/env.sh; cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-hylix --offline --locked --features working-set-profile`,
  with the Native A lease and checksum freshness on the existing
  `rrt/tmp/perf-round12/ownership-native` target. Test build: 1.46 seconds.

Probe hashes:

```text
candidate.rs   14e87b074d687a9e2ad7aeee006298ab7f6bf58df8ec6f01985bc6b35168d034
candidate.wasm 2184b552ae96ea2fb55bb501b7becea46810560076e80956c690f06e2e0bec6d
candidate.wat  b1e33f3b4f1c8d4190eff8839b214acd237f17f741676a2c2b7ea034dbc928e6
```

## Next gates and risks

The centrally owned canonical RRts build must first confirm the same lowering
in the actual linked release artifact. Measure the unchanged full Heavy16
workload against the newly renamed control, not the older pre-renaming number.
The root lane reports that control as 513,930,901,471 instructions and 85 exact
completed operations. Compare total metered instructions, latency, memory and
exact completed behavior; then retain the ordinary native and actual IC
lifecycle/rollback/upgrade qualification. A tiny SDK probe can measure dynamic
copy/zero lengths before the full run if it saves a complete screening cycle.

Remaining risks are helper call/branch costs for short dynamic copies, lost
optimization when a copy could otherwise disappear, release/LTO differences
from the diagnostic module, instruction-cache/code-size growth, and unchanged
heap/stable page fees dominating savings. The candidate deliberately does not
add codec barriers or extra opaque scratch. A future compiler change needs a
fresh linked-opcode check. No collection-specific move operation is provided;
future overlapping moves must preserve memmove direction independently.
