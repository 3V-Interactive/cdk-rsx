# Receive and detached publication: independently accepted union

The exact selected union passes source, canonical, complete raw/matched and
actual lifecycle review. Factory `4851c0849387d9cd8a1d151bc5707a93398c2498`
with SDK `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b` saves **576,414,532
instructions (0.700239%) and 1,152,829,064 cycles (0.334716%)** against fresh
control. This is an independently measured full composition, not an addition
of standalone results.

| Complete replicated work, including ordinary maintenance | Fresh control | Selected union | Difference |
| --- | ---: | ---: | ---: |
| Instructions | 82,316,839,464 | 81,740,424,932 | −576,414,532 |
| Included page instructions | 42,200,160,000 | 42,200,160,000 | 0 |
| Charged cycles | 344,419,837,928 | 343,267,008,864 | −1,152,829,064 |
| Installed Wasm bytes | 3,649,180 | 3,659,913 | +10,733 (+0.294121%) |

The installed SHA-256 is
`12f01f912ba783fd001a8644b2d5a657cdf496f911b3d869cd8f24f5cf842e7a`.
Raw compiler Wasm is 3,548,892 bytes, SHA-256
`b10e6927ffa96f8df60f3caf8f63bfaffccba1852d3c7f08d05e2c7d9fcdb395`.

The [raw audit](combined-raw-audit.json) rehashes 1,648 shards, reconciles all
44,252 execution rows, and checks 999 archived source files plus 24 published
outputs. Its finished replicated population contains 25,073 executions with no
errors. The cycle ledger is 30,123,776,000 ingress + 288,845,849,864 execution +
24,263,687,000 request transmission + 33,696,000 reply transmission =
343,267,008,864, with zero residual. Discarded query work is recorded separately
and excluded from replicated totals. Page charges are already included.

The [fresh-control comparison](combined-matched-comparison.json) finds no
captured configuration or work differences. Timer execution saves 546,378,456
non-page instructions and `reactor_receive` saves 30,036,076; global timer,
start, actual timer callback and actual transport callback instruction/page
totals remain exact. Access/dirty-region counts remain exact. The whole cycle
reduction is twice the instruction reduction under captured unchanged pricing.
Against accepted receive, [the union](combined-vs-receive-comparison.json)
saves a further 546,379,656 timer instructions and 1,092,759,312 cycles.

All 18,000 roots and 1,200 children finish: 19,200 workflows, 594,000 steps,
202,800 attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000 frames
and 1,024 verified canonical blocks. Traps, rejected ingress and reoffered
frames remain zero. Peer calls/charged bytes remain 2,428/23,367,143;
self calls/bytes remain 856/42,704; actual reply bytes remain 33,696. Model
time is 29.4 seconds, root p50/p95/max 4.8/12.6/19.8 seconds, and all workflow
and queue summaries match. Fleet grown Wasm/stable capacity remains
269,484,032/0 bytes; this is capacity, not live payload size.

The [source proof](combined-source-review.json) confirms the exact accepted
receive and state-copy union. The [canonical audit](combined-canonical-review.json)
finds only the reviewed nine source paths differ from fresh control. No memory
layout, CoreCall, callback, authorization, admission, ordering, retry or durable
identity change is included. The [compiled proof](combined-static-review.json)
retains zero bulk-copy/fill sites in the hot publication helpers and validated
receive iteration. Ordinary `Call::into_future` retains the original 144-byte
stack reservation, 128-byte Call copy, 160-byte allocation and 136-byte state
copy. No multipart Call symbols remain. Both streaming candidates and direct
fixed-write codegen remain excluded.

Persisted record fields are unchanged, but SDK `SCALAR_OFFSETS` changes the
tooling fingerprint used by compiler-class admission. Control/state-only SDK
`ca57c291` has catalog `5f69e9fc…`; accepted receive/combined SDK `d0e53afc`
has `a38fcd69…`. The [catalog review](combined-catalog-review.json) finds only
the tooling context input changed and proves combined shares accepted receive's
class. The saved old class is rejected; old-class cross-KEEP remains
unqualified. No alias, compatibility waiver or legacy adapter was added. This
prototype uses fresh installs. Local pure-hook diagnostics are not IC KEEP;
same-image final KEEP establishes only the final image's own lifecycle.

The [independent qualification receipt review](final-qualification-review.json)
rehashes all 2,311 materialized source files, four generated host runtime files,
17 fixture files and all 21 callback outputs. It verifies all five actual
Fourcans lifecycle checks on the selected `12f01f91…` Heavy image, including
drained KEEP, history/replay, fresh work and pending-work rejection/resumption.
The separate `b24be8a0…` callback image passes 15 actual checks with expected
Reactor/mapper/handler trap counts 1/1/2. That fixture's explicit exclusions and
separate image identity remain recorded; no fixture performance claim is
transferred to Heavy16. The selected union also passes its own 186-check native
gate. No further qualification is required for this round's selected scope.
