# Initial streaming result

Reject the initial multipart streaming candidate for selection. It preserves
source-level ownership and request bytes, passes native checks and builds
canonically, but increases complete Heavy16 instructions and cycles. The later
boxed/outlined carrier is an independent candidate and has no result here.

The frozen pair is factory `4305fc0f` / SDK `6f9b0805`, installed Wasm
`8669fb73065e4a5303b7b4c94ce3f84194893330386b499ec231c3659bbd4a58`.
[Canonical audit](streaming-canonical-review.json) rehashes 997 archived source
files and 24 outer-manifest outputs. Installed size is 3,652,460 bytes, 3,280
above fresh control (+0.0898832%). The independent
[source/native follow-up](streaming-source-review.json) confirms frozen source
and executable identity; native tests and actual IC performance remain distinct.

[Deployed Wasm evidence](streaming-wasm-review.json) establishes that the
ordinary `Call::into_future` path increases its stack frame from 144 to 176
bytes, its Call copy from 128 to 160 bytes and its runtime allocation request
from 160 to 192 bytes. The shared append helper reserves 4,096 stack bytes
before inspecting the Bytes/Parts discriminator. Its Bytes arm still submits
one nonempty slice, but the compiled shared path is changed. Pointer adjustment
alone is not a page touch; exact page effects come from measurement below.

[Independent raw audit](streaming-raw-audit.json) verifies all 1,648 shards and
44,252 entries, with zero cycle residual.
[Matched comparison](streaming-matched-comparison.json) establishes:

| Complete finished replicated measure | Candidate | Change |
| --- | ---: | ---: |
| Instructions | 82,698,118,508 | +381,279,044 / +0.463185% |
| Included page instructions | 42,469,600,000 | +269,440,000 |
| Other I by subtraction | 40,228,518,508 | +111,839,044 |
| Cycles | 345,182,396,016 | +762,558,088 / +0.221404% |

Transport replies add 280,640,000 page I: 1,754 more first-access and 1,754 more
first-dirty events. The timer executor saves 12,480,000 page I while adding
111,636,503 non-page I. Smaller changes in timer/receive roles complete the
ledger. No callback instruction profile identifies the exact faulting object,
and no per-API profile totals the candidate's append count. The larger shared
state and coalescing work are real compiled changes; this review does not assign
the whole regression to a specific field or API without that evidence.

All physical entries, work, calls, request/reply bytes, captured configuration,
29.4-second model time, latency summaries and grown Wasm/stable capacity match.
All cycle increase is twice instruction increase. Sending the same bytes cannot
remove the frozen 50 I/byte append tariff; each additional append also adds 500
I. No ordinary Wire/RRts performance qualification is needed to select this
rejected variant. A later selected shared-Call replacement would still require
that broader cost guard.
