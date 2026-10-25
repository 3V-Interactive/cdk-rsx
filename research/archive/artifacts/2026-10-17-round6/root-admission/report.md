# Current-root admission: standalone exploratory screen

At 100,000 entries, stable Map single get falls from **205,018 → 124,807 body instructions** (**−39.12%**), while stable HashMap single get falls from **186,388 → 186,177** (**−211 / −0.1132%**). The Map result is not a universal lookup gain. This candidate is **selected for combined qualification, not final acceptance**. It improves 2,536 body cases but has 404 body regressions; inner counts differ, and all **405 body-or-inner residuals** remain linked below.

The [source proof](../../../experiments/2026-10-17-round6/root-admission/README.md) applies only to the exact complete `BlockId` currently published as the root of a freshly admitted resource descriptor. Publication validates that allocation; freeing it clears the root before liveness removal/address reuse. With no intervening callback or mutation, descriptor admission can therefore supply the allocation-start liveness proof without rereading its bitmap. Header incarnation, resource identity, kind, geometry and initialized-length checks remain. Nonroots, former roots, raw graph access, free/reclaim, allocation-group access and proposed replacement-root validation retain their bitmap checks. This is not a new API, persistent field, payload cache or extended capability lifetime.

The boundary matters for raw-image corruption: independently clearing only a published root's live bit while leaving its descriptor and header intact is no longer diagnosed by that root read. The proof relies on Store's supported writer transitions; it is not comprehensive arbitrary-image validation. Header corruption and ordinary stale/forged handles remain checked. These bounds are part of the design being qualified.

Coverage is the complete 13-family catalog at **100 / 10,000 / 100,000**, both placements: **78 cohorts / 2,940 cases / one candidate trial**, compared with the median of three control trials from accepted `045958`. Candidate repeatability remains unestablished/null. Runner, timed fixtures, protocol, catalogs and PocketIC inputs are matched.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 2,536 | 0 | 404 |
| Inner | 2,535 | 0 | 405 |

Absolute instructions lead with point get/new-key put/existing-value put. Get32 processes 32 keys in one update; full iteration also runs in one update. Full 100,000-entry clear spans **98 separate updates**, bounded union **196**, and population **1 / 20 / 196** at the three sizes. Bounded totals are not single time-sliced updates. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| map | retained | 100,000 | `get_hit_single` | 1 | 431,719 → 431,371 (-0.0806%) | 346,445 → 346,097 (-0.1004%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 124,807 (-39.1239%) | 119,405 → 39,194 (-67.1756%) |
| map | retained | 100,000 | `put_new_single` | 1 | 691,762 → 691,392 (-0.0535%) | 605,988 → 605,630 (-0.0591%) |
| map | stable | 100,000 | `put_new_single` | 1 | 624,912 → 544,687 (-12.8378%) | 538,799 → 458,586 (-14.8874%) |
| map | retained | 100,000 | `put_existing_single` | 1 | 706,208 → 705,838 (-0.0524%) | 620,434 → 620,076 (-0.0577%) |
| map | stable | 100,000 | `put_existing_single` | 1 | 639,358 → 559,133 (-12.5477%) | 553,245 → 473,032 (-14.4986%) |
| hash-map | retained | 100,000 | `get_hit_single` | 1 | 421,353 → 421,011 (-0.0812%) | 336,079 → 335,737 (-0.1018%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 186,177 (-0.1132%) | 100,892 → 100,681 (-0.2091%) |
| hash-map | retained | 100,000 | `put_new_single` | 1 | 683,129 → 682,504 (-0.0915%) | 597,355 → 596,742 (-0.1026%) |
| hash-map | stable | 100,000 | `put_new_single` | 1 | 767,309 → 766,823 (-0.0633%) | 681,199 → 680,725 (-0.0696%) |
| hash-map | retained | 100,000 | `put_existing_single` | 1 | 592,351 → 591,987 (-0.0615%) | 506,577 → 506,225 (-0.0695%) |
| hash-map | stable | 100,000 | `put_existing_single` | 1 | 437,651 → 437,426 (-0.0514%) | 351,541 → 351,328 (-0.0606%) |
| map | retained | 100 | `get_hit_single` | 1 | 101,051 → 100,703 (-0.3444%) | 15,777 → 15,429 (-2.2057%) |
| map | stable | 100 | `get_hit_single` | 1 | 190,866 → 190,655 (-0.1105%) | 105,253 → 105,042 (-0.2005%) |
| hash-map | retained | 100 | `get_hit_single` | 1 | 100,066 → 99,724 (-0.3418%) | 14,792 → 14,450 (-2.3121%) |
| hash-map | stable | 100 | `get_hit_single` | 1 | 183,862 → 183,651 (-0.1148%) | 98,252 → 98,041 (-0.2148%) |
| map | retained | 10,000 | `get_hit_single` | 1 | 425,676 → 425,328 (-0.0818%) | 340,402 → 340,054 (-0.1022%) |
| map | stable | 10,000 | `get_hit_single` | 1 | 198,975 → 118,764 (-40.3121%) | 113,362 → 33,151 (-70.7565%) |
| hash-map | retained | 10,000 | `get_hit_single` | 1 | 340,854 → 340,512 (-0.1003%) | 255,580 → 255,238 (-0.1338%) |
| hash-map | stable | 10,000 | `get_hit_single` | 1 | 185,401 → 185,190 (-0.1138%) | 99,905 → 99,694 (-0.2112%) |
| map | retained | 100,000 | `get_hit_batch32` | 1 | 4,538,999 → 4,538,713 (-0.0063%) | 4,453,870 → 4,453,584 (-0.0064%) |
| map | stable | 100,000 | `get_hit_batch32` | 1 | 1,624,236 → 1,624,087 (-0.0092%) | 1,538,746 → 1,538,597 (-0.0097%) |
| hash-map | retained | 100,000 | `get_hit_batch32` | 1 | 6,648,415 → 6,648,135 (-0.0042%) | 6,563,286 → 6,563,006 (-0.0043%) |
| hash-map | stable | 100,000 | `get_hit_batch32` | 1 | 907,697 → 907,548 (-0.0164%) | 822,222 → 822,073 (-0.0181%) |
| map | retained | 100,000 | `iter_full` | 1 | 98,211,642 → 98,211,294 (-0.0004%) | 98,126,368 → 98,126,020 (-0.0004%) |
| map | stable | 100,000 | `iter_full` | 1 | 101,421,437 → 101,421,226 (-0.0002%) | 101,335,824 → 101,335,613 (-0.0002%) |
| map | retained | 100,000 | `clear_all_bounded1024` | 98 | 2,785,345,173 → 2,785,421,065 (+0.0027%) | 2,776,939,321 → 2,777,016,389 (+0.0028%) |
| map | stable | 100,000 | `clear_all_bounded1024` | 98 | 2,951,750,741 → 2,951,810,120 (+0.0020%) | 2,943,311,667 → 2,943,372,222 (+0.0021%) |
| bloom-filter | stable | 100 | `populate` | 1 | 789,633 → 792,130 (+0.3162%) | 703,554 → 706,063 (+0.3566%) |
| bloom-filter | stable | 10,000 | `populate` | 20 | 48,635,071 → 48,880,101 (+0.5038%) | 46,913,074 → 47,158,344 (+0.5228%) |
| bloom-filter | stable | 100,000 | `populate` | 196 | 601,110,279 → 603,558,349 (+0.4073%) | 584,234,004 → 586,684,426 (+0.4194%) |
| set | retained | 100,000 | `union-half-overlap-bounded` | 196 | 9,811,663,420 → 9,816,235,113 (+0.0466%) | 9,794,851,716 → 9,799,425,761 (+0.0467%) |
| map | retained | 100,000 | `retain_budget32` | 1 | 2,025,581 → 2,025,579 (-0.0001%) | 1,939,807 → 1,939,817 (+0.0005%) |

Stable Map single get saves **80,211 instructions** at 10,000 and 100,000 entries, but **211** at 100. Stable HashMap single get saves **211 at every size**. Stable get32 saves only **149** in both Map and HashMap at every size; retained single get saves **348 / 342**, respectively. The native request evidence below does not justify converting any of these differences into an instrumented page-charge attribution.

The worst relative residual is stable 10,000-entry BloomFilter population: **+245,030 / +0.50381% body**, **+245,270 / +0.52282% inner**. Population regresses in both Bloom placements at all three sizes. The largest absolute residual is retained 100,000-entry bounded Set union: **+4,571,693 body / +4,574,045 inner** over 196 calls. Retained Map retain32 at 100,000 is the sole inner-only residual: **body −2, inner +10**. [All 405 body-or-inner residuals](comparison/regressions.csv) and [all 2,940 instruction rows](comparison/instructions.csv) preserve every absolute count, size, placement and call count.

The independently checked [native ordered-range comparison](range-trace/summary.json) covers eight 100,000-entry Map/HashMap single/get32 lookup cases. All 132 returned lookup values agree. Each candidate request sequence equals its control after removing exactly **two one-byte `read_copy` requests**, with no other added, moved or resized request. The table is a software-request count, not an IC instruction measurement.

| Collection | Placement | Single-get requests control → candidate | Get32 requests control → candidate | Copied bytes removed per case |
|---|---|---:|---:|---:|
| map | retained | 12 → 10 | 136 → 134 | 2 |
| map | stable | 10 → 8 | 134 → 132 | 2 |
| hash-map | retained | 14 → 12 | 200 → 198 | 2 |
| hash-map | stable | 12 → 10 | 198 → 196 | 2 |

That is **716 → 700 requested native ranges / 16 fewer copied bytes** across all eight cases. Every case loses native source-address 4 KiB bucket zero from its placement-bank request set; all 64 KiB bucket memberships remain unchanged. Those are bank-local address calculations, not observed IC charged regions, physical faults, Wasm scratch/heap addresses or fees. Retained lending extents remain potential requested ranges, not measured callback-loaded bytes. The unchanged trace-header control identifiers describe fixture authoring; [candidate execution](range-trace/execution.json) and [candidate source manifest](range-trace/sources.json) bind the actual implementation. [Control trace](../range-trace-retry/trace.jsonl) and [candidate trace](range-trace/trace.jsonl) preserve the exact event order.

All **177,696 available operation-memory rows** and **1,584 available population-memory rows** are unchanged. Another 324 operation rows and six population rows preserve unavailable BloomFilter cardinality rather than zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Their overlapping allocation views must not be summed; committed snapshots do not establish allocation traffic, intramessage peaks or dirty-page counts.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. RTree paged loops stay within one update with an in-memory cursor. Standalone gains cannot be added to other candidates' gains, and differing collection traces are not a direct algorithm ranking.

This report uses the already-published comparison without rerunning it or the benchmarks. The strict receipt binds **416 archived source inputs**, 26 actual Wasms, compiler closure, 78 shard receipts and cleanup; the source guard closed after execution. [Native validation](native.log) records **128 passing executions**, including three current-root admission tests. Combined three-trial and actual IC correctness qualification remain pending and separate from this screen.

Evidence: [source patch](source.patch), [tests patch](tests.patch), [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-055038/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-045958/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round6-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../../../../bench/results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../../../../bench/results/2026-10-17-055038/merged/api.json.gz) | `1de073af5d46f26504d1635f2936cf496ee486e4e7a5b20eb4c436ae4096c995` |
| [candidate.json](candidate.json) | `0b53ead5aa8031e7b0fba85f457c454b15ce9ba8953856b450bc329b014e6e49` |
| [completed.json](completed.json) | `fc536c3cef7f3653ababc3ba3040709dd390fb47c670c12e3021c33528c5f20e` |
| [summary.json](comparison/summary.json) | `6853012905d9793ad68613605b5fab731583c1d330a956fc68f882b26245eae8` |
| [instructions.csv](comparison/instructions.csv) | `702389fd5cd00b4bc3aa5a255846adc382b144a0933601037e9d10fb673deb51` |
| [regressions.csv](comparison/regressions.csv) | `a424e3df94dda632bf43822af1b923c785fe11b1e4ad67a71ed0fd5b08b2b44a` |
| [population-memory.csv](comparison/population-memory.csv) | `b2e76a1320091b486b4a456bf9719496309045d5c1d904e644180bdd7338fb7a` |
| [operation-memory.csv](comparison/operation-memory.csv) | `d0800c1a4f3953973361725b504c52d844a57fcf04885a5a7541f5cd97a62b33` |
| [summary.json](range-trace/summary.json) | `eb128f3b309e0749ef0eae946e96bf8f89d95bad0e4fea2f1dbed1b35ef224b5` |
| [execution.json](range-trace/execution.json) | `16c3e3410ccc28c5e2cfd422a9f1071e7c62adc525d85b6050c89f6b83d0163c` |
| [native.log](native.log) | `806e89884f6691df1f8e14bc19913fce39f7994dda548856f47869db2d372227` |
