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

## 100,000 entries: one complete update

Every cell is the **generated-endpoint instruction total**. Multi-read,
scan and insert-128 rows are totals; warmup reads inside a method are included.
Three independent restored trials produced identical totals.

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
mean of all 32 wrapper counts, repeated in three trials. There are no intervening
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
the middle-key measurement is shown separately and is never subtracted. Its cost
grows strongly with the ordinary heap population; the source of that wrapper
work requires separate profiling and is not attributed to the map lookup here.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 100 entries | 574,566 | 574,614 | 574,341 | 487,433 | 487,422 |
| 10,000 entries | 581,026 | 582,045 | 1,219,576 | 491,626 | 971,331 |
| 100,000 entries | 581,266 | 582,045 | 3,938,209 | 491,626 | 3,050,915 |

## Smaller maps and population

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 100: middle lookup | 1,060,223 | 987,101 | 875,745 | 783,550 | 694,116 |
| 10,000: middle lookup | 1,163,452 | 938,617 | 1,539,187 | 1,042,359 | 1,177,186 |

Population totals cover the earlier committed insertion updates, excluding their
separate preparatory noop. Population occurs once per control/size, followed by
three restored measurement trials.

| Operation | RSX retained | RSX stable | RSX heap | Upstream stable | Upstream heap |
|---|---:|---:|---:|---:|---:|
| 100 inserts, total | 1,733,615 | 4,083,379 | 919,962 | 3,239,083 | 745,460 |
| 10,000 inserts, total | 35,290,545 | 306,416,179 | 26,689,685 | 402,749,827 | 22,967,592 |
| 100,000 inserts, total | 700,090,182 | 3,995,686,433 | 602,752,961 | 4,991,790,562 | 531,607,999 |

## Qualification and reproduction

All **7,070** original body/hot/warmup/outcome records are identical
to the uninstrumented run: 545 population chunks,
765 isolated updates and 5,760
consecutive updates. Instrumentation preserved every original function body,
import, data segment, memory/table layout and custom metadata. The query used to
read totals grows a temporary page; actual IC checks confirm that growth is
discarded. Totals are queried only before the preparatory noop and after the
complete measured interval, with exact measure/noop call-count deltas.

The [compressed raw results](../../../experiments/2026-10-18-whole-instructions/final-2026-10-18-133650/results.json.gz),
[audit](../../../experiments/2026-10-18-whole-instructions/final-2026-10-18-133650/audit.json), [artifact identities](../../../experiments/2026-10-18-whole-instructions/final-2026-10-18-133650/artifacts.json)
and [protocol](../../../experiments/2026-10-18-whole-instructions/protocol.md)
retain the evidence. All 308 source inputs matched before/build/after
execution. No SDK implementation changed. This probe measures ordinary calls;
it does not repeat the separate upgrade suite.

```sh
FOUR_WAY_ORIGINALS=/absolute/path/to/qualified/four-way/archive \
  bash bench/four-way/instructions.sh
```
