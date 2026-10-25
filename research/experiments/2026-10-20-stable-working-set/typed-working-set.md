# Typed working rows: current-code experiment

**Rejected after applying the latency requirement; production API and RRts
adoption removed.** Frozen source
`8970dee2203b233f999e1cc1b1a1774c3a18ec4e`, based on `55f4f103`, completes Heavy16
in **739,107,638,416 instructions / 128 rounds**, saving **5,952,635,925
instructions (0.798947%)** against the selected control. The five additional
rounds and higher latency remain explicit tradeoffs. Actual main-artifact
reproduction is separate; these are isolated candidate results.

`Cell::with_working_vec(field, limit, callback)` holds the actual exclusive Cell
loan and selects a child Vec with its exact compiled field token. The private
working constructor requires that owner exclusion: a mutable descriptor or
ContextLoan alone is not an allocation pin. It decodes actual live rows once,
reuses typed lookup/edit/remove, then publishes touched rows once. Structural
changes encode all surviving live rows and update the parent descriptor before
releasing the loan. Unchanged sessions publish nothing. Oversized initial tables
skip the callback; a full working insertion returns its unchanged new owner for
ordinary-operation fallback. No unused capacity is initialized or decoded.

RRT adopts this for branch completion (parent update plus child removal) and
wake transitions (current-row validation, timeout/retry, trace and queue edits).
Definition, size and serialization callbacks remain outside sessions; removed
and displaced owners are disposed after the loan ends. Intermediate A→B→C
replacement returns both displaced owners. Cold descriptor retirement does not
materialize application D/E values; warm detached-node destruction still follows
parent publication. Parallel creation stays unchanged because a later serializer
can observe earlier child publications. Persisted carrier fields and root UX
remain unchanged; source policies intentionally change. There is no journal,
across-frame cache or durable ordinary-heap replacement.

| Complete Heavy16 metric | Selected control | Typed rows |
|---|---:|---:|
| Instructions | 745,060,274,341 | 739,107,638,416 |
| Rounds, including maintenance | 123 | 128 |
| Exported heap-page instructions | 49,298,000,000 | 47,030,880,000 |
| Admission latency p50 / p95 / max | 53.4 / 67.2 / 69.6 s | 57.6 / 68.4 / 70.8 s |
| Fleet grown stable capacity | 288,620,544 B | 287,834,112 B |
| Fleet grown heap capacity | 269,484,032 B | 269,484,032 B |
| Physical peer calls | 3,900 | 3,924 |

Exact work matches: 18,000 roots plus 1,200 children, 594,000 visits, 202,800
attempts, 180,000 endpoints, 27,600 dispatches and 360,000 wire items, with no
traps, rejections, reoffers or remaining work. The non-heap remainder falls
3,685,515,925 instructions; it includes unexported stable mapping/dirty charges
and is not pure computation. Maximum whole reactor turn is 505,864,241: this adds
no hard 500M guarantee. Eager live-row decoding and dense structural re-encoding
can cost more on larger tables; useful-byte arithmetic alone predicts no gain.

The matched small screen passes **2,073,294,557 / 13 rounds**, versus
2,119,252,711 / 13 (−2.168602%); its percentage is not transferred to Heavy16.
Canonical build time is 133.33 host seconds; Heavy16 execution is 176.64 host
seconds, distinct from 76.8 seconds of simulated IC time.

Pinned/checksum-fresh native checks pass **146 Store/Stable/Collections
tests/doctests across 22 cohorts**, zero failed or ignored, including four new
session tests. Takt passes 68 tests across five cohorts covering branch order,
capacity, trace, timeout accounting, callback reentry and allocation reclamation.
The unchanged actual-IC lifecycle runner passes all five checks: graph/block
bytes, drained KEEP, fresh work after KEEP, pending-KEEP rejection without state
loss, and the original wait continuing before successful drained KEEP. Its owned
instance 185 is Deleted. No standalone working-set IC endpoint is claimed.

The pinned server is `1fc9e6f5…` on 42653; ordinary features are empty. Candidate
Wasm is `c182f1c846f9c2358d75cdd25b740070ac7cc7d3b7eea8347a232e0a29099876`;
control source/Wasm are `2718742c` / `b230329b…`. Independent source review and
raw audit pass: 49,571 trace rows, all 593 archived inputs and 18 outputs. Source
stayed frozen through build, small, Heavy16, lifecycle and archive verification.
Only report/whitepaper prose changes afterwards.

Evidence under `/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/`:
[full receipt](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/heavy16-receipt.json)
(SHA-256 `c83a6f2ae2d7c9cf40f3dc5172c2f77c9278e24d256c0e17116ed184660662d2`),
[small receipt](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/screen-receipt.json),
[lifecycle proof](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/lifecycle-verification.json),
[SDK log](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/native/sdk-selected.log)
and [Takt log](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/typed-working-set/native/takt.log).
