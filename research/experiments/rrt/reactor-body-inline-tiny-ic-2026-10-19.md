# Body-only inline bytes: complete-entry IC screen

The matched tiny IC screen passes all 80 rows. Body256 plus private record indexes
has a substantial size-dependent tradeoff: batches of 128 with 48/198-byte bodies
save 70–73% of complete-entry instructions, while 32-byte batches regress 10–13%
and 304-byte batches about 5%. This qualifies a real workload short screen, not
universal adoption. No full RRT throughput result is established here.

Control runtime is exact selected `8b239b71`. Candidate runtime is only
`7e7f9601` + `584133b4` + `44babe7b`, described in the
[native geometry report](reactor-body-inline-native-2026-10-19.md). It includes no
held saved-wire, compact-value, writer or other unselected SDK runtime. The same
typed fixture is used in both variants, with a single added 32-byte case. Frozen
source commits are control `7d735256` and candidate `cd1a11af`; the fixture file
is byte-identical between them. The body policy changes the checked private
saved contract, while ordinary Candid and logical keys remain unchanged.

Two fresh canisters on two application subnets run Notify and request/reply,
body sizes 32/48/198/304/65,537, and counts 1/128, in alternating variant order.
Every row includes the queue ingress, preparation and existing deferred encode,
receive/ACK, consumption, and bounded cleanup. Queue ownership commits before
the first launch. The fixture validates every body byte, producer and operation
ordinal, consumes each result once, and verifies zero delivery traps, pending
work, active physical calls and callback units. Cleanup retains its budget of
8 units per call. Fewer objects legitimately require fewer cleanup calls; their
full costs remain included in both totals.

Settings are unchanged: instruction budget 1 billion, callbacks 40 with 4
reserved, batch maximum 1,024 items and 1.9 MB, retry 1–60 seconds, timeout
10 seconds. No timer, scheduler core, round, wire or retry policy was changed.
The whole-entry observer preserves original function bodies and includes every
returning update, global timer, timer executor and SDK callback in its sum.

Changes below are candidate/control − 1. Negative is cheaper. N means Notify;
R means request/reply. Ordinary cycle costs use ordinary artifacts; instruction
costs use the separate whole-entry observer artifacts.

|Bytes|Singleton instructions N / R|128 instructions N / R|128 ordinary cycles N / R|
|---|---:|---:|---:|
|32|+4.63% / +0.75%|+12.51% / +10.40%|+4.49% / +4.99%|
|48|−3.86% / −3.90%|−72.69% / −72.21%|−70.87% / −70.25%|
|198|−3.86% / −4.67%|−71.24% / −70.17%|−68.09% / −67.07%|
|304|+2.37% / +2.27%|+4.72% / +5.26%|+2.30% / +2.71%|
|65,537|+1.82% / +0.59%|+0.18% / +0.29%|+0.06% / +0.09%|

Ordinary completion ticks match in every pair. At 128 items they remain 3 for
Notify and 6 for small request/reply; the large-body cases remain 11/16 ticks.
There is no measured latency or throughput gain in this tiny fixture. Singleton
198-byte request/reply ordinary cycles regress 2.79% despite the observer's
instruction saving, so observer and ordinary costs must remain distinct.

For 198-byte request/reply ×128, the instruction categories are:

|Complete entry category|Control|Candidate|
|---|---:|---:|
|Queue|29,512,554|12,852,095|
|Transport, executor and callbacks|191,208,978|78,376,581|
|Consume|20,625,456|6,524,904|
|Explicit bounded cleanup|91,050,168|1,392,721|
|Whole|332,397,156|99,146,301|

Explicit remaining cleanup falls from 496 units in 62 calls to zero units in
2 calls for that row. This is not a claim that all cleanup is in the last
category: ordinary Store finalization/reclamation also runs inside earlier
entries. These are entry categories, not exclusive causal attribution. In
particular, the large tiny-case percentage must not be extrapolated to the full
workflow/reducer/block pipeline or its different batching and cleanup frequency.

The first run saved 40 ordinary rows and one observer row, then failed a host
assertion that incorrectly equated global timers with timer-scope replies. A
cancelled/stale task may cause a global timer to fire without an executor
self-call. The corrected invariant pairs timer-scope replies with actual timer
executor entries, matching the qualified full RRT observer. The discriminator
row has 4 global timers, 3 executors and 3 scope replies; all four global timer
entries remain included in its total. The corrected replay uses the same four
artifacts, with no added ticks, queries or canister changes. The failed run is
preserved and is not final performance evidence.

Canonical build walls were 36.75 seconds control and 35.47 seconds candidate,
with fresh matching interfaces and all 486/487 source guards unchanged. The
corrected matrix took 57.94 seconds wall. Independent source and IC audits pass,
including all 12 canonical hashes, the four artifacts, complete per-canister
counter deltas, actual executor/callback closure, exact host assertions and the
cleanup bound. These are single-trial mechanism measurements. Changed-layout
rejection, same-layout KEEP, rollback and full application qualification remain
separate gates if this representation is selected.

[Compact raw rows, source pins, frozen runner and independent audits](qualification/reactor-body-inline-tiny-ic-2026-10-19/)
are sufficient to reproduce the screen without installing a new Cargo target or
held API on main. Full artifacts and native build caches are kept separately in
`rrt/tmp/perf-round3/body-inline-ic`; source guards pin the exact committed inputs.
