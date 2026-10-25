# Playground remediation: focused performance preservation

All **1,092 selected cases have exactly unchanged body and inner instruction
counts**. All **65,520 committed-memory comparisons are unchanged**, including
population. The new run contains 3,276 verified samples; its three instruction,
memory and complete-step trials repeat exactly, as do the selected control
trials. All 4,206 individual measured message positions also have unchanged body
and inner counters. This preserves ordinary runtime cost within the measured
scope; it does not establish a universal performance bound.

The performance gate compares freshly built remediation artifacts from
[`2026-10-17-152351`](../../archive/benchmarks/reports/bench-2026-10-17-152351.md) with the
published three-trial final round-eight run,
[`2026-10-17-141508`](../../archive/benchmarks/reports/bench-2026-10-17-141508.md). It does not replay the old
implementation in the changing working tree. The old runner and all 26 Wasms
were preserved before new builds; their hashes match the published evidence.
The archived baseline also passed its full source, artifact, publication,
coverage and worker-evidence validation: 2,940 cases and 8,820 samples.

The selected gate covers Map, HashMap, RadixMap, Deque, Cell and NodeStore at
100 and 100,000, in retained and stable memory, with three trials. These are
1,092 cases and 3,276 samples across 24 cohorts. Each cohort retains its complete
reviewed API catalog, including population, reads and mutations. Cell sizes
denote bytes; the others denote entries. Ordinary generated module-field access
and root-scope admission/finalization remain in the measured paths. This is a
focused preservation check, not a replacement for the complete 13-family suite.

The [frozen plan](../../archive/artifacts/2026-10-17-playground-remediation/performance/plan.json)
records the exact selection and baseline identities. The
[comparison program](../2026-10-17-playground-remediation/compare.py)
requires identical benchmark fixture, runner, protocol, catalog and tooling
source hashes; identical runner, PocketIC and compiler identities; and identical
measurement and workload descriptions. It reuses the archived-suite validator
and existing comparison arithmetic without changing the historical round-eight
pin. Requests, operation counts and cardinalities must match; only opaque
NodeStore identity bytes are normalized by encoded width. Every sample must pass
the existing logical correctness oracles.

The [comparison receipt](../../archive/artifacts/2026-10-17-playground-remediation/performance/comparison/summary.json)
records the exact identities, source differences and validation inputs. Complete
[instruction](../../archive/artifacts/2026-10-17-playground-remediation/performance/comparison/instructions.csv),
[message-step](../../archive/artifacts/2026-10-17-playground-remediation/performance/comparison/steps.csv)
and [memory](../../archive/artifacts/2026-10-17-playground-remediation/performance/comparison/operation-memory.csv)
tables retain every selected observation. There are no instruction or memory
regressions to omit. Twelve final Wasms passed preparation, Candid validation and
the compiler-input closure audit. The archived canonical Wasm target flags and
unchanged benchmark release configuration match the control. Artifact sizes
change by between −24 and +10 bytes; these are file sizes, not runtime memory.
The warmed build took 135 seconds and the eight-worker measurement took 110.48
seconds; these host timings are execution receipts, not before/after build-cost
comparisons.

Body and inner instruction deltas, all per-message steps, trial repetition and
committed memory are checked separately. Before/after and largest observed
message-boundary memory snapshots do not measure allocation traffic, transient
peak memory, stack high-water or IC dirty-region charges. Read-labelled cases
execute as update calls with immutable scoped access; they do not measure query
scheduling or latency. PocketIC is the pinned 16.0.0 executable; its exact replica
source revision remains unestablished.

Compile-time graph evaluation was observed separately with seven small native
Store-only fixtures. Every fixture forces `CONTRACT`, `OBJECT_CONTRACT`, `SCHEMA`
and `REFERENCE_DEPTH` evaluation. Source hashes remained unchanged and all
dependency artifacts were already fresh; each completed fixture itself was
rechecked. The [generator and plan](../2026-10-17-playground-remediation/compile-scaling/plan.json)
and [raw receipt](../../archive/artifacts/2026-10-17-playground-remediation/performance/compile-scaling/receipt.json)
record exact inputs and command lines.

| Statically authored type graph | Native check elapsed | Outcome |
| --- | ---: | --- |
| One-edge chain, two concrete memory types | 1.47 s | Passed |
| 32-edge chain, 33 concrete memory types | 90.00 s cap | Timed out; no compiler conclusion |
| 64 fields sharing one child type | 19.85 s | Passed |
| Repeated-child diamond, depth 4 | 8.13 s | Passed |
| Repeated-child diamond, depth 8 | 22.20 s | Passed |
| One self-recursive memory type | 1.47 s | Passed |
| Two mutually recursive memory types | 3.22 s | Passed |

These are one wall-time observation per case, covering Cargo, parsing, derives,
type checking and const evaluation. They use shared caches and overlap other
host work; no older matched compile baseline exists in this record. The long
static-chain timeout is a real qualification limit, not a successful compiler
rejection or a measured slowdown ratio. It describes **33 separately authored
types**, not 32 nested instances of the same Folder schema. The self-recursive
schema check is independent of how many instances are later stored. This check
does not measure dynamic attachment, ancestry scans or runtime graph depth.

Recursive attachment scaling and the separate World client-cursor decoding path
remain unmeasured here. Their correctness qualification must not be presented as
performance evidence. After this run's final source guards completed, native
qualification corrected stale schema assertions, a test feature gate and static
probe fixtures. The derive's changed assertions are entirely inside `cfg(test)`;
its production prefix remains byte-identical. The benchmark archive intentionally
retains its measured source snapshot. The
[native adjustment record](../../archive/artifacts/2026-10-17-playground-remediation/native/README.md)
and [application delta receipt](../../archive/artifacts/2026-10-17-playground-remediation/apps/final-test-only-source-delta.json)
separate these test changes from the unchanged measured runtime implementation.
