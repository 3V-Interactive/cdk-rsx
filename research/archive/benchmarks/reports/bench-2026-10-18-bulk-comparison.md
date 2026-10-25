# Selected bulk construction and migration — 18 October 2026

Selected SDK inventory: `08c42ef5…` (361 inputs). Baseline: `1eadee2`.
These are PocketIC 16 wasm64 measurements. Negative changes mean fewer
instructions. The selection improves bulk construction and conversion while
preserving ordinary-operation costs within the small increases recorded below.

## Ordered collections, 100,000 entries in stable memory

| Operation | Baseline instructions | Selected instructions | Change |
| --- | ---: | ---: | ---: |
| Map copy | 3,180,291,374 | 1,147,938,092 | −63.90% |
| Set copy | 2,797,852,455 | 824,900,159 | −70.52% |
| Set union, half overlap | 4,378,409,337 | 1,260,604,593 | −71.21% |
| Set intersection, half overlap | 1,475,277,407 | 487,267,116 | −66.97% |
| Set difference, half overlap | 1,475,681,054 | 478,937,092 | −67.54% |

These are complete benchmark body intervals, including their scope overhead.
The writer also accelerates retained placement. It preserves ordinary payload
growth, promotion and split allocation history; arbitrary-input insertion and
bounded merge-into helpers retain their ordinary path. The
[matched tables](../../../experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642/comparison/instructions.csv)
contain every size and placement.

## Conversion and shared allocator

| Measured work | Retained instruction change | Stable instruction change |
| --- | ---: | ---: |
| HashMap conversion, 100k fixed entries | −37.92% | −46.27% |
| HashMap conversion, 100k variable entries | −12.22% | −17.85% |
| HashMap conversion, 100k shared-Blob entries | −14.44% | −21.03% |
| Map upgrade, 96 MiB transformed + 32 MiB adopted | −36.94% | −38.04% |

Conversion numbers measure post-upgrade entry through startup binding, excluding
compilation, pre-upgrade and the remaining lifecycle tail. They are not complete
installation instruction counts. HashSet adoption controls do not rebuild a
HashSet. The [Hash gate](../../../experiments/2026-10-17-bulk-migration/hash/README.md)
and [Map gate](../../../experiments/2026-10-17-bulk-migration/ic/final-combined-gate.md)
pin the actual source, artifacts and intervals.

Allocator trim improves all 66 explicit trim/reuse scopes, saving 0.13–20.14%
on trim, and all twelve automatic final-free/reclamation scopes improve.
Six zero-budget controls add thirty instructions. Allocation state, reuse
identity and all thirteen Store memory counters are preserved.

## Ordinary operations and accepted costs

| Matched gate | Result |
| --- | --- |
| Eleven non-Hash families, 2,418 operations | 34 lower, 2,220 equal, 164 higher; largest aggregate body increase 0.00498% |
| Their individual steps | Largest body increase 0.00568% |
| Their available memory comparisons | 97,584 operation and 357,568 step comparisons equal |
| Final Hash later reads | All 2,352 comparisons equal |
| Final Hash ordinary writes | 1,200 equal; 240 numeric Set controls add six instructions, at most 0.00626% |
| Public Hash batches | Most improve; largest reference-bearing increase below 0.04% |
| Ordered constructor boundary controls | Empty/singleton construction adds at most 6,204 instructions; later single operation at most 109 |

Hash's separate matched gate has all 4,080 memory comparisons equal. The
dedicated ordered-constructor gate has all 11,232 memory comparisons equal.
Available before/after memory measurements establish committed state, not
temporary peaks. Full rows and interval definitions are retained in the
[selection report](../../../experiments/2026-10-18-memory/2026-10-18-bulk-construction.md).

Complete installation cycles remain separate. The original Hash gate retains
ten higher raw charges, maximum +125.45%. A control using twelve fresh servers,
matched first-V2 installs and three trials finds −0.76% for that worst-outlier
Set10k profile and −11.11% for fixed100k. This supports compilation-state
sensitivity without identifying the branch responsible for each original
sample. All original charges remain. Small scalar Map installs retain about
0.27% higher complete cycles despite lower measured prefixes.

## Qualification and coverage

The [qualification packet](../../artifacts/2026-10-18-bulk-migration/qualification.json)
passes 1,388 Rust test executions, static/build checks and thirty fresh actual
PocketIC correctness Wasms, including upgrades, rollback and addresses above
4 GiB. The actual 128 MiB upgrade also passes a fresh production-default stable
control and full-data rollback checks.

The [selected API summary](../../artifacts/2026-10-18-bulk-migration/selected-api-summary.csv)
covers **3,072 cases / 9,216 samples / 78 cohorts**, both placements,
100/10,000/100,000 entries and three trials. This is a disjoint selection:

- Eleven families use 2,418 cases from the
  [expanded full run](bench-2026-10-18-005542.md), with all 22 final Wasms proven
  byte-identical to the measured artifacts.
- HashMap and HashSet use 654 cases / 1,962 samples from the
  [fresh selected Hash run](bench-2026-10-18-011218.md).

The [performance packet](../../artifacts/2026-10-18-bulk-migration/performance.json)
pins both publications and the artifact proof. It does not present the selection
as a new single-run canonical publication or inherit changed Hash measurements.
The old-catalog `003642` run correctly failed publication for missing the newly
added batch methods; its research comparison remains limited to that catalog.

Consuming migration and grouped Hash target construction were rejected because
later operations regressed. Their patches and evidence remain research; neither
is retained in the SDK. Normal conversion still preserves source collections
until cutover/cleanup. This round does not solve source-overlap peaks for
arbitrarily large rewrites or make DTS replenish finite installation budgets.
