# HRRT start, reply and receive profile — 2026-10-19

The selected HRRT runtime spends most start cost on public Candid decoding,
most reply-callback cost on outgoing frame removal/destruction, and most receive
cost on Wire decoding. Tiny ACKs are not the expensive callback payload.

Diagnostic `12ce3a98466a14a4e63c289574a9ea219aa2391f` starts at main `2843c959`;
its uninstrumented HRRT source equals selected `e32d5e29` (`bb261ec5` artifact).
It excludes the unselected inline-priority change. It enables only
`codec-locality,admission-profile`, not the global instruction profiler. Fresh
native DID and plain heap Wasm built in 47.57 s, with all 275 source records
unchanged. The focused nested/exclusive/query-exclusion test passed. The IC
reviewer found no source blocker before execution. The fixed probes never retain
a borrow into application code or a guard across an async suspension; Executor
spans deliberately enclose synchronous future polling and destruction.

The unchanged heavy16 settings ran on fresh ordinary/outer PIC instances:
18,000 roots plus 1,200 children, 594,000 completed steps, 202,800 attempts,
180,000 endpoint deliveries, 27,600 blocks, 360,000 frames and 1,024 sampled
canonical checks. All sixteen final certified tips are 1724; normal maintenance
tail is zero. Ordinary/observer round series and final per-canister state agree
exactly, and both processes exited successfully with unchanged source guards.

Whole observer cost is **186,810,056,059 instructions**, versus reused selected
185,574,923,298: **+0.66557% diagnostic perturbation**. Completion remains
54 rounds / 32.4 s. Ordinary cycles are 556,938,276,948 versus 554,473,040,958.
These are observations of a diagnostic binary, not an optimization result or a
constant overhead to subtract from individual spans.

## Start: 18,000 entries, 78.272 billion whole instructions

The original six disjoint checkpoints include all start calls:

| Phase | Billion instructions | Share of whole start |
|---|---:|---:|
| Candid decode and raw argument drop | 35.715 | 45.63% |
| Application body and inline work | 24.708 | 31.57% |
| Prefix through executor setup | 8.656 | 11.06% |
| Reply encoding and result drop | 5.710 | 7.29% |
| Argument copy | 3.445 | 4.40% |
| Executor teardown | 0.022 | 0.03% |

Checkpoint sum is 78,255,914,685; whole-observer residual is 15,875,936,
including final recording. Nested body scopes find record construction 5.741 B,
initial node/execution publication 7.919 B, inline execution 8.772 B and
flush/wakeup 2.185 B. Inline includes 6.706 B of interpreter process calls, so
those rows must not be summed again. Public inputs total 2,427,952 bytes
(134.9 B/start); public replies total 1,560,448 bytes (86.7 B/start).

## Reply callback: 2,293 entries, 29.489 billion whole instructions

Replies total **36,544 bytes: 15.94 bytes per ACK**. They acknowledge 360,000
frames. There are no reject or cleanup callbacks in this run.

| Exclusive scope | Billion instructions | Share of whole callback |
|---|---:|---:|
| Final exchange/frame ownership drop | 11.906 | 40.38% |
| Outgoing queue prefix removal | 11.150 | 37.81% |
| Remaining executor/resumed-future work | 2.687 | 9.11% |
| Remaining exchange finish, permit and wakeup | 1.909 | 6.47% |
| Response copy and call-state completion | 1.031 | 3.50% |
| ACK Wire decode | 0.371 | 1.26% |
| Unattributed inside sample | 0.369 | 1.25% |
| Final SDK call-state drop | 0.064 | 0.22% |

Exclusive scopes sum to sampled 29,486,401,493; outer residual is 2,380,134.
The inclusive Executor parent is 28.023 B and includes ACK decode, finish and
exchange destruction; it is not an additional cost.

Selected `hrrt-reactor/src/transport.rs:1297` clones each queued frame Rc into the
exchange batch. `finish_exchange` at 1376–1402 removes acknowledged queue refs
while the exchange still owns its batch. `ic.rs:318–322` then drops that batch.
Thus queue removal and final frame destruction are different measured
boundaries. Those spans include memory-tracking charges at the accesses that
trigger them, not just executed destructor instructions. No address-level or
allocator-only cause is established by this profile.

## Receive: 2,293 batches, 28.636 billion whole instructions

Inputs total 27,482,270 bytes: **11,985 B/batch**, carrying **157 frames/batch**
on average. A physical receive is not one tiny application message.

| Exclusive scope | Billion instructions | Share of whole receive |
|---|---:|---:|
| Wire decode | 17.131 | 59.82% |
| Shared-frame creation and inbound map insertion | 7.068 | 24.68% |
| Other validation and receive bookkeeping | 1.680 | 5.87% |
| Unattributed inside sample | 1.295 | 4.52% |
| Argument copy | 0.877 | 3.06% |
| Per-frame receive readiness indexing | 0.565 | 1.97% |
| ACK encode, reply, raw drop and executor teardown | 0.017 | 0.06% |

Exclusive scopes sum to sampled 28,634,379,649; outer residual is 1,290,959.
Wire decode includes the library's complete decode contract, allocations and
tracking costs. Frame insertion includes current Vec/String→Rc conversions.
Handlers remain deferred; there were **zero WorkflowProcess or WorkflowCommand
calls in receive or outgoing-reply entries**.

## Workflow placement and next experiment

`Definition::step` executed 53,412 times in start and 540,588 in synchronous timer
turns: exactly 594,000 calls. Complete interpreter process calls are 53,412 and
736,188, including consume/wait/join processing. `WorkflowCommand` covers only
`Definition::step`, not every semantic workflow/reducer operation. TimerTurn is a
partial controller interval, not the whole timer executor entry. Entry labels
therefore cannot be treated as exclusive kinds of business work.

The first bounded optimization candidate is to retain only each encoded segment's
priority and final sequence across await, rather than the entire temporary Rc
frame forest. Encode at the existing point, then release the snapshot before
await; keep exact packet bytes, queued retry state, ACK bounds, permit lifetime
and disposal. This removes extra alias/vector work but also changes where final
cleanup is charged, so selection must use unprofiled complete heavy16 plus normal
tail. Direct shared decoding is a separate possible experiment; its borrowed-byte
visitors and decode allocation limits require source review first.

[Compact comparison and exact artifact/raw/source receipt pins](qualification/hrrt-entry-profile-heavy16-2026-10-19/comparison.json)
retain the complete scope/count arithmetic. Raw files remain in
`rrt/tmp/perf-round8/hrrt-entry-profile-tail-full-{ordinary,observer}-16`; this
report does not duplicate a large evidence packet. Independent complete-run
accounting **PASS** is pinned in `independent-heavy16-review.json`
(SHA-256 `9825013c54545647a2c4123c41558dc579cc0e665c19b0eb2dd74ff33329be64`),
including 275 Git/current/build inputs, original-body observer proof, callback
closure, every exclusive sum, all six checkpoints and full work/certification.
No diagnostic probes are selected for ordinary production use.
