# Allocator lean-release: standalone exploratory screen

The candidate narrows allocation-release descriptor writes. Against the frozen 022339 control, **144 cases improve, 1,640 are unchanged, and 176 regress** in both measured instruction intervals. Recorded committed memory is unchanged. The candidate is provisionally shortlisted for combined confirmation; this screen does not establish final acceptance.

Coverage is all 13 families, retained and stable, at sizes **100 and 100,000**: 52 complete cohorts and 1,960 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is therefore unestablished, with repetition fields left null. This is a selected screen, not the three-size full suite.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 144 | 1,640 | 176 |
| Inner | 144 | 1,640 | 176 |

Representative gains and regressions follow. Values are total measured instructions for the named workload; multi-message rows sum their bounded calls. Negative changes are improvements.

| Family / placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| radix-map / retained | 100 | `clear_all_bounded` | 1 | 8,474,778 → 8,351,043 | -123,735 (-1.4600%) | 8,389,004 → 8,265,269 | -123,735 (-1.4750%) |
| radix-map / stable | 100 | `clear_all_bounded` | 1 | 9,541,903 → 9,418,168 | -123,735 (-1.2968%) | 9,455,790 → 9,332,055 | -123,735 (-1.3086%) |
| radix-map / retained | 100,000 | `clear_all_bounded` | 98 | 23,168,183,983 → 23,043,227,834 | -124,956,149 (-0.5393%) | 23,159,778,142 → 23,034,821,993 | -124,956,149 (-0.5395%) |
| radix-map / stable | 100,000 | `clear_all_bounded` | 98 | 24,899,206,059 → 24,774,249,910 | -124,956,149 (-0.5018%) | 24,890,766,985 → 24,765,810,836 | -124,956,149 (-0.5020%) |
| map / retained | 100,000 | `clear_all_bounded1024` | 98 | 5,565,090,936 → 5,554,056,047 | -11,034,889 (-0.1983%) | 5,556,685,084 → 5,545,650,195 | -11,034,889 (-0.1986%) |
| map / stable | 100,000 | `clear_all_bounded1024` | 98 | 6,146,781,122 → 6,135,746,233 | -11,034,889 (-0.1795%) | 6,138,342,048 → 6,127,307,159 | -11,034,889 (-0.1798%) |
| radix-map / retained | 100 | `populate` | 1 | 3,966,511 → 3,969,506 | +2,995 (+0.0755%) | 3,880,898 → 3,883,893 | +2,995 (+0.0772%) |
| radix-map / stable | 100 | `populate` | 1 | 4,042,767 → 4,045,762 | +2,995 (+0.0741%) | 3,956,696 → 3,959,691 | +2,995 (+0.0757%) |
| radix-map / retained | 100,000 | `populate` | 196 | 13,417,064,300 → 13,419,719,269 | +2,654,969 (+0.0198%) | 13,400,300,790 → 13,402,955,759 | +2,654,969 (+0.0198%) |
| radix-map / stable | 100,000 | `populate` | 196 | 14,201,636,412 → 14,204,291,381 | +2,654,969 (+0.0187%) | 14,184,829,582 → 14,187,484,551 | +2,654,969 (+0.0187%) |

The table includes the largest percentage gain and regression and the largest absolute gain and regression. [All 176 body-or-inner regressions](comparison/regressions.csv) retain absolute before/after values, deltas, family, placement, size and operation. [All 1,960 instruction rows](comparison/instructions.csv) also include unchanged cases and measured operation counts. No residuals are omitted from the CSV.

[Population memory](comparison/population-memory.csv) contains 1,060 metric rows: 1,056 unchanged and four unavailable Bloom entry counts. [Operation memory](comparison/operation-memory.csv) contains 118,680 rows: 118,464 unchanged and 216 unavailable Bloom entry-count observations. There are **no changed counters or capacities** and no added or removed metrics. Bloom cardinality remains unknown rather than zero. The Store allocation figures and IC Wasm/stable capacities are separate, overlapping measurements; they must not be summed. Maximum observed memory means a message-boundary snapshot, not allocation traffic, an intra-call peak, or dirty-page work.

Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads use immutable Store access inside update calls, not actual query execution. RTree full paged loops run inside one update with an in-memory cursor; they do not measure decoded pagination across messages.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Opaque NodeStore IDs may differ across layouts, while each run still passes the unchanged logical oracle.

Evidence: [candidate identity](candidate.json), [applied patch](applied.patch), [source identities](source-files.json), [run](run.json), [completed receipt](completed.json), [105 native passing executions](native.log), [raw candidate](../../../../bench/results/2026-10-17-024446/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-024446/merged/api.json.gz) | `aa19f37e2be9ae11a13cc674c6477a1ecab890c168080ad51a8b1ae986cc0d80` |
| [candidate.json](candidate.json) | `64a2469692e1ff0cfb08519f20fd7647f13d02e1a0b024382b102fed75640054` |
| [summary.json](comparison/summary.json) | `e9d7274f8dd085ebdfd0da152168c209a5996edfc18111659ba5baa9e76e1984` |
| [instructions.csv](comparison/instructions.csv) | `1c34c904958941fab1b05074c80537477a7950c679924e6c6dbf329b05cbd497` |
| [regressions.csv](comparison/regressions.csv) | `d62cf542fc1be1f2a815af4f712f3aa32e2a4828498aee38e9337755cfb19bc5` |
| [population-memory.csv](comparison/population-memory.csv) | `5ff8699c8433cf5e2937c43254a5e8b9cd7054c2d2b96244611c8ee6dba03a36` |
| [operation-memory.csv](comparison/operation-memory.csv) | `0af31a93e51b4a08485cc309bc19419d6d9d725b5551412248c7caa4bce847d0` |
