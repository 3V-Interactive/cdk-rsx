# Inline scalar Radix values: standalone exploratory screen

This candidate is **provisionally selected, pending independent evidence audit and final combined qualification**. Against the accepted `032600` control, 268 cases improve, 24 are unchanged and 14 regress in both body and inner instructions. At 100,000 entries, stable single-hit body instructions improve 42.75%, stable batch32 lookup improves 79.74%, and retained batch32 improves 12.39%. Three stable auxiliary-corpus traversals regress materially; those losses remain explicit below.

The candidate stores eligible fixed scalar values in Radix nodes instead of separate value allocations. This screen measures **fixed eight-byte scalar values only**; it does not establish performance for variable-width or reference-bearing values. Coverage is the complete RadixMap catalog at sizes 100, 10,000 and 100,000, in both placements: six cohorts and 306 cases. Each candidate case has one trial versus the median of three control trials. Candidate repeatability remains unestablished/null; this is an exploratory standalone screen.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 268 | 24 | 14 |
| Inner | 268 | 24 | 14 |

Representative absolute instructions at a 100,000-entry primary map follow. Batch32 operations total 32 keys or entries within one call. Full scans cover all primary entries within one call; population and clear totals span the stated calls. Negative changes are improvements.

| Placement | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---:|---:|
| retained | `get_hit_single` | 1 | 339,257 → 338,791 (-0.137%) | 254,367 → 253,901 (-0.183%) |
| stable | `get_hit_single` | 1 | 188,473 → 107,895 (-42.753%) | 103,233 → 22,655 (-78.054%) |
| retained | `get_hit_batch32` | 1 | 4,640,116 → 4,065,204 (-12.390%) | 4,555,226 → 3,980,314 (-12.621%) |
| stable | `get_hit_batch32` | 1 | 3,034,698 → 614,714 (-79.744%) | 2,949,576 → 529,592 (-82.045%) |
| retained | `populate` | 196 | 11,432,487,335 → 10,190,321,578 (-10.865%) | 11,415,723,825 → 10,173,558,068 (-10.881%) |
| stable | `populate` | 196 | 12,219,367,522 → 11,053,497,769 (-9.541%) | 12,202,560,692 → 11,036,690,939 (-9.554%) |
| retained | `iter_full` | 1 | 337,287,872 → 283,606,670 (-15.916%) | 337,202,982 → 283,521,780 (-15.920%) |
| stable | `iter_full` | 1 | 385,158,674 → 301,333,042 (-21.764%) | 385,073,434 → 301,247,802 (-21.769%) |
| retained | `values_full` | 1 | 335,488,190 → 275,707,008 (-17.819%) | 335,403,300 → 275,622,118 (-17.824%) |
| stable | `values_full` | 1 | 383,358,992 → 293,433,380 (-23.457%) | 383,273,752 → 293,348,140 (-23.463%) |
| retained | `clear_all_bounded` | 98 | 17,884,190,808 → 15,912,281,529 (-11.026%) | 17,875,822,588 → 15,903,913,309 (-11.031%) |
| stable | `clear_all_bounded` | 98 | 19,758,161,806 → 17,810,455,517 (-9.858%) | 19,749,759,286 → 17,802,052,997 (-9.862%) |
| retained | `insert_new_batch32` | 1 | 3,741,479 → 3,753,694 (+0.326%) | 3,656,089 → 3,668,304 (+0.334%) |
| stable | `insert_new_batch32` | 1 | 4,208,704 → 3,909,608 (-7.107%) | 4,123,082 → 3,823,986 (-7.254%) |
| stable | `corpus32_prefix_branching` | 1 | 532,090 → 593,322 (+11.508%) | 446,388 → 507,620 (+13.717%) |
| stable | `corpus32_prefix_continuation` | 1 | 498,308 → 564,061 (+13.195%) | 412,827 → 478,580 (+15.927%) |
| stable | `corpus32_range` | 1 | 440,194 → 509,468 (+15.737%) | 354,594 → 423,868 (+19.536%) |

The three `corpus32` rows operate on a **separately attached fixed 32-key diagnostic map**, prepared outside the measured call while the primary map has 100,000 entries. They are not 32 lookups into the primary map: prefix branching returns 26 auxiliary entries, prefix continuation returns 20, and range returns 15. Their body and inner deltas are respectively **+61,232, +65,753 and +69,274 instructions**; body regressions are 11.51%, 13.20% and 15.74%, with inner regressions 13.72%, 15.93% and 19.54%. The retained new-insert batch32 adds 12,215 instructions (+0.3265% body / +0.3341% inner). The other ten residuals are at size 100: eight key scans add 397 instructions each, and two contains-hit calls add one instruction each. [All 14 body-or-inner residuals](comparison/regressions.csv) and [all 306 instruction rows](comparison/instructions.csv) preserve the complete matched results.

Population memory after 100,000 entries, in bytes unless stated otherwise:

| Metric | Retained control → candidate | Stable control → candidate |
|---|---:|---:|
| Store allocated block bytes | 14,860,800 → 8,253,952 | 14,860,800 → 8,253,952 |
| Pool reserved bytes | 14,839,808 → 8,232,960 | 14,839,808 → 8,232,960 |
| Private slot bytes | 13,630,120 → 7,230,120 | 13,630,120 → 7,230,120 |
| Private slots (count) | 200,394 → 100,394 | 200,394 → 100,394 |
| IC Wasm capacity | 32,833,536 → 25,493,504 | 18,153,472 → 18,153,472 |
| IC stable capacity | 65,536 → 65,536 | 16,056,320 → 8,716,288 |

Allocated block bytes fall by 6,606,848 in both placements. Total IC capacity falls by **7,340,032 bytes (7 MiB)** per placement: Wasm capacity for retained data, stable capacity for stable data. These figures overlap: private slots sit within pools and Store allocations within IC capacity, so the savings must not be summed. Across [all 120 population-memory rows](comparison/population-memory.csv), 54 decrease and 66 are unchanged; across [18,360 operation-memory rows](comparison/operation-memory.csv), 8,178 decrease and 10,182 are unchanged. No observed metric increases or disappears. These committed before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read cases execute inside updates with immutable Store access, not actual queries. The lookup, corpus and scan workloads have different semantics; percentages compare each workload only with its exact control.

This report uses the already-published strict comparison; no comparison or benchmark was rerun to generate it. The receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to actual Wasms, source/compiler archives and cleanup evidence. The source guard closed before restoration. [Native validation](native.log) records 51 passing executions, including three compile-fail doctests; it does not replace final combined IC qualification.

Evidence: [candidate identity](candidate.json), [source and tests](candidate.patch), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-035719/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-035719/merged/api.json.gz) | `86fa93bc75f0aa14bfd08b6a7f773fb515ec6bbee3b1566012ae1fb3fbf881ad` |
| [candidate.json](candidate.json) | `5f410c3427baedd2ae1c96ca6ff09ea31baaa14b7532c57b674c62bc34403491` |
| [summary.json](comparison/summary.json) | `d5d6e311f979351c63dba18d206df3a9202cf5f5c717ce6e2afd7f2375fc10ab` |
| [instructions.csv](comparison/instructions.csv) | `e003f274197c9cb9e5348fa13f96af2270854a8098044766829a9c056af174da` |
| [regressions.csv](comparison/regressions.csv) | `59095b73a19141c1bc9b4b99a726c6c7589750fa31b16ff04870d586fb01bf22` |
| [population-memory.csv](comparison/population-memory.csv) | `aca9d655684ed72bc45d5a899100352ec1c3150bca022d2059f0f08a3311169f` |
| [operation-memory.csv](comparison/operation-memory.csv) | `064151cf7a38a3e9b7b3e45ccbd4ce708c17ae757dc7f5722ae4ba6e51a66ab4` |
| [native.log](native.log) | `688f27fba001075b2a7648c45b5056f24a4e0dc256eafaec8bfb2e6d3b223d2e` |
