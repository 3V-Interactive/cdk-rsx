# Lazy boxed Store cache: populated application screen

Candidate `b5c46631` moves the retained write cache behind a lazily allocated,
reused Box. It uses the same 2,568 calls, populations, outcomes and state checks
as the [preceding screen](../README.md); all pass. Whole-call instruction totals
are still mixed against the unchanged original SDK control.

| Control | Summed instructions | Worst case | Change |
| --- | ---: | --- | ---: |
| RSX retained | −0.835% | 100,000 / preview-missing | +9.384% |
| RSX stable | −0.131% | 100 / preview-missing | +10.204% |
| Heap | +1.357% | 100,000 / transfer-rejected | +14.038% |
| Upstream stable | unchanged | all | 0% |

This change does not establish that an enlarged inline Store header caused the
preceding regressions, and it does not fix them. Heap operation bodies bypass
Store access; initialization allocation/layout and build effects still need
isolation before attributing the difference. The candidate is not promoted.
A separate screen of the earlier SDK changes will isolate their contribution.

[Every case, cycle debit and memory population](comparison.json),
[distributed-operation tables](comparison.md), [source/results receipt](receipt.json).
No no-op was subtracted. All calls contribute to each primary mean. The baseline
raw campaign remains in the parent directory; this packet preserves the new raw
campaign, source guards and observer proofs. Wasms remain in ignored archives.
