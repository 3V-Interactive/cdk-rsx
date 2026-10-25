# Store follow-up: matched collection performance

The complete SDK candidate preserves ordinary collection performance against the fresh pre-change baseline: **90 lower, 2,850 equal, zero higher** body and inner instruction cases. All available committed-memory and capacity comparisons are equal. This is a preservation gate; the small constructor savings are not a broad collection speedup.

| Collection | Lower | Equal | Higher |
| --- | ---: | ---: | ---: |
| map | 24 | 528 | 0 |
| set | 36 | 324 | 0 |
| deque | 0 | 222 | 0 |
| history-ring | 0 | 174 | 0 |
| append-log | 0 | 192 | 0 |
| node-store | 0 | 186 | 0 |
| rtree | 0 | 132 | 0 |
| cell | 0 | 54 | 0 |
| blob | 0 | 132 | 0 |
| radix-map | 6 | 300 | 0 |
| hash-map | 6 | 312 | 0 |
| hash-set | 6 | 198 | 0 |
| bloom-filter | 12 | 96 | 0 |

Every improved case saves 22 body instructions. The largest relative saving is 0.0091%; other cases match exactly. The separately measured descriptor-page boundary and Principal-field gains exercise conditions absent from most of this integer-key suite. Migration gains also have separate fixtures and measurement intervals.

Both complete runs cover thirteen families, retained/stable placement and sizes 100 / 10,000 / 100,000, with three exactly repeated trials per case: **2,940 cases / 8,820 samples**. Cell/Blob sizes are bytes and Bloom sizes are configured expected capacity. Read cases execute as updates with immutable scoped access for comparable instruction accounting.

The independent audit additionally checks all **10,634 message-step positions / 31,902 trial-messages**: 90 step positions lower, 10,544 equal, none higher. Aggregate cases therefore do not conceal an offsetting slower step. Available operation memory has 59,232 metric rows / 177,696 trial rows, all unchanged; unavailable counters remain marked unavailable. Committed boundaries do not establish intra-call peak memory or dirty-page counts.

| Evidence | Record |
| --- | --- |
| Baseline | [Full report](bench-2026-10-17-215155.md), [raw measurements](../results/2026-10-17-215155/merged/api.json.gz) |
| Candidate | [Full report](bench-2026-10-17-225442.md), [raw measurements](../results/2026-10-17-225442/merged/api.json.gz) |
| Strict comparison | [Summary and controls](../../../experiments/2026-10-17-store-next/full-comparison/summary.json), [all operation rows](../../../experiments/2026-10-17-store-next/full-comparison/instructions.csv), [all message steps](../../../experiments/2026-10-17-store-next/full-comparison/steps.csv) |
| Independent audit | [Review](../../../experiments/2026-10-17-store-next/metadata/combined-performance-review.md) |

Fixtures, case catalog, runner, PocketIC 16 executable, pinned compiler, Wasm flags and metric contracts match. All 26 newly prepared candidate Wasms differ from their controls. Both 78-worker runs completed, all shard hashes passed, no cohorts were discarded, and owned workers/servers were reaped. Generated binaries and packaged build snapshots remain local/ignored; hashes, sources and receipts remain versioned.

The SDK source is the 356-input freeze `19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`; each suite also preserves its wider archived benchmark/source closure. The [implementation record](../../../experiments/2026-10-17-collection-notes/2026-10-17-store-next.md) separates this integrated performance gate, native/static checks, actual canister lifecycle qualification and component migration experiments.
