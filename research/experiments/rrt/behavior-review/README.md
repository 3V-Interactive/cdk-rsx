# Motoko-to-RSX behavior review

This review compares source code, not newly executed tests. The port preserves
the main ownership and delivery architecture, but matching successful benchmark
totals does not establish parity for failure, timeout, upgrade or inspection
paths. No implementation changes were made as part of these reviews.

These are historical source findings. The phase-four runtime adopted in
`e44b8efd` includes the Takt event/definition, timeout, deadline and mailbox
repairs, Reactor owed-output retention, and Rechain fatal-commit, Reader protocol
and archive-maintenance repairs. Their source comparisons and evidence live in
[Takt parity](../takt-source-parity.md),
[owed output](../owed-output-parity.md) and
[Rechain parity](../perf-round1-rechain-parity.md).
The exact combined runtime also passes the unchanged
[sixteen-case Takt IC suite](../qualification/perf-round1-phase4-takt/README.md).
This does not close typed chain construction, custom Reader decoding, or the
rich historical trace/inspection port gaps below. Separate fixes and benchmark
success must not be mistaken for complete API parity.

The later [completed-result ordering fix](../result-retention-parity-2026-10-19.md),
`a7502038`, handles older workflows finishing after newer ones at result capacity.
It matches Motoko's prune-before-insert order and cancels the evicted result's
expiry. Its focused regression covers counters, reopen and bounded reclamation;
the earlier phase-four IC artifacts do not include this change.

Read the detailed reports for exact source locations, triggers and qualifications:

- [Takt, generated workflows and application wiring](takt-and-apps.md)
- [Reactor scheduling, transport and timer execution](reactor.md)
- [Rechain, replay protection, archives and Readers](rechain.md)
- [Independent executor, timer, callback and IC counter review](async-runtime.md)

## Correctness work identified

| Area | Difference to resolve |
| --- | --- |
| Takt definition compatibility | Event delivery can invoke a new same-version graph after recovery marked the saved execution `DefinitionChanged`. |
| Event acceptance | An oversized decoded event blocks the visit but returns successful acceptance, causing the Coordinator to remove its saved delivery. |
| Durable call ownership | A read-only timeout can advance/fail its visit while its Reactor address is unresolved. |
| Deadline ordering | The outer Rust driver consumes queued completions before checking due deadlines; Motoko checks deadlines first. This can change interpretation of late negative replies. |
| Committed notifications | Rust's 1.9 MB saved-body bound can reject an owed reply/publication that Motoko retains for repair. Request admission limits and retention of already owed output are separate policies. |
| Typed chain construction | Rust's open chain markers and per-dispatch reducer/listener arguments do not provide Motoko's single typed binding per chain ID. |
| Archive recovery | One archive's operational error can stop unrelated fleet maintenance; uncertain creation also needs a complete explicit reconciliation path. |
| Reader protocol errors | A wrong-chain archive response can leave another prefix eligible for application, whereas Motoko discards that poll after draining requests. |

The Rechain report additionally identifies conditional API misuse risks around
swallowed post-mutation errors, missing typed decoder customization and finite
representation/configuration differences. It explicitly qualifies the replay
chain-miswiring comparison: metadata-free maintenance legitimately shares replay
machinery. These are not all demonstrated failures in the current examples.

Historical visits, saved old-graph inspection and redacted revision archives
remain incomplete functional ports. They must not be filled with reconstructed
observations or described as qualified by ordinary successful workflow counts.

## Performance mechanisms to measure

Both implementations coalesce a zero-delay wake and use asynchronous/self-call
machinery. Neither intentionally schedules a new timer for every graph node.
The mere existence of a Rust timer self-call does not explain the throughput gap.

The source comparisons identify these concrete cost/order differences:

1. Rust's queued futures first poll after the scheduler loop in the same IC
   message. Encoding, call setup and handler prefixes can therefore consume
   instructions after the scheduler's last soft-budget check. Motoko ordinary
   local `async` introduces a separate message; `async*` does not.
2. Rust can perform up to 32 physical launch steps before rotating a driver;
   Motoko rotates after one launch while still batching synchronous steps.
3. Rust invalidates more driver readiness state and can request an immediate
   wake before determining whether runnable work remains.
4. Rust copies and saves publication payloads per recipient, then clones loaded
   outbound payloads again for wire conversion. Motoko retains shared immutable
   blobs across these structures.

These mechanisms have not been assigned instruction percentages by the code
review. The isolated [instruction profiling experiment](../instruction-profile/takt-store-method.md)
separately measures complete update/timer/callback execution and nested work.
Probe overhead, overlapping inclusive measurements and the unmeasured remainder
must remain visible; cycles are not instruction counts.

The prepared-call-before-local-work correction is already a separate candidate.
Its artifact and immutable baseline are identified in the Takt report. It does
not resolve the other ordering or correctness findings listed here. Keep its
benchmark comparison separate from instrumentation and subsequent fixes.
