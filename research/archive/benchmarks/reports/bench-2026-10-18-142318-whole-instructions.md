# Whole-wrapper instruction comparison — 2026-10-18

These are direct IC `performance_counter(0)` readings after the **actual generated
update wrapper returns**: decoding, application work, response encoding, reply and
executor cleanup are included. The appended observer adds a small call/counter
cost and the IC may precharge its small bookkeeping block. These are metered
wrapper-through-return counts, not cycle conversions or subtracted noop estimates.
[Scheduler-only round overhead](../../../experiments/2026-10-18-memory/2026-10-18-ic-instruction-accounting.md)
is outside this canister counter.

All maps were populated in earlier committed calls. The five controls use the
same `Request { kind, operation, keys, repeat }` endpoint. This is not a generic
scalar `get(u64)` cost or a comparison of collection algorithms alone. RSX is
wasm64; upstream is wasm32. Unlike cycle prices, instruction-budget counts are
reported directly in the IC meter's units.

## Representative input traces: primary whole-endpoint averages

Each cell is the summed complete generated-endpoint instructions divided by the actual number of separate calls, across three different seeded traces. These are input-coverage samples, not three repeat trials of one key. Every trace starts from the same committed population, receives one separate no-op, then runs without queries, snapshots, status calls or warmups between updates.

Hits, misses and same-value replacements use 1,024 calls per seed. New insertions use min(population, 1,024) distinct absent odd keys spread across the existing even-key ranks, including at most one key just above the maximum. At size 100 this is 99 interior insertions plus one upper-edge insertion, ending at 200 entries; at size 100,000 the trace ends at 101,024. Small maps cycle shuffled permutations for reads/replacements, so 1,024 calls do not imply 1,024 unique keys.

Replacement writes the existing deterministic value again; this is not a changed-value update. Three trace seeds share one fixed population insertion history. They do not establish all workload distributions or population histories. The endpoint remains the normal vector-bearing Request API, not a scalar get endpoint.

### 100,000 initial entries: instructions per complete call

| Trace | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---|---|---|---|---|
| seeded-hits (1,024 calls/seed) | 1,159,154.26 | 944,333.94 | 7,612,553.65 | 1,201,829.49 | 4,649,962.25 |
| seeded-misses (1,024 calls/seed) | 1,166,439.80 | 943,554.74 | 7,613,059.02 | 1,209,586.05 | 4,653,949.97 |
| seeded-replacements (1,024 calls/seed) | 1,432,653.49 | 1,411,803.58 | 7,617,100.63 | 1,303,858.93 | 4,681,372.60 |
| seeded-insertions (1,024 calls/seed) | 1,445,153.49 | 1,449,814.69 | 7,696,776.74 | 1,502,236.46 | 6,233,967.30 |


Body-only distribution below is profiling evidence. Whole-endpoint median/p95/max are **unavailable**: the observer records totals outside the trace, without querying between calls or adding a guest-memory log. Whole averages above include runtime/transport costs that these body percentiles omit.

| Control | Trace | Body mean | Body median | Body p95 | Body max |
|---|---|---|---|---|---|
| RSX retained | seeded-hits | 247,710.50 | 255,825.0 | 256,124 | 336,041 |
| RSX stable | seeded-hits | 30,027.52 | 29,692.0 | 29,793 | 109,793 |
| RSX heap | seeded-hits | 23,176.25 | 2,152.0 | 82,405 | 242,285 |
| Upstream stable | seeded-hits | 499,678.35 | 508,244.50 | 591,725 | 754,427 |
| Upstream heap | seeded-hits | 154,307.66 | 161,797.0 | 321,720 | 402,093 |
| RSX retained | seeded-misses | 254,996.04 | 255,845.0 | 256,135 | 336,052 |
| RSX stable | seeded-misses | 29,248.32 | 29,175.0 | 29,234 | 109,186 |
| RSX heap | seeded-misses | 23,942.03 | 2,196.0 | 82,421 | 242,316 |
| Upstream stable | seeded-misses | 507,435.63 | 507,109.0 | 590,296 | 753,901 |
| Upstream heap | seeded-misses | 158,477.67 | 161,852.0 | 321,835 | 402,118 |
| RSX retained | seeded-replacements | 520,378.94 | 506,552.0 | 747,334 | 988,505 |
| RSX stable | seeded-replacements | 496,732.16 | 520,534.0 | 520,969 | 681,072 |
| RSX heap | seeded-replacements | 28,802.95 | 1,920.0 | 161,852 | 321,908 |
| Upstream stable | seeded-replacements | 600,889.17 | 599,715.0 | 687,790 | 1,459,716 |
| Upstream heap | seeded-replacements | 187,891.10 | 161,802.0 | 401,388 | 481,906 |
| RSX retained | seeded-insertions | 532,878.94 | 506,919.0 | 747,709 | 1,239,427 |
| RSX stable | seeded-insertions | 534,743.27 | 522,887.0 | 524,226 | 1,752,385 |
| RSX heap | seeded-insertions | 36,569.30 | 2,320.0 | 163,138 | 483,677 |
| Upstream stable | seeded-insertions | 799,186.13 | 761,320.50 | 1,050,182 | 1,464,716 |
| Upstream heap | seeded-insertions | 87,932.65 | 81,883.0 | 321,865 | 1,043,595 |


All 61,440 representative calls passed exact per-call outcomes and final cardinality checks. The runner then verified every original row and every selected key. Seeds, ordered little-endian-u64 key digests, initial/final population, memory and raw component samples are retained. These new workloads run only in the observer phase; original function bytes are preserved, but no duplicate uninstrumented trace or body-parity claim is made for them.

## 100,000 entries: individual point and batch diagnostics

Every cell is the **generated-endpoint instruction total**. Multi-read,
scan and insert-128 rows are totals; warmup reads inside a method are included.
One restored trial was run; repeatability was not measured.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| Lowest-key lookup | 1,163,410 | 1,018,585 | 7,431,536 | 965,535 | 4,538,412 |
| Middle key lookup | 1,083,645 | 938,749 | 7,512,076 | 1,205,898 | 4,618,875 |
| Last key lookup | 1,164,481 | 938,660 | 7,512,906 | 1,208,397 | 4,699,587 |
| Missing key lookup | 1,163,766 | 938,190 | 7,512,107 | 1,204,702 | 4,618,900 |
| Insert one new key | 1,415,382 | 1,432,308 | 7,512,868 | 1,378,532 | 4,699,920 |
| Replace one existing value | 1,334,793 | 1,429,826 | 7,512,511 | 1,297,464 | 4,699,579 |
| Insert 128 new keys, total | 2,150,907 | 6,397,841 | 7,782,772 | 8,307,636 | 5,094,643 |
| 1,024 admitted reads, total | 5,861,902 | 22,937,789 | 9,046,388 | 32,918,312 | 6,944,289 |
| 32 same-key admitted reads, total | 1,112,588 | 1,661,000 | 7,546,020 | 2,042,404 | 4,649,049 |
| 32 same-key ordinary reads, total | 1,171,910 | 1,660,050 | 7,545,184 | 2,041,050 | 4,647,724 |
| 32 near-key ordinary reads, total | 1,419,470 | 1,818,579 | 7,625,610 | 2,292,423 | 4,728,103 |
| 32 far-key ordinary reads, total | 3,101,560 | 1,738,414 | 7,708,772 | 5,748,219 | 5,770,807 |
| One warmup + one same-key read, total | 1,084,918 | 1,272,122 | 7,513,727 | 1,233,191 | 4,620,298 |
| 32 warmup + 32 same-key reads, total | 1,139,750 | 2,071,898 | 7,575,857 | 2,899,658 | 4,673,740 |
| 32 warmup + 32 far-key reads, total | 3,079,106 | 6,628,626 | 7,743,033 | 6,633,996 | 5,799,906 |
| 1,024 warmup + 16,384 reads, total | 24,299,014 | 233,001,020 | 26,711,708 | 468,625,621 | 21,957,817 |
| Scan all 100,000 entries, total | 9,904,882 | 96,798,691 | 14,980,880 | 150,203,664 | 11,846,525 |

## Consecutive updates

Each trace consists of 32 actual updates, one lookup per update. Values are the
mean of all 32 wrapper counts, over the configured trial count. There are no intervening
queries, warmups, status calls or snapshot operations within a trace.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 32 same-key calls, mean per call | 1,086,896.12 | 943,885.31 | 7,673,248.88 | 1,210,574.38 | 4,623,560.44 |
| 32 near-key calls, mean per call | 1,159,632.38 | 943,839.34 | 7,685,762.19 | 1,183,604.28 | 4,566,072.28 |
| 32 far-key calls, mean per call | 1,154,697.69 | 946,334.19 | 7,613,361 | 1,195,994.28 | 4,658,656.78 |
| 32 spread-key calls, mean per call | 1,157,207.50 | 943,847.16 | 7,600,868.91 | 1,200,159.91 | 4,661,163.72 |

## Thirty-two ordinary reads inside one update

These divide the complete update by its 32 lookups; they include request and
reply work once. This is batching/amortization, not the cost of 32 separate calls.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| Same-key loop, per lookup | 36,622.19 | 51,876.56 | 235,787 | 63,782.81 | 145,241.38 |
| Near-key loop, per lookup | 44,358.44 | 56,830.59 | 238,300.31 | 71,638.22 | 147,753.22 |
| Far-key loop, per lookup | 96,923.75 | 54,325.44 | 240,899.12 | 179,631.84 | 180,337.72 |

## Noop after committed population

A noop still executes its normal SDK endpoint wrapper. The observed noop before
the middle-key measurement is shown separately and is never subtracted. Any
population-dependent wrapper cost requires separate profiling; it is not
attributed to the map lookup here.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 100,000 entries | 581,266 | 582,045 | 3,938,209 | 491,626 | 3,050,915 |

## Smaller maps and population

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|

Population totals cover the earlier committed insertion updates, excluding their
separate preparatory noop. Population occurs once per control/size, followed by
the configured restored measurement trials.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 100,000 inserts, total | 700,090,182 | 3,995,686,433 | 602,752,961 | 4,991,790,562 | 531,607,999 |

## Qualification and reproduction

All **1,215** original body/hot/warmup/outcome records are identical
to the uninstrumented run: 490 population chunks,
85 isolated updates and 640
consecutive updates. Instrumentation preserved every original function body,
import, data segment, memory/table layout and custom metadata. The query used to
read totals grows a temporary page; actual IC checks confirm that growth is
discarded. Totals are queried only before the preparatory noop and after the
complete measured interval, with exact measure/noop call-count deltas.

The [compressed raw results](../../../experiments/2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/results.json.gz),
[audit](../../../experiments/2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/audit.json), [artifact identities](../../../experiments/2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/artifacts.json)
and [protocol](../../../experiments/2026-10-18-whole-instructions/protocol.md)
retain the evidence. All 311 source inputs matched before/build/after
execution. No SDK implementation changed. This probe measures ordinary calls;
it does not repeat the separate upgrade suite.

```sh
FOUR_WAY_ORIGINALS=/absolute/path/to/qualified/four-way/archive \
  bash bench/four-way/instructions.sh
```
