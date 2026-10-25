# Populated stable Map probe

This is an application screen, not Heavy16 qualification. Each fresh canister commits three interleaved `Map<u64,u64>` populations of 100,000 rows before measuring. Means below are complete committed update-entry instructions, including Wire, SDK and memory-page charges. No no-op subtraction is used. One unmeasured no-op follows the population-length query before tracing. Each measured case then has one no-op followed by uninterrupted samples, with no intervening warmups. Later cases inherit earlier cache state. The first lookup follows the population-length query's cache discard.

All runs use the frozen common runner and guest sources from `8aa6f759`, PocketIC binary `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, and server generation `a518b258-1c43-4226-bafc-f4c37e5233f2` at port 42654. These instruction totals are not compared numerically with totals from the older Heavy16 server. Canonical manifests pin actual source files, outputs and compiler; the runner verifies every referenced hash before installing. Owner references 343 files; the other runs reference 341.

| Run | Candidate source | Actual runner SHA-256 |
| --- | --- | --- |
| Control | SDK `9be1a6b3`, common probe `8aa6f759` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Metadata | `650d05ba` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Metadata hot/cold | `6944e48d` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Clock | `c9034dda` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Packed prefix | `e553ec7d` (31 scalar keys) | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Page A | `f606845b` (61 scalar keys) | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Page A+B | `b6cc99fb` (61 scalar keys, packed prefix) | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Prefix + hot/cold | `be3435f8` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Owner pages | `43a4710d` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| Prefix + inline | `9570bd50` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |
| A+B+hot/cold | `a44164db` | `c00b52e28324f3f42e6408f25629a72238409b67ca609d5f447a505295cad223` |

The runner checks every expected reply against an independent account model, final map lengths, function/module identity, instruction availability, page-fee arithmetic, trace completeness and server binary hash. The final independent audit reconciles all 2,409 committed reply rows across 11 runs, 3,753 manifest records and 3,599 archived source blobs. All ten common application/runner source hashes match for every candidate. Every trace is complete with zero dropped/error/discarded executions.

After the control run and its first independent live-source recheck, MAIN integrated the selected runtime. The final audit therefore finds six deliberately superseded control source paths: `map.rs`, `map_decode_tests.rs`, `arena.rs`, `working_set.rs` and the latter two files' integration tests. Each matches both its immutable [canonical source archive](../../../rrt/tmp/db-layout-20261021/control-probe-v2-build/page_probe.source-archive.json.gz) and its exact `9be1a6b3` Git blob. The remaining control records and all frozen-candidate records still match live files. This is a historical control; replaying its manifest against the newly integrated MAIN source is expected to reject. Original artifacts, results and traces are unchanged.

| Run | Complete instructions | Change | Exported heap-page instructions | Stable bytes | Peak traced heap bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Control | 492,812,972 | +0.000% | 333,600,000 | 41,025,536 | 16,842,752 |
| Metadata | 506,601,290 | +2.798% | 347,280,000 | 41,025,536 | 16,842,752 |
| Metadata hot/cold | 500,679,922 | +1.596% | 341,360,000 | 41,025,536 | 16,842,752 |
| Clock | 562,724,749 | +14.186% | 391,600,000 | 41,025,536 | 16,842,752 |
| Packed prefix | 488,505,061 | -0.874% | 333,600,000 | 41,025,536 | 16,842,752 |
| Page A | 460,331,842 | -6.591% | 317,840,000 | 20,512,768 | 16,842,752 |
| Page A+B | 456,046,209 | -7.461% | 317,840,000 | 20,512,768 | 16,842,752 |
| Prefix + hot/cold | 496,368,703 | +0.722% | 341,360,000 | 41,025,536 | 16,842,752 |
| Owner pages | 478,919,943 | -2.819% | 323,280,000 | 27,328,512 | 16,842,752 |
| Prefix + inline | 502,306,937 | +1.926% | 347,280,000 | 41,025,536 | 16,842,752 |
| A+B+hot/cold | 472,150,129 | -4.193% | 333,840,000 | 20,512,768 | 16,842,752 |

Each sequence includes ten no-ops and 209 workload calls. Every no-op mean is 483,273 instructions. Case tables show control means in millions of instructions per complete call and candidate percentage changes. A transfer performs four lookups across the three maps and two existing-value replacements. A scan yields 4,096 values; each insert adds one new key per committed call. Sequence totals reflect this particular mixture of cases.

Allocator/frame and cache candidates:

| Case | Calls | Control mean (M) | Metadata | Metadata hot/cold | Clock | Prefix + hot/cold | Prefix + inline |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| First lookup | 1 | 1.151 | +13.90% | +0.01% | +27.85% | +0.01% | +13.91% |
| Same key, 32 lookups | 16 | 1.327 | +3.06% | -0.71% | +11.08% | -0.65% | +3.12% |
| Neighbor keys, 32 lookups | 16 | 1.406 | +2.88% | -0.67% | +15.09% | -0.61% | +2.95% |
| Distant keys, 32 lookups | 16 | 2.571 | +5.27% | +2.55% | +38.46% | +2.58% | +5.31% |
| Mixed maps, 128 lookups | 16 | 5.382 | +3.01% | +3.01% | +9.22% | +3.08% | +3.08% |
| Distant key, separate calls | 64 | 1.125 | +9.01% | +6.78% | +18.32% | +6.79% | +9.01% |
| Scan 4,096 rows | 8 | 7.025 | +2.30% | +2.30% | -2.77% | -5.66% | -5.63% |
| Transfer, separate calls | 32 | 1.650 | -2.87% | -4.69% | +32.20% | -4.68% | -2.86% |
| Transfer, batch of 32 | 8 | 10.110 | +1.92% | +1.32% | +7.23% | +1.37% | +1.97% |
| Single insert | 32 | 1.687 | -0.45% | -0.45% | +10.38% | -0.43% | -0.43% |

Map-layout and placement candidates:

| Case | Calls | Control mean (M) | Packed prefix | Page A | Page A+B | A+B+hot/cold | Owner pages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| First lookup | 1 | 1.151 | +0.00% | +6.88% | +6.89% | +6.89% | -7.31% |
| Same key, 32 lookups | 16 | 1.327 | +0.07% | -2.38% | -2.31% | +8.66% | -2.84% |
| Neighbor keys, 32 lookups | 16 | 1.406 | +0.06% | -2.80% | -2.73% | +3.35% | -7.34% |
| Distant keys, 32 lookups | 16 | 2.571 | +0.03% | -16.04% | -16.01% | -8.58% | -9.56% |
| Mixed maps, 128 lookups | 16 | 5.382 | +0.07% | -7.42% | -7.35% | -4.34% | +2.68% |
| Distant key, separate calls | 64 | 1.125 | +0.00% | +7.63% | +7.63% | +8.31% | +5.79% |
| Scan 4,096 rows | 8 | 7.025 | -7.95% | -27.81% | -35.63% | -33.49% | -31.64% |
| Transfer, separate calls | 32 | 1.650 | +0.01% | -0.92% | -0.91% | +5.31% | +2.26% |
| Transfer, batch of 32 | 8 | 10.110 | +0.05% | -4.83% | -4.78% | -3.56% | +7.05% |
| Single insert | 32 | 1.687 | +0.03% | -7.25% | -7.32% | -5.85% | -5.96% |

Original metadata adds 13,788,318 instructions, including 13,680,000 exported heap-page instructions. Its hot/cold split reduces the total to 500,679,922, still 1.596% above control; 7,760,000 of its 7,866,950-instruction increase is exported heap charge. The hot/cold first lookup is only 64 instructions above control, and separate transfers improve 4.69%.

Clock adds 69,911,777 total instructions, including 58,000,000 exported heap-page instructions. Its scan improves; the other measured case means rise.

Packed prefix saves 4,307,911 instructions with exactly the same exported heap-page charges. Its scan improves 7.95%; other case means rise by 0.002% to 0.067%. This screen principally shows its smaller owned iterator frames; it does not establish a point-lookup or insertion improvement.

Page A halves stable capacity and saves 32,481,130 instructions, including 15,760,000 exported heap-page instructions. Its isolated-lookup regressions are accounted for by heap charges: first lookup adds 79,243 total instructions with an 80,000 heap-charge increase; separate distant lookups add 85,846 mean instructions with an 88,750 mean heap-charge increase.

Page A+B saves 36,766,763 instructions versus control and 4,285,633 versus A, with A's same stable capacity and heap charges. Its scan is 35.63% below control and 10.83% below A. Adding hot/cold metadata to A+B raises this screen by 16,103,920 instructions, including 16,000,000 extra exported heap-page instructions. A+B+hot/cold still saves 4.193% against control.

Owner pages reduce stable capacity by 33.39% and save 13,893,029 instructions, including 10,320,000 exported heap-page instructions. First lookup and scans improve, while mixed-map reads, separate distant reads and transfers regress.

Prefix plus hot/cold metadata is 0.722% above control, with a 7,760,000 heap-charge increase and a 4,204,269 decrease in the remaining bill. Prefix plus original inline metadata is 1.926% above control. The former is cheaper in this populated screen; this is not a Heavy16 selection criterion. Runtime selection remains based on matched complete Heavy16 work and its separate behavior/KEEP qualification.

The remaining instruction bill is not a CPU-only metric: stable-memory and other API costs are not isolated by the exported heap counters. Raw `wasm_memory_size` is an absolute number of 65,536-byte Wasm pages. Heap bytes above are derived from that raw value times 65,536. Ignore the original runner's mislabeled `results.calls[].grown_heap_bytes` field: it stores the page count, not byte growth. The complete series used the frozen runner above. A later reporting-only label/failure-export fix does not alter guest instructions and does not require rerunning this series.

Evidence is retained unchanged:

- Control: [results](../../../rrt/tmp/db-layout-20261021/control-probe-v2/results.json), [trace](../../../rrt/tmp/db-layout-20261021/control-probe-v2/trace.json.gz).
- Metadata: [results](../../../rrt/tmp/db-layout-20261021/metadata-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/metadata-probe/trace.json.gz).
- Metadata hot/cold: [results](../../../rrt/tmp/db-layout-20261021/metadata-hot-cold-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/metadata-hot-cold-probe/trace.json.gz).
- Clock: [results](../../../rrt/tmp/db-layout-20261021/clock-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/clock-probe/trace.json.gz).
- Packed prefix: [results](../../../rrt/tmp/db-layout-20261021/prefix-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/prefix-probe/trace.json.gz).
- Page A: [results](../../../rrt/tmp/db-layout-20261021/page-a-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/page-a-probe/trace.json.gz).
- Page A+B: [results](../../../rrt/tmp/db-layout-20261021/page-ab-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/page-ab-probe/trace.json.gz).
- Prefix + hot/cold: [results](../../../rrt/tmp/db-layout-20261021/prefix-metadata-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/prefix-metadata-probe/trace.json.gz).
- Owner pages: [results](../../../rrt/tmp/db-layout-20261021/owner-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/owner-probe/trace.json.gz).
- Prefix + inline: [results](../../../rrt/tmp/db-layout-20261021/prefix-inline-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/prefix-inline-probe/trace.json.gz).
- A+B+hot/cold: [results](../../../rrt/tmp/db-layout-20261021/prefix-fanout-metadata-probe/results.json), [trace](../../../rrt/tmp/db-layout-20261021/prefix-fanout-metadata-probe/trace.json.gz).

All authorized probe runs are complete; their instances have been deleted.
