# Current RSX Map versus frozen upstream stable BTreeMap

Current RSX `cf3cede1` and upstream `ic-cdk 0.20.3` / `ic-stable-structures 0.7.2`: the same 100,000-entry shuffled population, all 52 logical requests/results and three trials per implementation. Current RSX measurements are fresh; upstream controls are reused unchanged. [Full 52-case CSV](comparison.csv) and [JSON with trial counters, exact oracles and memory snapshots](comparison.json).

**Cells are body / inner instructions.** Ratio columns divide RSX by upstream direct, so below 1× means fewer instructions. Hit, miss and single-insert rows are medians across the stated finite positions, after taking each position’s three-trial median. Other rows are one call; insert-32 rows time the entire batch.

| Workload at 100k entries | Upstream direct | Upstream managed | RSX retained | Ratio to direct | RSX stable | Ratio to direct |
|---|---:|---:|---:|---:|---:|---:|
| Lookup hit: median of 8 positions | 467,497 / 467,056 | 474,822 / 474,381 | 380,631 / 295,325 | 0.814× / 0.632× | 113,868 / 28,460 | 0.244× / 0.061× |
| Lookup miss: median of 4 positions | 506,283 / 505,842 | 513,460 / 513,019 | 340,193 / 254,887 | 0.672× / 0.504× | 113,291 / 27,883 | 0.224× / 0.055× |
| Single new insert: median of 8 positions | 721,299.5 / 720,869.5 | 732,455.5 / 732,025.5 | 631,190 / 545,737 | 0.875× / 0.757× | 523,807 / 438,252 | 0.726× / 0.608× |
| Historical split-candidate insert | 684,534 / 684,104 | 696,573 / 696,143 | 1,007,059 / 921,606 | 1.471× / 1.347× | 1,098,531 / 1,012,976 | 1.605× / 1.481× |
| Insert 32 neighboring keys | 2,773,052 / 2,772,622 | 3,166,808 / 3,166,378 | 2,520,990 / 2,435,548 | 0.909× / 0.878× | 2,930,396 / 2,844,852 | 1.057× / 1.026× |
| Insert 32 scattered keys | 8,332,715 / 8,332,285 | 8,759,923 / 8,759,493 | 9,912,108 / 9,826,666 | 1.190× / 1.179× | 9,355,523 / 9,269,979 | 1.123× / 1.113× |
| Append 32 keys | 2,445,657 / 2,445,227 | 2,890,731 / 2,890,301 | 2,127,932 / 2,042,490 | 0.870× / 0.835× | 2,531,967 / 2,446,423 | 1.035× / 1.000× |
| Seek middle: 32 entries | 961,935 / 961,447 | 977,397 / 976,909 | 787,681 / 702,629 | 0.819× / 0.731× | 162,329 / 76,927 | 0.169× / 0.080× |
| Seek middle: 128 entries | 1,742,731 / 1,742,243 | 1,782,106 / 1,781,618 | 1,274,122 / 1,189,048 | 0.731× / 0.682× | 251,539 / 166,126 | 0.144× / 0.095× |
| Seek middle: 32 keys | 941,514 / 941,026 | 954,448 / 953,960 | 533,770 / 448,727 | 0.567× / 0.477× | 148,682 / 63,289 | 0.158× / 0.067× |
| Seek middle: 128 keys | 1,662,727 / 1,662,239 | 1,691,990 / 1,691,502 | 911,319 / 826,276 | 0.548× / 0.497× | 209,363 / 123,970 | 0.126× / 0.075× |
| Find predicate: middle | 49,190,980 / 49,190,492 | 58,219,328 / 58,218,840 | 52,365,893 / 52,280,821 | 1.065× / 1.063× | 54,016,646 / 53,931,224 | 1.098× / 1.096× |
| Find predicate: last | 93,405,620 / 93,405,132 | 111,442,270 / 111,441,782 | 95,814,488 / 95,729,416 | 1.026× / 1.025× | 99,019,956 / 98,934,534 | 1.060× / 1.059× |
| Find predicate: miss | 93,405,108 / 93,404,620 | 111,441,679 / 111,441,191 | 95,814,624 / 95,729,552 | 1.026× / 1.025× | 99,020,092 / 98,934,670 | 1.060× / 1.059× |

All 208 case/implementation combinations have three trials: 0 body/inner series and 0 committed-memory series vary across trials. Population snapshots also repeat exactly. Each call restores the same verified population; this does not establish cold host-cache behavior.

The middle seek uses the existing `between-halves` bound (`lower = 99,999`), returning 32 or 128 rows from the high-key half. Predicate middle/last/miss examines 50,001 / 100,000 / 100,000 rows. The historical split-candidate key 651 remains separate from the eight-position insertion median; it does not imply equivalent tree shapes. Every other bound, tail insert and first predicate is in the complete tables.

Committed capacities in bytes after population (with empty-canister total for context):

| Implementation | Wasm capacity | Stable capacity | Total | Empty total | Population capacity growth |
|---|---:|---:|---:|---:|---:|
| upstream-direct | 1,179,648 | 3,997,696 | 5,177,344 | 1,245,184 | 3,932,160 |
| upstream-managed | 1,245,184 | 8,454,144 | 9,699,328 | 9,699,328 | 0 |
| rsx-retained | 24,444,928 | 65,536 | 24,510,464 | 18,219,008 | 6,291,456 |
| rsx-stable | 18,153,472 | 7,667,712 | 25,821,184 | 19,529,728 | 6,291,456 |

Capacity is reserved linear/stable memory, not live payload bytes or peak allocator traffic. RSX’s Wasm reservation includes its larger configured initial memory. Internal Store allocation counters and upstream map-region counters are preserved in JSON; their meanings differ, so they are not added or treated as equivalent live-memory measures.

Body includes RSX root-scope entry/exit and ownership machinery, or upstream thread-local map access. Inner measures the respective scoped collection/public BTreeMap operation. Both exclude Candid decode/reply and host snapshot/verification work; neither is the whole billed IC-call cost. Read workloads execute inside updates, not query benchmarks. Both builds use the same Rust compiler and PocketIC 16 binary, but upstream is wasm32 and RSX wasm64. Direct upstream puts BTreeMap directly in stable memory; managed upstream adds its MemoryManager. These are deployed-stack comparisons, not isolated algorithm or pointer-width effects.

Predicate-find is logically matched but materializes values differently: upstream LazyEntry reads a value only for the matching row, whereas the RSX pair cursor decodes every visited value. An upstream miss reads no value payloads. This fixture measures point lookup, fresh insertion and search/iteration; it contains no overwrite, removal or clear workloads and supports no universal speed claim.

Exact inputs and provenance:

| Input | SHA-256 |
|---|---|
| [upstream-direct](../2026-10-16-upstream-map-points/measurements/upstream-direct/results.json) | `f9cd6a90acde15548a6e769175fbca8abb7b0b87a98bc2768bb07d116a20e590` |
| [upstream-managed](../2026-10-16-upstream-map-points/measurements/upstream-managed/results.json) | `ca70b003f7b49983e975fb6f06197cdecc5dd8a77395349a49ac7e936b791c9a` |
| [rsx-retained](measurements/rsx-retained/results.json) | `14b1e1642355cbc8b566e43a00d2d121d2c6c1844167c58da0e1a565488fcc50` |
| [rsx-stable](measurements/rsx-stable/results.json) | `937a1acb223a58d54058bd7dba666621d9edcef77c6c8a476ef9cf7441746d9e` |
| [new_execution](measurements/execution.json) | `0210e06ed403dd0ca604b1b9a17a37b25e7d951ef750d6efff9907c948bcbf30` |
| [upstream_execution](../2026-10-16-upstream-map-points/measurements/execution.json) | `ecf4a0e82d99b3acbb8ca4ea54bc19f2ada1e9698c14a61e47fd21b448a36c23` |
| [build_execution](build-execution.json) | `e545ed7f142e41e62ac6f858996c581bb9b153f6e31bab70654a885401919a99` |
| [source_manifest](source-before.json) | `8b8abcd07db9fae7d3ede93f2ba677af25073f680954a2c2382273d19ab1341a` |
| [matching_helper](../../experiments/compact-access-bench/report-comparison.py) | `38e35debc5883e8da5628812b53d8d78c4c5555d67e959572b0b3336339a6666` |
| [comparison_script](compare.py) | `d2ebf03974f6a51b4fcab038b2b5ca6ff1ba0a23884aa1e24e5b88bf4443af3d` |

[Frozen upstream methodology](../../2026-10-16-upstream-map-comparison.md). Actual Wasm/build receipt hashes are retained beside each input in comparison.json; independent numeric and source audit is separate from this calculation.
