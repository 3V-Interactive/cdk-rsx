# Inline live Cell loans

Frozen implementation `b4e0eb09` passes component qualification. It reduces
complete Heavy16 instructions by **0.800424%** from dense-only while improving
both latency scopes. Actual-main integration and retained-RRT protection remain
separate parent-owned gates. The [compact receipt](INLINE-LOANS-RECEIPT.json)
pins the ordinary artifact, native checks, complete raw audit and lifecycle run.

This isolated variant starts at dense-buffer source `25904736`, artifact
`9109af10`: 653,114,199,925 complete Heavy16 instructions / 105 rounds.
Its request-receipt latency is 45.0/56.4/58.8 seconds for 18,000 root requests
(excluding the IC ingress queue); admission latency is 43.8/55.2/58.2 seconds
for 19,200 roots and children. The control's native, lifecycle and actual-main
qualification remain separate from qualification of this change.

Previously every first live Cell identity pushed a LoanEntry into a TLS Vec.
The final guard dropped that Vec's entire backing so KEEP could drain Global.
Sequential single-cell reads therefore repeatedly allocated and freed loan
bookkeeping, even while their stable segment payload was already cached.

The new transient table has a compact prefix of four live LoanEntry slots and
dynamic overflow for additional simultaneously live identities. Lookups inspect
both sets before granting a reader or writer, so a free inline slot cannot hide
an existing overflow loan. Inline removal copies only the final live inline
entry into the removed slot. Overflow removal swaps its final live entry and
drops the Vec backing immediately when empty, including while inline guards
remain. The active prefix defines live membership; unused static bytes carry no
authority and are overwritten before reuse. There is no durable per-object
metadata, stable layout change or new maximum live-guard limit.

Each CellLoan still owns its ContextLoan. Its context identity comes directly
from that existing token, avoiding a duplicate epoch field and TLS lookup. The
foundation token alone does not pin an allocation: per-Block reader/writer
exclusion remains necessary and still prevents retirement through a decoded
alias. Failed acquisitions release their foundation token normally. Context
rollover clears quarantined bookkeeping after complete native host rollback;
old guard drops cannot decrement a newer matching-block loan. Forgotten guards
still reject frame publication and quarantine native providers. Production
rollback remains the IC's responsibility.

Focused tests cover common inline readers without overflow allocation, writer
and alias-retirement rejection in both storage tiers, freed inline slots while
overflow remains live, release of empty overflow before final inline guards,
24 nested distinct identities with repeated readers, and escaped/forgotten
overflow guards across rollback and a new matching-block epoch. Existing stale
edit and forgotten-edit tests remain. The implementation adds no unsafe code.

Performance selection uses an ordinary artifact with unchanged codecs, stable
segments, working-set limits, application behavior and benchmark settings.
No new cache or prefetch policy is introduced, and no per-API repeated 80k page
charge is assumed. Native trace page fees describe heap only. The intended gain
is less allocation and bookkeeping work; complete instructions, both scoped
latency vectors, rounds, calls and memory must be measured before selection.

## Matched results

| Complete Heavy16 metric | Dense control `9109af10` | Inline4 `8c95d939` |
| --- | ---: | ---: |
| Instructions | 653,114,199,925 | 647,886,515,379 |
| Complete rounds | 105 | 105 |
| Primary + maintenance rounds | 103 + 2 | 102 + 3 |
| Receipt latency p50/p95/max, seconds | 45.0 / 56.4 / 58.8 | 44.4 / 55.2 / 58.2 |
| Admission latency p50/p95/max, seconds | 43.8 / 55.2 / 58.2 | 42.6 / 54.0 / 57.6 |
| Physical calls | 3,218 | 3,212 |
| Heap capacity after drain, bytes | 269,484,032 | 269,484,032 |
| Stable capacity after drain, bytes | 295,043,072 | 291,045,376 |
| Included heap page instructions | 72,279,600,000 | 72,160,480,000 |

The unchanged work completes 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint messages, 360,000 Wire frames and 27,600 blocks. There are zero
rejections, traps, reoffered frames or final errors; 1,024 canonical blocks are
checked. Complete totals include the ordinary publication/maintenance tail and
final working-set flush. Receipt latency excludes the IC ingress queue and
covers 18,000 roots; admission latency covers 19,200 roots and children.

The net saving is 5,227,684,546 instructions. Included heap fees fall only
119,120,000; the remaining 5,108,564,546 difference is **not pure compute**.
Callback instructions increase 448,240,552 in aggregate despite the net gain.
The complete reactor-turn maximum is 508,318,251, versus 510,945,792 for dense;
its p95 nearest-rank value is 506,198,050. Timer-executor maximum is 507,536,722.
The cooperative 500M body budget is unchanged; these are complete wrapper values.

The small matched screen improves 2,004,780,470 to 1,990,448,020 instructions
(0.714914%), with the same work, 13 rounds, both latency vectors, calls and memory.
Its heap fees increase 1.6M; it does not establish a per-loan page-fee saving.

Collections tests and doctests pass 62 checks, including the five focused Cell
tests; twelve Store stable-publication/rollback tests also pass. Independent
review passes the inline/overflow exclusion, compaction, epoch and cleanup
proofs. An independent IC audit rehashes 596 live/archived sources, 18 outputs and
all 47,360 raw trace rows, reproducing totals, functions, work and page equations.
The ordinary artifact has no diagnostic features and matches all twenty runtime
host sources, workload configuration and pinned server with the dense control.

The same artifact passes all five actual-IC application lifecycle checks:
typed heavy work, drained KEEP preserving history/replay/counters/peers/metrics,
fresh work after KEEP, rejected pending KEEP without state loss, and continuation
of the original wait followed by drained KEEP. All 616 build references and
four source/runner pins match; post-lifecycle source/archive/output verification
passes. Owned full instance 206 and lifecycle instance 209 are deleted. No
native-target timing, cycle subtraction or stable-page model replaces these
ordinary complete-execution measurements.
