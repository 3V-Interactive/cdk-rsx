# Showtime SDK integration and qualification — 24 October 2026

**PASS: final runtime source and the exact actual-main artifact are qualified.**
Main `67ff7992f6df427aad7dd74466d0f122766fe7e4` contains all seven Showtime
commits ending at `f47e2168`. Both the integration image from `e92bd87b` and
the different image built from main passed their own complete Heavy16 runs.
All recorded costs, page counts, cycles, latency, executions, calls and
capacity match between those two images. The
[Heavy16 report](../../benchmarks/heavy16/bench-2026-10-24-showtime.md) owns the
numbers and limitations. The [portable receipt index](evidence/index.json)
maps unchanged selected copies to original local paths, sizes and hashes.
[Final qualification](evidence/qualification-final.json),
[actual-main comparison](evidence/main-heavy16-comparison.json),
[build-class proof](evidence/main-build-class.json),
[compiled-policy proof](evidence/main-compiled-policies.json) and
[resource closure](evidence/resource-closure.json) are preserved in this tree.
Large raw traces, source archives and executable artifacts remain local; this
selected packet is not an independently replayable build package.

| Incorporated Showtime commit | Change |
| --- | --- |
| `e3fa8371dec7a531ce08a0154888a6c6576f54f6` | Resolve source snapshots with selected Cargo features |
| `4337ce5d76fe7e50f3dfee38f8c0d1c8f975932f` | Preserve cleanup provenance in call errors |
| `e5726ef3de4cb792cf64862b813381dfc2b09331` | Separate physical delivery completion from ACK validity |
| `237aae6647fe2950ccc5e5adb02c49bc0bbcfc13` | Require fixed-width public Wire integers |
| `20083a2041080a4b2b52296e107a904e9fd3eb5d` | Support explicit memory32 canonical builds |
| `44882a3614f1b9eba92724c6aad586acd8cda60b` | Improve JavaScript byte-vector traversal |
| `f47e21680db6b5d2216e5aa743fb7bc673ea90a2` | Resolve JavaScript aliases without registry-wide scans |

The `19fbc7f9` merge has parents `45d65cf5` and `f47e2168`; its sole conflict
was the research catalog, regenerated as a union. It preserves main's
generated-directory exclusions, source/debug archives and three protection
regressions. Their four builder functions and three tests retain identical
Python ASTs. Main's ForumX documentation links remain unchanged, and live
Forum application ownership stays in its standalone repository.

The integration adds qualification fixtures, not another runtime implementation.
Callbacks are implemented by the existing [callback probe](../../../rrt/tests/callback-probe/)
and [runner](../../../rrt/tools/callback-safety.mjs); the new
[memory-limit fixture](../../../ver1/canisters/memory-limit-probe/) owns its
private retained memory and registered transient allocations. The final host
log wrappers assert after runner completion in both session modes and preserve
the original runner error if log collection also fails.

The initial fast integration gate passed 54 builder contracts, nine process
concurrency tests, three shell environment tests and 13 Node Wire tests.
All four full locked offline metadata graphs, package boundaries, pinned host
imports, 803 current-documentation links and the research indexes passed.
The wrapper owner additionally retained 12 Node-only completion, negative and
error-preservation cases against the exact frozen wrappers. These checks are
separate from the actual-canister gates: callback 15, timer five and corrected
sparse memory32 seven. Scope and exact image hashes are in the linked report.

The dependency-closure receipt compares `e92bd87b` with final source
`67ff7992`. Its conservative Cargo resolve closures include build dependencies
for `rrt-fourcans-canister`, `rrt-callback-probe-canister`, the native block
verifier and `cdk-rsx-wasm`; no intervening changed path belongs to those
package roots. The Heavy16 harness and core callback/timer runners also match.
Exact source archives and positive/negative compiled-policy probes bind Nyxus,
Store and Collections policy constants to each actual build. This supports source
attribution. The distinct main image received fresh binary qualification
through its own actual-canister run. Heavy16's measured
workload remains Nyxus RRT on wasm64. The complete dependency-closure proof
and exact compiled-policy checks accompany the selected receipts.

Two failed attempts remain part of the record. The original sparse-memory
capacity negative relied on an optimizable ordinary allocation/deallocation
pair; the corrected direct `RuntimeAllocator` call returns an observable null
address and passes the same strict rejection checks without an SDK fix. An
external callback-log controller initially read an empty server-port file;
startup polling was corrected and both external and normal local proofs passed.
The convenience `heavy16-comparison-summary.json` has two concatenated JSON
values and is excluded from selected evidence; the full comparisons are valid.

The separately approved cleanup removed **20,014,379,008 targeted allocated
bytes (18.64 GiB)**: 15 disposable worktrees, 18 duplicate closed PocketIC
binaries and cold target artifacts. Every removed HEAD remains in branch
references; unique worktree changes, source/result evidence, four canonical
binary pins, both warm build targets and locks, and the user's viewer
PID 4056539 were preserved. Available filesystem space increased from
7.93 to 28.91 GiB, but that delta includes concurrent activity and is not the
cleanup's reclaimed-byte measure. The cleanup receipt and independent
verification are included as exact copies. The final owner receipt confirms
all qualification-owned server/state roots are closed, both build leases are
released, and the canonical server pin, warm targets, caches and viewer are
preserved. The baseline/integration and baseline/actual-main comparisons
retain their distinct source and artifact identities.
