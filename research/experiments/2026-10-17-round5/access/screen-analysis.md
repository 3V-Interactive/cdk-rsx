# Write-fusion screen: benefits and residuals

Screen `2026-10-17-043949` compares the exact frozen source/tests against baseline
`a861045` / `041451`, using unchanged ordinary catalogs at 100 and 100k on both
placements. This is a one-trial exploratory screen, not repeated qualification.

All 126 native executions passed, including eight object-preflight tests. The
preparation notes incorrectly called that fixture nine tests; the executed test
binary and exact source both contain eight. Its stable cold Write trace now reads
one 76-byte header/prefix window, matching the existing Read trace. This proves
fewer physical requests in that fixture, not a universal instruction saving.

The 1,492 body cases include 494 wins, 910 unchanged and 88 losses. All 90,384
comparable committed memory observations are unchanged; 216 metrics are unavailable.
Memory snapshots do not measure intra-call allocation traffic or dirty pages.

## Large stable gains that do occur

| 100k workload | Baseline body | Candidate body | Change |
| --- | ---: | ---: | ---: |
| Radix take missing key | 188,115 | 106,664 | −43.30% |
| Radix remove missing key | 223,829 | 142,378 | −36.39% |
| Radix put existing key | 472,730 | 391,279 | −17.23% |
| Radix insert existing key | 473,443 | 391,992 | −17.20% |
| Set clear with zero budget | 172,946 | 93,011 | −46.22% |
| Bloom clear | 256,828 | 176,932 | −31.11% |

The near-80k deltas are consistent with avoiding a separate stable-region mapping
obligation. They are workload-specific. Radix existing-key updates actually change
the value by seven; they are not no-ops. Their inline values update private nodes
without allocating another payload. Bloom clear changes generation/length in its
retained descriptor, while Set clear-zero performs no tree traversal. These paths
do not necessarily reintroduce the stable object-header overlap later.

## Common paths and residuals

Stable Map single read remains exactly 205,018, as expected for an unchanged Read
path. Stable Map single insertion increases by 206 to 624,912 (+0.033%). Its checked
collection root still reads allocation liveness/header facts, so removing the prior
module-field overlap may merely move the mapping charge. No charged-address trace
isolates that explanation in this screen.

Stable NodeStore single insertion improves 0.513% and 32 insertions improve 2.93%,
but 32 removals regress 0.942%. Its 100k read-only page32 scan regresses 0.277%, while
page256 improves 0.538%. These query-scope scans do not call the modified Write
helper: shared code generation or transient heap history are possible causes,
not an established instruction attribution. No new profile or variant was made.

The candidate does not remove the general scope-entry floor, nor does it broadly
improve point operations. Its remaining case is the specific stable update paths
above versus the extra private admission implementation and measured residuals.
Final acceptance is a separate selection decision.

Evidence:

- [Candidate/source/native receipts](../../../archive/artifacts/2026-10-17-round5/access/candidate.json)
- [Exact instruction comparison](../../../archive/artifacts/2026-10-17-round5/access/comparison/instructions.csv)
- [Comparison metadata and memory counts](../../../archive/artifacts/2026-10-17-round5/access/comparison/summary.json)

Frozen source/tests, production and benchmark fixtures were not edited during this
analysis. All instruction values describe measured body intervals, not total billed
call costs or end-to-end latency.
