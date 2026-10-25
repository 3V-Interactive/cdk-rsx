Publication navigation: [file manifest](collections.manifest.json), [evidence packet](collections.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `collections/crossover/notes.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# BTreeMap placement crossover follow-up

Frozen artifact `63247b2270bf96180a79bd9c0e4c31118ecf66e74d50d83a14907ddb9cb6dbe0`. Six 100000-entry populations (global/pool tiny BTreeMap under clean/interleaved/churned histories) provide 36 curve points, each representing 32 physical update executions. There are **768 fresh measured executions** at 2/4/8/16 lookups per call and **384 reused frozen executions** at 1/32, rather than 1152 newly executed calls. The original full study is unchanged.

Reused controls are the exact `distant-32calls` and `distant-group32-32calls` read-only sequences, before any measured mutation. Each retained source trace/receipt is identified by path and SHA256 in results.json; no state reconstruction was substituted for their measurements. The six fresh populations reproduce all 18 recorded memory/layout/counter fields and IC Wasm capacity exactly. All fresh points leave those fields unchanged. A warm read precedes each sequence and no warmups occur between its 32 calls. Every physical call starts fresh heap tracking.

For call j, seed=(43210+j×7919)%100000; lookup i uses (seed+i×7919)%100000. Counts use prefixes of the same ordered 32-key sequence. Global and pool requests/replies match exactly at every point. The reused one-lookup control uses its original pattern=0 branch; all multi-lookup points use the original pattern=1 branch. Those branches select the same first key, and all artifacts/protocols are unchanged. This preserves the original controls rather than claiming identical branch instructions across different counts.

| History | Lookups/call | Control origin | Global instructions/call | Pool instructions/call | Pool change | Global page fees/call | Pool page fees/call | Global accessed/call | Pool accessed/call |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | 1 | reused | 493,584.31 | 576,084.31 | +16.71% | 490,000.00 | 572,500.00 | 5.125 | 6.156 |
| 0 | 2 | fresh | 629,599.62 | 714,599.62 | +13.50% | 625,000.00 | 710,000.00 | 6.812 | 7.875 |
| 0 | 4 | fresh | 894,127.56 | 981,627.56 | +9.79% | 887,500.00 | 975,000.00 | 10.094 | 11.188 |
| 0 | 8 | fresh | 1,415,632.50 | 1,515,632.50 | +7.06% | 1,405,000.00 | 1,505,000.00 | 16.562 | 17.812 |
| 0 | 16 | fresh | 2,341,173.69 | 2,461,173.69 | +5.13% | 2,322,500.00 | 2,442,500.00 | 28.031 | 29.531 |
| 0 | 32 | reused | 3,687,413.06 | 3,809,913.06 | +3.32% | 3,652,500.00 | 3,775,000.00 | 44.656 | 46.188 |
| 1 | 1 | reused | 561,084.31 | 576,084.31 | +2.67% | 557,500.00 | 572,500.00 | 5.969 | 6.156 |
| 1 | 2 | fresh | 762,099.62 | 714,599.62 | -6.23% | 757,500.00 | 710,000.00 | 8.469 | 7.875 |
| 1 | 4 | fresh | 1,154,127.56 | 981,627.56 | -14.95% | 1,147,500.00 | 975,000.00 | 13.344 | 11.188 |
| 1 | 8 | fresh | 1,925,632.50 | 1,515,632.50 | -21.29% | 1,915,000.00 | 1,505,000.00 | 22.938 | 17.812 |
| 1 | 16 | fresh | 3,381,173.69 | 2,461,173.69 | -27.21% | 3,362,500.00 | 2,442,500.00 | 41.031 | 29.531 |
| 1 | 32 | reused | 6,124,913.06 | 3,809,913.06 | -37.80% | 6,090,000.00 | 3,775,000.00 | 75.125 | 46.188 |
| 2 | 1 | reused | 663,691.16 | 673,691.16 | +1.51% | 660,000.00 | 670,000.00 | 7.250 | 7.375 |
| 2 | 2 | fresh | 934,809.94 | 869,809.94 | -6.95% | 930,000.00 | 865,000.00 | 10.625 | 9.812 |
| 2 | 4 | fresh | 1,474,563.97 | 1,232,063.97 | -16.45% | 1,467,500.00 | 1,225,000.00 | 17.344 | 14.312 |
| 2 | 8 | fresh | 2,531,617.16 | 1,916,617.16 | -24.29% | 2,520,000.00 | 1,905,000.00 | 30.500 | 22.812 |
| 2 | 16 | fresh | 4,380,566.06 | 2,838,066.06 | -35.21% | 4,360,000.00 | 2,817,500.00 | 53.500 | 34.219 |
| 2 | 32 | reused | 7,251,276.69 | 3,666,276.69 | -49.44% | 7,212,500.00 | 3,627,500.00 | 89.156 | 44.344 |

Negative percentage means fewer complete execution instructions with the pool. Every point has exactly one dirty region per physical call (the stack); pooling changes read access sets here, not application writes. The difference in total instructions is almost entirely the different number of charged regions. No no-op or universal base-fee subtraction was used.

## Conditional crossover

History 0: no crossover in the tested 1–32 lookups/call interval; the clean global layout remains cheaper at every point.
History 1: the first cheaper measured pool point is 2 lookup(s)/call; pooled points cheaper in this sampled curve are 2, 4, 8, 16, 32. This brackets the observed sign change between the preceding sampled point and 2; it does not establish an unsampled or universal threshold.
History 2: the first cheaper measured pool point is 2 lookup(s)/call; pooled points cheaper in this sampled curve are 2, 4, 8, 16, 32. This brackets the observed sign change between the preceding sampled point and 2; it does not establish an unsampled or universal threshold.

History 0 is clean. History 1 interleaves a global 2048-byte scratch allocation after every eighth insert, then drops half the buffers. History 2 additionally removes every third key and reinserts those keys in reverse order before dropping half the scratch. Both adverse histories retain 12800000 scratch payload-capacity bytes. Pool isolation keeps its business nodes densely placed while global nodes inherit the interleaving/churn placement. The clean global tree is already dense, and the pooled placement introduces an additional metadata region outside the payload arena.

These are conditional results for tiny inline values, these six deterministic populations, this exact key sequence and pinned allocator/IC build. Key correlation, different node sizes/tree shape, alignment, allocator history, scratch activity, metadata placement and call-boundary scheduling can all change the crossover. The 32 calls sample different key windows; their min/max values in points.csv describe key-dependent variation, not independent randomized trial confidence intervals. No global batch threshold or production recommendation is inferred.

## Capacity cost

| History | Global Wasm capacity bytes | Pool Wasm capacity bytes | Reserved pool bytes | Live requested pool bytes | Pool bump high-water |
|---|---:|---:|---:|---:|---:|
| 0 | 4915200 | 19202048 | 16777216 | 3428352 | 3428352 |
| 1 | 31129600 | 45154304 | 16777216 | 3428352 | 3428352 |
| 2 | 31129600 | 45154304 | 16777216 | 2856288 | 3428352 |

Pooling still reserves 16MiB for the tiny tree, plus a separate unused 64KiB control pool, so it costs about 14.0–14.3 million additional linear-memory bytes (13.4–13.6MiB) in these pairs. Capacity is address high-water, not live bytes/RSS; pool requested-byte counters omit headers/slack/global metadata. Business node live requested bytes are 3428352 in histories0/1 and 2856288 after churn, so this prototype is deliberately not capacity optimized. The follow-up changes no allocator or artifact and does not claim reclamation or compaction improvements.

## Proof and reproduction

One owned PocketIC server used the same pinned binary, normal application instruction limits and no viewer. Population was committed before capture. Analysis verifies all 36 points have 32 completed/committed physical rows, matching module hashes/requests/replies, available instruction/page details, no execution/instruction/detail/runtime drops or truncation, and 65536-byte heap coordinates. `calls.jsonl.gz` retains all 1152 per-call rows with origin, range, attempt and disposition; reused traces remain in the frozen full study and fresh traces in this directory. `source-receipt.json` and `source/` preserve the new harness; the unchanged binary/compiler/build source proofs remain under ../artifacts and ../api-probes.

Run the standalone follow-up from worktrees/collections using `node experiment/collections-crossover/run.mjs` in a fresh crossover output directory, then `python3 experiment/collections-crossover/analyze.py`. The harness intentionally refuses existing session/trace paths. It calls session.shutdown() in finally. No SDK source or original full-study files were edited.
