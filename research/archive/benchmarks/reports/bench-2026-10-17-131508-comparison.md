# RTree removal output screen: 131508

**36 improvements, 96 ties and no regressions in either instruction interval** against accepted `80b18c3` / `114639`. This candidate extends caller-owned transient node output to removal, preserving the stored format. Selected for combined qualification; final acceptance remains pending. The complete 132-case catalog covers 100, 10,000 and 100,000 entries in both placements; one candidate trial versus three control trials does not establish repeatability.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update except population (196 updates).

| Operation | Retained | Stable |
|---|---:|---:|
| Point hit | 2,087,908/2,003,178 (unchanged) | 1,475,924/1,391,092 (unchanged) |
| Window search | 947,730/863,011 (unchanged) | 565,246/480,171 (unchanged) |
| Single insert | 1,186,476/1,100,586 (unchanged) | 1,191,976/1,105,864 (unchanged) |
| Single removal | 2,707,373/2,621,483 → 2,684,497/2,598,607 | 2,247,398/2,161,286 → 2,224,522/2,138,410 |
| 32 removals | 22,592,174/22,506,429 → 21,975,964/21,890,219 | 20,101,098/20,015,007 → 19,484,888/19,398,797 |
| Full scan, pages256 | 76,897,422/76,812,692 (unchanged) | 96,686,354/96,601,522 (unchanged) |
| Population | 8,561,954,745/8,545,145,349 (unchanged) | 8,804,573,872/8,787,698,626 (unchanged) |

At 100k, single removal saves **22,876 instructions** in both intervals and placements; 32 removals save **616,210** (2.73% retained / 3.07% stable body). Smaller trees also improve: the 32-removal body savings are 15.24%/12.92% at 100 entries and 7.77%/7.52% at 10k. The largest relative gain is retained100 remove32: 1,166,754/1,080,895 → 988,988/903,129, or **15.24% body / 16.45% inner**. All search, insertion and population cases are unchanged. [The complete residual CSV is empty](../../artifacts/2026-10-17-round8/rtree/comparison/regressions.csv).

All **7,920 operation-memory and 120 population-memory metrics tie**. These committed snapshots exclude transient peaks, allocation traffic and dirty pages. [26 native executions passed](../../artifacts/2026-10-17-round8/rtree/native-execution.json); [source guards and cleanup closed](../../artifacts/2026-10-17-round8/rtree/completed.json). This standalone screen does not establish final combined qualification.

Read cases execute inside updates, not queries. Full paged scans use an in-memory cursor within one update, not decoded client pagination. Body includes scope admission/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. The comparison permits only the already approved exact runner-description successor; timed fixtures and oracles are unchanged.

[All instructions](../../artifacts/2026-10-17-round8/rtree/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round8/rtree/comparison/population-memory.csv) · [raw run](../results/2026-10-17-131508/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round8/rtree/candidate.json) · [patch](../../../experiments/2026-10-17-round8/rtree/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round8/rtree/comparison/summary.json).

Comparison SHA-256: `d9b0feacc12dc2a04ec19297ccf3cd179d2f3ed06d1265f25a180a1d9eee5ca6`. Source SHA-256: `9e6b12c9e4982d81e4758d324d32fd0e7480ba3c18931b28742efd22043b10c4`.
