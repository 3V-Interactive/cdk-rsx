# Candidate: publish already-known transport readiness

This is a follow-up to the native high-load Chat run. The candidate exists only
in an isolated temporary workspace; it is not a production change or attribution
of the unfinished benchmark result. Do not change the frozen
baseline artifact while collecting that run.

Current `Runtime::changed()` in Reactor marks all three transport leases dirty:
Receive, Send and Publish. Their driver type admits Control priority. The shared
scheduler's inline path correctly yields when an unresolved dirty driver could
outrank the current Interactive work; it cannot open an arbitrary driver's new
root scope from inside an existing scope.

The transport is a narrower case. Its `incoming_readiness`, `outgoing_readiness`
and `publication_readiness` inspect only maintained transient indexes and shared
callback capacity. They do not open a root scope or traverse persistent records.
`Lease::publish` already accepts a known Readiness and updates the queue/deadline
indexes. Consequently a future change can test precise publication of these
known states at mutation boundaries, or invalidate only affected leases, instead
of declaring all three potentially-Control states unknown after every mutation.

Keep the causal distinctions explicit: enqueue affects Send; storing/processing
an incoming entry affects Receive and may separately queue a reply; a committed
publication affects Publish; fanout affects Publish and Send. Permit release must
still refresh capacity-sensitive Send work. Most boundaries already receive `now`;
`publish` has no deadline and can publish only its own readiness without inventing
a clock. Do not call arbitrary driver readiness from inside the Store scope.

Qualification needs a native fairness test where Interactive transport changes
allow same-priority inline work, genuine queued Control/publication work still
preempts it, and a due Control deadline is never skipped. Match the source's
preference and turn budget, preserve one physical permit per live exchange, then
repeat exact complete-workload high-load measurements. Collect engine ready versus
pending counts, scheduler steps/turns/instruction yields, incoming/outgoing and
completion counts, and physical callback units before attributing a throughput
change. A falling transport backlog alone does not distinguish starvation from
expensive persisted workflow work that uses the entire message budget.

## What the high-load counters actually mean

`Scheduler::stats().ready` sums each queued driver's published `backlog`; Takt
publishes pending executions there. It is not the number of scheduler tickets.
The current Chat registers five drivers per canister. Dirty notifications coalesce
per driver, and stale ready tickets compact beyond twice the driver count plus
eight. No scheduler-wide execution scan was found in this path. The reported
271,404 backlog therefore does not establish an enormous scheduler queue.

The engine ordering needs separate attention. Source Motoko `Engine.prepareStep`
services due wakeups, external replies and runnable calls before local ready work.
The current Rust `run_one` pops local ready work before looking at native and
coordinated launch queues. Sustained admission can keep that local queue nonempty
and postpone calls. The Takt lane owns the source-derived ordering regression;
this transport experiment does not stand in for fixing or measuring it.

The isolated candidate is in `rrt/tmp/transport-readiness-experiment`, outside all
canonical build inputs. Its tests register real transport runtime indexes against
a scheduler and deliberately reject driver callbacks inside an application
scope. The frozen implementation fails the ordinary Interactive enqueue case and
the not-yet-due Control retry case by running zero inline steps; genuine Control
publication correctly preempts. The corrected baseline log is `baseline-final.log`;
earlier drafts of the deadline fixture used a deliberately unsupported Control
notification shape and are not evidence for the candidate.

The candidate passed all 21 existing Reactor native tests, the three new scoped
fairness cases and the opaque native-parent lifecycle test (25 total). It retains
Control preemption and callback-capacity invalidation. This is a qualified native
behavioral experiment. Its corrected actual Wasm lifecycle subsequently passed;
matched throughput remains unmeasured for this candidate. `candidate.patch` and `PUBLISH.md` record the
implementation and the remaining merge gates in its temporary workspace.

## Actual IC qualification of the isolated candidate

The first review caught an import accidentally added inside the Wasm-only
consumer macro. The staging script now adds that import only at library scope.
Both corrected reactor-probe revisions passed the canonical wasm64 build and
Candid validation, then the unchanged four-peer/three-subnet PocketIC suite.
This illustrates why native tests alone do not qualify generated Wasm wrappers.

The candidate preserves callback isolation with two physical permits held by the
independent sibling, full-size and 1,024-frame batches, blocked/newer-reader KEEP,
failed-contact retry and separately a truly never-sent outbox through KEEP. All
peers finish with zero incoming/outgoing/physical backlog. Each Wasm is 2,049,407
bytes. The source snapshot remained unchanged across both builds and the IC run.
See [IC results](qualification/reactor-readiness-ic.json),
[build/source receipt](qualification/reactor-readiness-build.json), and
[native tests](qualification/reactor-readiness-native.log.gz). The original frozen
benchmark artifacts are untouched. This proves lifecycle correctness for this
candidate; it does not quantify the throughput benefit or replace the separate
Takt launch-order investigation.
