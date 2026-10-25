# Stable allocation and Map decoding: actual-main qualification

Actual main stable artifact
`bb5712ad5a7ebeead54ff4753d3d64dca4cd1d76ef2d7143ea3beaf2178d3ca6`
passes complete matched Heavy16 and all five same-artifact lifecycle checks.
Actual-main native artifact
`b3278537c633cd4e0db76c3e26dc0a681bd27197b37d3a3179d31887ad7a6e3b`
also passes complete Heavy16 and all five same-artifact lifecycle checks,
exactly retaining every accepted native instruction/function/cycle/work/latency/
memory vector. Candidate branch results remain separate evidence.

The change reuses unpinned segment control allocations and decodes structural
Map/Set nodes directly from initialized provider slices into reserved working
vectors. SharedCell, Inline4 loans, fused header/payload reads, slab geometry,
cache bounds and explicit ownership remain. Public APIs, positional layouts,
ordering and workload limits are unchanged.

## Complete matched Heavy16

| Metric | Previous SharedCell main | Actual main stable | Actual main native |
| --- | ---: | ---: | ---: |
| Artifact | ac3f0441 | bb5712ad | b3278537 |
| Instructions including maintenance | 621,395,602,261 | **551,179,449,765** | 105,264,785,076 |
| Rounds including maintenance | 103 | **93 (91 + 2)** | 49 |
| Admission latency p50 / p95 / max (s) | 43.2 / 53.4 / 57.0 | **37.2 / 46.2 / 48.6** | 4.8 / 11.4 / 18.6 |
| Root receipt latency p50 / p95 / max (s) | 44.4 / 54.6 / 58.2 | **39.0 / 47.4 / 49.2** | 4.8 / 12.6 / 19.2 |
| Included heap-page instructions | 71,525,280,000 | 68,119,920,000 | 61,367,040,000 |
| Physical peer calls | 3,083 | 2,786 | 2,434 |
| Fleet-grown heap (B) | 269,484,032 | 269,484,032 | 269,484,032 |
| Fleet-grown stable (B) | 293,273,600 | 292,683,776 | 0 |

Complete instructions fall **70,216,152,496 (11.29975047%)** against the qualified
621B control. Admission p50/p95/max improves **6.0/7.2/8.4s** and root receipt
**5.4/7.2/9.0s**. Calls fall 297, included heap-page instructions 3,405,360,000,
and grown stable capacity 589,824 bytes; grown heap is unchanged. Stable still
costs **5.24 times** native instructions.

Lower complete cost does not make every entry cheaper:

| Entry statistic, instructions | Control | Actual main |
| --- | ---: | ---: |
| Reactor turn p95 | 506,440,269 | 507,081,402 |
| Reactor turn maximum | 509,107,080 | 510,780,813 |
| Receive p95 | 82,446,598 | 81,345,222 |
| Receive maximum | 148,585,013 | 178,843,866 |

Percentiles use nearest rank. The unchanged cooperative 500M controller-body
budget excludes some wrapper/finalization work; it is not a hard entry cap.
The main instruction/work/latency/page/function vectors reproduce the candidate,
but not every recorded value: actual-main complete charged cycles are
**1,289,409,577,306**, 976 below the branch's 1,289,409,578,282. Global
cross-canister interleavings also differ. Component gains are not added.

Both actual main artifacts complete 18,000 roots plus 1,200 children, 594,000 visits,
202,800 attempts, 180,000 endpoint messages, 360,000 frames and 27,600 blocks.
Seven graphs/public Wire match; 1,024 sampled typed blocks verify with zero
traps, rejects, reoffers or final errors, and final work drains. Receipt latency
covers 18,000 roots and excludes IC ingress queuing; admission covers all 19,200
workflows. The ordinary maintenance tail contributes six entries and 5,980,405
instructions. Heap-page fees are already included; observer queries, aborted DTS
and scheduler-only accounting are excluded. Grown bytes are capacity, not RSS.

Native exactly matches df1f914f. The earlier accepted **+50,045 instructions
(+0.00004754%)** versus 5d5fb059 remain explicit; actual MAIN adds no regression.
Its native artifact is independently rebuilt and run.

## Implementation and evidence

The [selected report](../2026-10-21-explain/README.md),
[compact receipt](../2026-10-21-explain/selected-main-receipt.json) and
[independent MAIN review](../2026-10-21-explain/main-independent-review.json)
retain the qualification in research.

- Unpinned eviction flushes/removes the old dirty identity, retains the unique
  Rc<Segment> control and initialized pooled payload, clears dirty tracking,
  and refills before publishing a new key. Failed reads publish no partial entry;
  pinned views, all-pinned scratch and finalization order are preserved.
- Structural Map/Set reads decode inside `Storage::read_with`, reserving entry
  and child Vec capacities from the validated live count. Missing-key insertion
  reuses that decoded root. Point probes remain selective; iterator frames keep
  owned encoded bytes across provider visits. Provider loans end before writes
  and nested retirement. There is no uninitialized codec slice or ownership shortcut.

Compiled source is MAIN based on `1dcd4dce` plus the frozen optimization/README
changes, identified by canonical archives rather than a clean-commit claim.
[Host roles](../../../rrt/tmp/explain-20261021/selected-main-host-roles.json)
separate that compiled source from checkout `6be4407e`, used only for frozen v1
benchmark, collector, auditor and lifecycle scripts. This preserves the matched
old `1fc9e6f5` server/API42653 comparison while MAIN's host tools advance.
The [stable audit](../../../rrt/tmp/explain-20261021/selected-main-heavy16/heavy16-audit.json)
checks 45,952 raw rows and 603 compiled inputs; the
[native audit](../../../rrt/tmp/explain-20261021/selected-main-native-heavy16/heavy16-audit.json)
checks 44,272 rows and 671 inputs. Both full runs and lifecycle suites pass.
[Final post-run verification](../../../rrt/tmp/explain-20261021/selected-main-post-run-verification.json)
(SHA-256 `4748ee373f4a7814e79cee4351ff7d9a8aa87c9f0da9750ae0db63326bc46910`)
rehashes 1,052 source/output/host records with no change, including the two
package READMEs frozen before the main builds.
[Metrics](../../../rrt/tmp/explain-20261021/metrics-ready.json) pin both latency
vectors and per-entry statistics.

Fresh SDK checks pass **184 (154 native plus 30 docs)** and RRts **186 (181
native plus five docs)**. One unchanged compiler fixture is separately reused
under an 85-input proof; state-contract checks pass 19 plus both intended
negative fixtures. These overlapping suites are not an aggregate test count or
a rerun of every historical actual-IC SDK/root/conversion gate.

The previous SharedCell main's [report](../2026-10-20-stable-shared-cell/README.md),
[receipt](../2026-10-20-stable-shared-cell/receipt.json) and
[independent review](../2026-10-20-stable-shared-cell/independent-review.md)
remain the frozen direct control. Earlier Inline4/fused, dense-pool and rejected
experiments keep their own source and qualification scope there and in the
[buffering history](fresh-buffered/README.md).

## Separate profiler and collector scope

The newer `2e1dae35` binary and exact optimized-DWARF artifact `fac30ed5` supplied
a diagnostic 507,448,704-instruction executor turn. Static prepaid Wasm plus
bulk lengths account for **94.70%**; the ledger has zero adjustment/unexplained
charge. Of 600 selected source points, 566 resolve to archived lines. This is
point coverage, not charge coverage, a complete caller profile or pure computation.
The profile motivated allocation/copy hypotheses; it is not a full-run cost split
for bb5712ad. See [IC semantics](../2026-10-21-explain/ic-semantics.md) and
[source profiling](../instruction-attribution/design.md).

MAIN host collector `2ac70c63` supports checked decimal strings and bounded
append-only shards. Two Bun and 30 Node checks pass; a sixteen-cell, two-round
screen retained 327 rows across 80 shards. That is a collector screen, not a
complete new-binary Heavy16 baseline. It is not the frozen v1 host used for
this old-binary performance qualification. See
[collector evidence](../2026-10-21-explain/capture.md).

## First-read costs and measurement limits

The first-read helper can avoid native stable-source mapping; it does not make
the call free. The pinned API still debits `20 + requested_bytes`, copies source
bytes into heap, and can incur destination-heap access/dirty costs. Buffer
initialization, codec work, loan checks and finalization also remain. Fusion
removes duplicate local cache/pin/header-copy work; this run does not attribute
its saving to avoided stable mapping fees. Repeated API calls do not each pay
another 80k region fee in the same execution. See
[direct pricing evidence](page-pricing.md) and
[first-read opportunities](first-read-opportunities.md).

The historical dense-era feature artifact `80ed163a` observed 32 controller
turns across eight partial rounds on four canisters. All 1,020 physical 4-KiB
reads were novel within their observed turn, with zero prior overlap/unknown;
825 repeated 64-KiB read-region occurrences accessed different observed 4-KiB
granules. Its 1,539 writes include later writes, explaining summed final
read/write overlap over 918 granules. This is neither this new artifact's
capture nor whole Heavy16 traffic/fee evidence, and it proves no whole-execution
bypass eligibility. Diagnostic counters are compiled out of ordinary builds;
the current native trace exports heap sets only. Exact historical hashes and
scope remain in [the diagnostic report](../2026-10-20-stable-page-reuse/README.md).
Neither page counters nor an instruction remainder establishes pure computation.
