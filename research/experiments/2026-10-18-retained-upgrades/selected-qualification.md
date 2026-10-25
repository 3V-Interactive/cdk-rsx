# Selected retained implementation: performance and upgrade qualification — 2026-10-18

The combined experimental implementation passes native tests and actual IC upgrade/recovery qualification. At 100,000 entries, far-key lookups in separate updates reduce measured body instructions by **39.2% for Map, 71.6% for HashMap and 45.7% for Vec** against the qualified FORMAT 3 baseline. Whole-call cycle reductions are **3.43%, 5.18% and 1.81%**, respectively. These metrics have different boundaries; this is not a claim of universal heap parity or a main-branch merge.

Frozen source `827e275` has the exact SDK tree of selected `83ef596`: Map spans and three height-grouped pools (Map FORMAT 4), tiled HashMap (native FORMAT 2), admitted Vec segment iteration, fused Store admission, and the bounded coherent control cache with a sorted index and the required empty-range fix. The preceding FORMAT 3 baseline is unchanged; its compressed raw packets are linked below.

## Primary test: 32 far-key updates

Each collection is populated and committed before measurement. After one explicit untimed noop update, the client issues 32 updates, one lookup each. No canister diagnostics or warmups intervene; only non-executing host cycle-balance reads do. Three trials provide 96 calls per row. Means include all 32 calls, not just calls 2–32. Keys span the complete ordered range, including both extremes, alternating low/high ranks; this does not establish physical address distance.

| Control | Mean body instructions/call | Body range | Mean observed whole-call cycles |
|---|---|---|---|
| Retained Map | 244,039.2 | 176,063–257,074 | 9,105,041.9 |
| Same-core heap Map | 225,326.1 | 162,346–243,361 | 9,067,964.6 |
| Rust BTreeMap | 12,100.1 | 1,448–82,113 | 22,618,309.8 |
| Retained HashMap | 95,471.2 | 95,443–95,671 | 8,808,460 |
| Same-core heap HashMap | 161,735.7 | 161,709–161,937 | 8,945,591.9 |
| Rust HashMap | 161,196.5 | 161,195–161,242 | 8,941,449.4 |
| Retained Vec | 95,301.4 | 95,253–95,303 | 8,813,769.8 |
| Same-core heap Vec | 156,583 | 81,583–161,583 | 8,934,718.5 |
| Rust Vec | 78,601 | 1,101–81,101 | 8,774,787.5 |
| Stable Map | 33,511.5 | 30,830–111,351 | 8,691,859.8 |
| Stable HashMap | 23,378.2 | 22,877–24,250 | 8,668,519.4 |
| Stable Deque | 53,842.6 | 15,484–176,399 | 8,729,898.1 |

The retained Map body is 1.083× its matching heap core; whole-call debit is 1.004×. The standard BTreeMap’s 12,100 body figure is **not a complete cold heap lookup cost**: argument/runtime work before this timer pays substantial costs. Its full observed debit is 22.62M cycles. The [separate direct-entry diagnostic](../2026-10-18-memory/2026-10-18-retained-entry-profiling.md), using the exact same SDK but a different endpoint/artifact, measures retained 643,035 versus std 556,295 lookup instructions, a **15.6% gap**, and 8,122,009 versus 8,104,530 observed cycles, a **0.216% gap**. Fixed message cost dilutes the latter. Do not combine the normal and diagnostic instruction columns or infer hardware faults from either.

HashMap’s standard control uses SplitMix64 while native HashMap uses its XXH64 contract. Same-core heap controls share native layouts/probe algorithms, but reserve/growth allocation differs. These are useful controls, not promises that all heap collections or hashers have identical cost.

## Same, near and far Map traces

The one-call rows invoke the ordinary public `get` 32 times, with no explicit first-pass warmup and no batch-reader shortcut. Each cell is **body instructions / observed cycles**. Separate-call rows are means; one-call rows are totals.

| Trace/execution | Retained Map | Same-core heap | Rust BTreeMap | Stable Map |
|---|---|---|---|---|
| same: 32 separate updates, mean | 176,237.7 / 8,969,438.8 | 162,521 / 8,942,354.4 | 4,488 / 22,623,085.6 | 31,062.6 / 8,686,962.1 |
| same: 32 gets in one update, total | 263,379 / 9,639,960 | 188,933 / 9,485,738 | 111,500 / 22,709,476 | 750,581 / 10,612,642 |
| near: 32 separate updates, mean | 248,973.9 / 9,114,911.3 | 235,260.9 / 9,087,834.2 | 9,501.3 / 22,623,112.2 | 31,016.6 / 8,686,870.1 |
| near: 32 gets in one update, total | 510,939 / 10,135,080 | 436,609 / 9,981,090 | 111,926 / 22,710,328 | 909,110 / 10,929,700 |
| far: 32 separate updates, mean | 244,039.2 / 9,105,041.9 | 225,326.1 / 9,067,964.6 | 12,100.1 / 22,618,309.8 | 33,511.5 / 8,691,859.8 |
| far: 32 gets in one update, total | 2,193,029 / 13,499,260 | 2,198,695 / 13,505,262 | 195,088 / 22,876,652 | 828,945 / 10,769,370 |

## Other public operations

Each cell is **body instructions / observed whole-update cycles**. The middle-key lookup is the first measured access after the noop. Warm-loop body includes its first pass; only the separate hot column excludes that pass and native reader admission.

### Map

| Operation | Retained Map | Same-core heap Map | Rust BTreeMap |
|---|---|---|---|
| Middle-key get | 176,227 / 8,962,272 | 162,521 / 8,929,968 | 81,988 / 22,145,300 |
| Single insert | 506,901 / 9,625,054 | 324,555 / 9,255,166 | 82,117 / 22,146,884 |
| Insert 128 | 1,233,315 / 13,134,758 | 890,683 / 12,450,566 | 257,768 / 24,562,254 |
| Full 100k scan | 8,998,307 / 26,588,954 | 8,584,604 / 25,756,470 | 7,471,305 / 36,906,896 |
| Warm 16,384 gets, complete body | 23,283,755 / 71,769,144 | 22,950,914 / 71,417,118 | 18,931,603 / 76,756,540 |
| Warm admitted hot instructions/get | 1,124.02 | 1,133.84 | 1,079.23 |

### HashMap

| Operation | Retained HashMap | Same-core heap HashMap | Rust HashMap |
|---|---|---|---|
| Middle-key get | 95,548 / 8,795,580 | 161,766 / 8,935,810 | 161,195 / 8,931,604 |
| Single insert | 342,091 / 9,290,180 | 321,982 / 9,257,410 | 321,018 / 9,252,418 |
| Insert 128 | 8,664,552 / 27,996,546 | 7,444,705 / 25,562,920 | 5,632,304 / 21,935,054 |
| Full 100k scan | 14,240,444 / 37,067,896 | 13,026,639 / 34,648,026 | 7,577,553 / 23,746,790 |
| Warm 16,384 gets, complete body | 10,093,701 / 45,324,188 | 8,959,978 / 43,439,408 | 5,315,917 / 36,148,222 |
| Warm admitted hot instructions/get | 295.05 | 295.05 | 150.02 |

### Vec

| Operation | Retained Vec | Same-core heap Vec | Rust Vec |
|---|---|---|---|
| Middle-key get | 95,253 / 8,802,108 | 161,583 / 8,934,876 | 81,101 / 8,770,286 |
| Single insert | 340,359 / 9,293,592 | 321,719 / 9,256,316 | 160,848 / 8,930,948 |
| Insert 128 | 350,340 / 11,375,860 | 330,863 / 11,334,668 | 168,341 / 11,005,708 |
| Full 100k scan | 5,535,067 / 19,664,190 | 5,241,387 / 19,076,954 | 2,790,810 / 14,172,060 |
| Warm 16,384 gets, complete body | 3,206,626 / 31,556,108 | 2,667,713 / 30,854,310 | 2,169,631 / 29,536,110 |
| Warm admitted hot instructions/get | 97.03 | 99.03 | 71.03 |

## Costs retained in this selection

The changes are selected for lookup/locality and composable retained access, not because every workload improves. Against the qualified FORMAT 3 baseline:

| Operation | Body change | Whole-cycle change |
|---|---|---|
| Retained Map insert-one | +1.65% | +0.17% |
| Retained Map replace-one | +1.98% | +0.17% |
| Retained Map insert-128 | -6.71% | -1.42% |
| Retained Map scan | -0.00% | -0.00% |
| Retained HashMap insert-one | -47.95% | -6.34% |
| Retained HashMap insert-128 | -14.84% | -9.76% |
| Retained HashMap scan | -10.05% | -7.90% |
| Retained Vec insert-one | +1.05% | +0.08% |
| Retained Vec insert-128 | +1.24% | +0.03% |
| Retained Vec scan | -22.21% | -13.84% |
| Stable Map insert-128 | +2.46% | +1.20% |
| Stable HashMap insert-128 | +1.05% | +0.70% |
| Stable Deque insert-128 | +7.56% | +1.27% |

The [separate matched HashMap mutation fixture](../2026-10-18-retained-sequences/mutations/README.md) finds clear(100k) increases from 6.348M to 12.540M body instructions (**+97.5%**) and 20.429M to 32.813M cycles (**+60.6%**) with the selected tiled layout. Single delete improves 48.5% in body, and far128 delete/churn improve about 11% body/7% cycles. These numbers use their own artifact pair before the final cache combination; the final public suite does not measure clear. The regression remains an explicit selection cost, not an untested claim that the combination erased it.

Population below is the **sum of operation-body instruction counters** across committed 1,024-record population updates. It is setup excluded from lookup measurements. No whole-call population cycle debit was recorded, so body deltas must not be presented as cycle deltas.

| Population of 100k | Baseline body | Selected body | Body change |
|---|---|---|---|
| Retained Map | 599,330,525 | 602,059,929 | +0.46% |
| Retained HashMap | 743,410,495 | 746,462,265 | +0.41% |
| Retained Vec | 50,477,254 | 50,975,891 | +0.99% |
| Stable Map | 3,737,803,940 | 3,892,831,406 | +4.15% |
| Stable HashMap | 1,970,321,528 | 2,040,265,428 | +3.55% |
| Stable Deque | 432,400,807 | 499,090,709 | +15.42% |

## Memory and working-set limits

| Populated collection | Main allocated bytes | Stable allocated bytes | Store block bytes | Main change | Block change |
|---|---|---|---|---|---|
| Retained Map | 22,347,776 | 1,376,256 | 4,225,280 | +1,048,576 | +65,536 |
| Retained HashMap | 24,444,928 | 1,376,256 | 4,223,488 | +0 | +0 |
| Retained Vec | 20,250,624 | 1,376,256 | 2,126,592 | +0 | +0 |
| Stable Map | 18,153,472 | 7,667,712 | 7,087,616 | +0 | +0 |
| Stable HashMap | 18,153,472 | 7,667,712 | 6,346,496 | +0 | +0 |
| Stable Deque | 18,153,472 | 1,376,256 | 975,616 | +0 | +0 |

Memory totals cover the whole benchmark canister, including its root and empty sibling attachments, rather than an isolated collection footprint. Map height pools add 64 KiB of Store allocation and 1 MiB of main-memory high-water capacity. Other reported collection capacities are unchanged. Heap controls all use 18,153,472 main bytes and 1,376,256 stable bytes: their data consume the preallocated transient heap, so zero incremental Wasm growth is not zero heap usage. Main/stable capacities are high-water allocations, not live object size; full counters and remaining platform capacities are in the raw records.

The control cache holds at most 32 nonempty disjoint entries, a 16 KiB payload budget and at most 4 KiB per copied root, plus bounded index/Rc bookkeeping. It caches control bytes, not collection entries. Large directories bypass it and many-module working sets can evict entries. Normal messages retain this transient cache; a fresh Store open/KEEP starts empty. The steady-state read benefit is not a measured cold-open speed gain or a promise for every working set.

The canonical V1 Wasm is 1,422,797 bytes and root-V2 is 1,558,464 bytes. Exact hashes, layout inspections and the other eight artifact sizes are preserved with the qualification.

## Upgrade, ownership and failure qualification

**791 native Store/Collections tests pass across 113 reported groups**, including compile-fail loan-escape checks. The [fresh ten-Wasm IC qualification](qualification-selected-final/qualification.json) stores 100,000 entries in each native collection in one actor, verifies all 300,000 values, then checks different-Wasm business-only upgrade, root V1→V2 adding a field, and repeated KEEP while preserving resource identity and allocation-root identity.

Before each rejected upgrade the fixture commits a latest sentinel. It pins the expected error, verifies the old module hash, latest values and identities, then proves fresh writes/deletes/allocations, nested alias use, final retirement and all original entries still work. The custom rejection fixture does not assert pre/post equality of every allocator counter. Separate trap/lifecycle fixtures do check their recorded counter invariants.

- Reordered native Entity ABI: `SchemaMismatch`.
- Isolated Map FORMAT 4→5 constant fault: `SchemaMismatch`.
- Hash/Vec compiled segment geometry fault: `SchemaMismatch`.
- Physical platform-format mismatch: raw Wasm `unreachable` before runtime reset.
- Store FORMAT 10→11 fault: `UnsupportedFormat` before allocator adoption.
- Deliberate failure after valid conversion: the exact intentional activation trap.

Explicit changed-native-value conversion, trap after forced growth, privileged query mutation discard, transient heap reset, creation before attachment, stable aliases, nested final-detach reclamation and stale-handle rejection also pass. The [actual Map FORMAT 3→4 binary boundary](height-format-boundary.json) and [actual native HashMap FORMAT 1→2 boundary](../2026-10-18-retained-sequences/hash-format-rejection.json) independently verify rejection with latest committed data and recovery. Those component binaries are separately recorded; a private constant fault alone would not establish a real layout transition. No old-format reader or compatibility shim is kept.

Bootstrap and Store admission checks read fixed headers and contract identifiers before interpreting their respective state. They do not scan the stable address space or all collection records. Source ordering plus isolated rejection artifacts support that scope; this is not a 500 GiB capacity benchmark or validation of every byte on startup.

## Provenance and reproducibility

The baseline is exactly twelve 100k-entry cohorts built with SDK `5d7e001`: nine native/heap cohorts from [qualification-links-heap](qualification-links-heap/results.json.gz), and three stable cohorts from [qualification-cache-baseline-stable](qualification-cache-baseline-stable/results.json.gz). They reuse the same canonical V1 SHA256 `4b7eee00e4d33500e0ea447bc530c8b4364d1ec212e7b6efced507e8d1962f36` and common noop protocol. The baseline predates the cache/height/tile improvements; it is not the original uniform-node Map baseline.

The selected qualification builds six canonical and four private fault Wasms from source `827e275`. Its SDK matches `83ef596` exactly; the public suite strictly reuses those compiled inputs through its [build lineage](qualification-selected-public/build-lineage.json). Both archives have 295 matching source hashes before build, after build and after execution. Every fault records its one changed source input and restores the canonical source. Source/artifact review and all measurements were independently audited by the IC reviewer.

All **600 isolated measurements and 4,608 consecutive updates** have verified outcomes, positive paid debits and correct balance accounting. All three isolated trials match exactly. The 144 sequences have unchanged before/after memory snapshots and observed 32 ns virtual-time advancement. Every isolated point/sequence has one recorded noop update before the measured balance; none occurs between consecutive calls. Snapshot-heavy performance and fresh lifecycle actors are separate to avoid snapshot compilation install-debit interference.

Population happens earlier in committed updates. The body starts after request decoding and ends before final reply work. Single public getters include admission; admitted hot loops have narrower boundaries. Complete observed cycle debits include charged execution outside those timers and fixed costs; no conversion to whole-call instruction counts is made. An earlier noop update does not preserve the next execution’s accessed/dirty tracking.

Files: [compact comparison](selected-comparison.json), [audit](qualification-selected-audit.json), [native receipt](qualification-selected-native.txt), [full generated tables](qualification-selected-public/report.md), and [exact compressed raw results](qualification-selected-public/results.json.gz). The gzip decodes byte-for-byte to the original uncompressed `results.json`, whose digest is recorded in the audit; uncompressed local duplicates remain ignored. Earlier packets are preserved. Only documentation changed after the source guards closed; no candidate was merged into main.

This compact research copy preserves the report from experimental commit `b12e473`, with baseline links directed to byte-exact compressed copies. [Copy receipt](selected-research-copy.json) records the source and copied hashes.
