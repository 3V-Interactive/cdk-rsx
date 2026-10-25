# Rejected moderation chunk log — 23 October 2026

Reject the chunked report log. The combined candidate passed exact behavior
checks but increased ordinary report admission costs enough to stop its Large
run. This is a losing experiment, not selected application code.

The [baseline](../manifests/00-artifacts-baseline-final.json.gz)
is commit `98c2773811655e721bf55aac9c672b1a5f17670e`, Wasm SHA-256
`75a8a13018017553e3ecabaf837928e97013aa0eaec804c46514e0bd5886c8ab`.
The [rejected candidate](../manifests/01-artifacts-candidate-01.json.gz)
is commit `66bb7dbe4641cca56e8a674c7134b2b63fcea687`, Wasm SHA-256
`ad0aac94f49083c8233eaeec1ceb35b5e538c85a114141a02cccd1c8e1d293a6`.
It combines packed 64-byte reports in lazy 1,024-row native Vec chunks with the
SDK joint-query/caller changes. Both builds preserve the same public Wire
contract; the comparisons verify matching host inputs and exact oracle results.

The [Small comparison](../INDEX.json) has
58 workload rows. The [supplemental comparison](../INDEX.json)
captures every one of 2,304 genuine report admissions, including the first
admission and both chunk transitions. Across all admissions, mean complete
instructions rise **19.22%**; the 2,296 ordinary admissions rise **19.18%**.

| Operation and cohort | Samples | Complete instructions Δ | Mean page fees, before → after | Non-page remainder Δ |
| --- | ---: | ---: | ---: | ---: |
| New report, Small | 16 | +20.16% | 1,200,000 → 1,480,000 | −1,253.8125 |
| Own report, supplemental | 16 | +16.78% | 430,000 → 505,000 | −548.125 |
| Resolve, supplemental | 16 | +13.71% | 910,000 → 1,060,000 | −1,218.25 |
| Pending page of 50, supplemental | 16 | −5.42% | 605,000 → 585,000 | −26,388.5 |
| Resolution retry, supplemental | 16 | −5.09% | 590,000 → 560,000 | −604.125 |
| Admit ID 512 | 1 | +22.46% | 880,000 → 1,120,000 | −992 |
| Admit ID 1,025, new chunk | 1 | +73.84% | 880,000 → 1,600,000 | +65,467 |

Complete instructions include page fees. “Non-page remainder” is their arithmetic
difference, including APIs, stable access, copies, codecs, Store/allocation work
and Wasm execution; it is not isolated CPU or business-body cost. Single-boundary
rows are individual physical calls, not distributions.

The [ID-512 traces and digests](../receipts/chunk-rejection.json.gz) explain the
ordinary-call loss: complete instructions increase from 1,064,311 to 1,303,319,
while the non-page remainder falls from 184,311 to 183,319. The candidate adds
access to heap region 38 and newly dirties regions 38 and 74: three additional
80,000-instruction charges account for the 240,000 fee increase. These region
IDs belong to these artifacts. The result is consistent with an exclusive
64-KiB chunk and its outer descriptors opening regions that compact native Map
nodes can share with other allocations. Fewer pointer/search operations did not
offset those fees. The Map baseline did not have whole-buffer reallocation;
that concern applied only to the unselected plain-Vec alternative.

Final supplemental capacity counters match at 16,842,752 heap bytes and
3,538,944 stable bytes. These are capacity/high-water counters, not live memory
or host RSS; equal capacity does not imply equal per-execution region charges.

Exact receipts, lifetime identities, pending/review behavior, committed chunk
boundaries, generic report/resolution trap rollback and populated KEEP pass.
The 100,000-report cap is covered natively; actual IC coverage is 2,304 admitted
reports plus fresh work after KEEP. No actual trap exactly at allocation of a
new chunk was tested. No unsafe code, allocator/runtime change, schema fallback
or migration adapter was introduced. The chunk candidate's Large run was not run.

Commit `12f373db42b21d53473090b8715b8e476c5b9554` restores the packed Map log
while retaining the joint-query changes. At the rejection handoff its 71 native
tests passed and separate canonical/actual qualification was pending. Rejecting
chunks does not establish that replacement's performance; its measurements
must stand independently. No further chunk or allocator variants are selected.

Links above point to retained portable results/manifests or projected execution ledgers. Original author bytes and original local evidence identities remain in INDEX.json.
