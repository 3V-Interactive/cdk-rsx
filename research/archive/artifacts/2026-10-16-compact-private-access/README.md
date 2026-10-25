# Qualified private-access iteration

This is the accepted combined compact Store/Map iteration, including the final
admitted private-access change. The complete matrix and correctness records were
independently audited; earlier experiments remain separate evidence.

| Evidence | Scope |
| --- | --- |
| [Complete API report](../../../bench-2026-10-16-234007.md) | Nine collections, both placements, three sizes and three trials; 6,012 samples and 2,004 rows |
| [Matched comparison](../../../bench-2026-10-16-234007-comparison.md) | Original/current body and inner instructions, all 38 regressions, memory, Map points and upstream controls |
| [API comparison data](api-comparison.json) | 1,966 improved rows; 38 regressed; exact counter repetition |
| [Population memory](population-memory-comparison.csv) | 972 individual before/after memory metrics |
| [Map point comparison](points-comparison.json) | 52 cases × two placements × three trials; original/current samples |
| [Immediate focused gate](../../../bench-2026-10-16-233430-focused.md) | 624 cases / 1,872 samples; comparison against original and the preceding locality/deletion checkpoint |
| [Correctness qualification](qualification/qualification.md) | 944 overlapping native test executions, static contracts and 13 newly executed PocketIC Wasms |
| [Qualification provenance](qualification/execution-provenance.json) | Frozen source, artifact and runner hashes; actual execution and owned cleanup |

The complete benchmark archive is
[`bench/results/2026-10-16-234007`](../../../bench/results/2026-10-16-234007).
It preserves 330 source/configuration inputs, 152 compiler inputs, 18 benchmark
Wasms, all 54 worker outputs and their execution receipts. Its raw result SHA-256
is `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`.
The original comparison baseline is the 20:52 complete API run. The curated
report separately compares final private access against the preceding 32-arena
locality/deletion checkpoint; those incremental results must not be confused
with the full combined change.

The Map allocation tradeoff at 100k entries is 218,368 additional allocated bytes.
Some smaller NodeStore/Set operations and stable sequence batch reads still cost
more instructions than the original. All such cases remain visible in the
comparison. Success here establishes the measured fixtures and exercised
correctness properties, not universal superiority or arbitrary unsafe collection
correctness.

Benchmark and qualification launchers verified ownership before stopping their
servers and removing temporary state. Successful recovery journals were removed;
raw JSON, manifests, reports and failed earlier experiments were preserved.
