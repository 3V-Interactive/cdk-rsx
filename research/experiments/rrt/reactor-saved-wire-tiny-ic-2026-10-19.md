# Saved-wire tiny IC screen: held

The candidate is held. The corrected complete IC screen shows small gains for
batched requests and slight singleton regressions, insufficient to justify a
heavy RRT build or this additional serializer/lifetime machinery now. No runtime
was merged. [Native source/evidence](reactor-saved-wire-native-2026-10-19.md) remains
separate: its timing base did not include the later selected descriptor cache.

Control is selected SDK/RRT `7cd645fd` plus the fixture; candidate adds
`e8b70cb4` saved-wire runtime. Corrected fixture commits are `3637509c` control
and `463c2151` candidate; runner `28cf1316`. Both canonical builds have fresh,
identical Candid, 485 unchanged guarded inputs, and both Cargo content flags.
Corrected control/candidate build walls are23.18/23.46s. No heavy target was used.

The existing typed Reactor fixture checks actual wire-decoded body bytes,
producer, caller,28-byte operation ordinal, exact delivery counts, once-only reply
consumption, ACK/callback closure and zero tails. Queueing commits before the first
launch: outgoing=count, active calls=0, receiver deliveries=0, sent batches=0.
The ordinary controller, zero timer, first-poll encoding, limits and budgets are
unchanged. Each complete sequence includes queueing, every preparation/encode,
receive/ACK, optional consume, and8-unit bounded reclaim calls through no pending
retirement. The whole-entry observer includes SDK timer/executor/callback tails.

All64 rows passed in70.22s: four body sizes, counts1/128, Notify/request+reply,
control/candidate and ordinary/observer. Every corresponding final snapshot,
reclaim work sequence, tick count and observer entry count agrees. Primary totals
include queueing. Queue-excluded transport/consume/cleanup totals are separately
labeled in the raw results and comparison. Instruction changes below are
candidate/control−1; cycles are independent ordinary whole-sequence debits.

|Body ×128|Whole Notify instructions|Whole request+reply instructions|Ordinary request+reply cycles|
|---|---:|---:|---:|
|48|+0.293%|−0.445%|−0.238%|
|198|−2.277%|−0.687%|−0.358%|
|304|−2.512%|−0.840%|−0.433%|
|65,537|−2.332%|−2.431%|−0.791%|

Small singleton instructions regress0.21–0.39%;65,537-byte singletons improve
0.58–0.68%. These are deterministic fixture instruction observations, not a
full-workflow throughput claim. The fixture does real payload-pattern validation;
its work is not a replacement for Four or Chat qualification.

For the corrected control198×128 request+reply sequence, queueing costs29.51M
instructions, transport/executor/callback entries191.21M, consume20.63M and
bounded cleanup91.05M (whole332.40M). Those are entry categories, not isolated
causal attribution: preparation and encoding share controller entries with other
transport work. Complete per-stage values for all16 pairs are retained to assess
a body-only inline-storage policy next; no such policy is implemented here.

The first64-row run is **invalid performance evidence**. Its custom candidate
lifecycle adapter decoded the complete encoded batch solely for `SENT_LARGE`
observation, unlike the old control's shallow `Exchange.batch` inspection. It
passed behavior, but its apparent regression cannot assess production encoding.
The corrected fixture sets the same test-only screen flag on the originating
queue and receiving route before response queueing, bypassing only that lifecycle
observation on both adapters. All flag checks remain in measured totals. The
ordinary lifecycle mode defaults false and retains the original fault/large-body
checks. Production encoding, ACK logic, tracing and scheduling are unchanged.
The unchanged host runner was reused, not recompiled, for the corrected run.

[Compact packet](qualification/reactor-saved-wire-tiny-ic-2026-10-19/) contains both
raw matrices compressed, explicit invalidation, commands/manifests, source and
artifact hashes, and all stage comparisons (about67KB). Canonical outputs and
build/fingerprint provenance remain in `rrt/tmp/perf-round3/saved-wire-ic-neutral`;
the invalid run is preserved in `saved-wire-ic`. No further build is authorized
from these results. Source review found no lifetime or budget blocker; final
integration is held on value, with no claim of actual IC KEEP qualification for
this unselected source.
