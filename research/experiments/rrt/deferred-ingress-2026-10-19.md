# Deferred Fourcans admission

This records the first deferred-admission implementation. Its vector backing
has been replaced by [packed admission pages](packed-admission-pages-2026-10-19.md),
and its update-time cleanup prepass by
[scheduled reclamation](deferred-reclamation-2026-10-19.md). The receipt and FIFO
semantics below remain current; the vector layout and pending measurements are
historical.

This is an intentional admission-semantics change, not batched ingress. Each
`start` call accepts one request, saves one compact record and returns a receipt
ID. Queue acceptance does not promise workflow admission. A shared Reactor
Interactive work driver later starts one request per scheduler step.

`request_status(request: Nat)` returns an optional Pending,
Started { workflow, execution, receivedAt }, or Rejected(Problem). Existing
workflow inspection still accepts actual execution IDs. The shared client must
resolve receipts explicitly. State exposes queuedRequests, which must be zero
before declaring drain; admitted/rejected remain actual workflow-admission
counters. Root end-to-end latency is finishedAt minus receivedAt, including queue
wait, while engine execution.createdAt records the later start.

One module owns one native vector and a persisted FIFO cursor. Each 176-byte
reference-free slot holds caller, three peers, bounded input numbers, absolute
arrival/wake/expiry times and its eventual receipt. Its append index plus one is
the only receipt sequence. There is no second receipt map or per-request module.
One root scope covers workflow creation, receipt publication and cursor advance;
a trap rolls them back together on the IC. Recovery recomputes pending work from
length minus cursor. Queued delay never refreshes request identity or expiry.

The 16,384 receipt slots are fully reserved at installation (2.75 MiB payload,
about 4 MiB buddy backing); at most 4,096 can be pending. Ingress uses a writer
with zero additional reservation, checks finite/physical capacity before push,
and never grows storage, evicts or reuses receipts. Immutable authorization is
cached from installation configuration. NativeVec's reservation documentation is
clarified to match its existing physical-capacity behavior; no collection runtime
changes are included.

Static Store audit predicts an ordinary append dirties the vector directory
length and its selected record in two distinct tracking regions, occasionally
three when the record straddles a 64 KiB boundary. Provider, SDK, stack, runtime
and root-scope work add costs. The former Actor::update reclamation prepass is a
separate coordinated maintenance issue; this change does not remove it or claim
one-page whole ingress. Actual native tracing is required for page/instruction
claims, and matched Heavy16 must retain all 18,000 root admissions and downstream
business work.

Native qualification: pinned/checksum/locked-offline fourcans --lib suite passes
all nine tests. New cases verify no per-request resource creation, receipt IDs,
FIFO, immutable arrival identity/times, successful/rejected receipt persistence,
reopen with pending work, authorization/finite bounds and pending-capacity reuse.
They do not simulate an IC trap after workflow mutation; actual rollback,
startup/upgrade and complete-workload qualification remain separate gates.
Log: rrt/tmp/perf-round9/deferred-ingress/native-tests.log, outside the worktree.
