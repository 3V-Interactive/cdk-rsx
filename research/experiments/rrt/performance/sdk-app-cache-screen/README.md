# SDK cache reuse: populated application screen

Candidate `26504194` preserves all measured actions, outcomes and inspected state
across **2,568 calls**, two population sizes (100 and 100,000), three trials and
four controls. Source guards and original/observed endpoint checks pass.

Performance is mixed. This candidate is **not accepted as a no-regression win**.
The baseline SDK matches `59e3bfa1`; the candidate includes unchanged-reference
proofs, control refresh changes and Store write-cache reuse, so this comparison
does not isolate cache reuse from those earlier SDK changes.

| Control | Change in summed whole instructions | Worst measured case | Change |
| --- | ---: | --- | ---: |
| rsx-retained | -0.720% | 100,000 / preview-missing | +9.493% |
| rsx-stable | -0.013% | 100 / preview-missing | +10.449% |
| rsx-heap | +1.574% | 100,000 / transfer-rejected | +14.038% |
| upstream-stable | +0.000% | 100 / checkout-distributed32 | +0.000% |

Distributed retained writes improve approximately 0.96–2.63%; distributed retained
previews regress 0.28–0.36%. The worst short cases and the heap-control regression
must not be hidden by those improvements. Placement/cache-footprint effects are
being investigated, not established as the cause.

Means include every call in each trace; no no-op was subtracted. Cycle debits and
post-population memory are separate in [all rows](comparison.json). Each cohort
contains two N-entry maps and max(10, N/10) receipts. The baseline and candidate
archives preserve all sample memory boundaries, observer counters and results.

[Distributed tables](comparison.md), [receipt and file hashes](receipt.json).
The receipt also records a report-path recovery after successful measurement;
no measurement was discarded or rerun. Wasms remain in ignored build archives.
