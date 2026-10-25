# IC review: heartbeat-driven Reactor experiment

Independent review of this isolated experiment; production selection and actual
heartbeat trap/KEEP qualification are outside its scope. The control is ordinary
timer-backed Wasm `325e1dba…4b16d4` at a
1.5B Reactor instruction threshold on server `1fc9e6f5…fa45c`. The local IC
checkout is `ee8086a9` plus the experimental tracer; correspondence to that
user-built binary was not reproduced by building IC.

## Scheduling and limits

- `rs/execution_environment/src/scheduler.rs:347–402,498–506` considers
  heartbeat/global-timer tasks once, at the first inner iteration of a round.
  The canister must be running, able to prepay execution and not already have
  a paused/long execution or install. Subnet cooldown can skip execution.
- `scheduler.rs:1990–2088` rotates the next choice among Message, Heartbeat
  and GlobalTimer. Pending input can select a message-only round. If both a
  heartbeat and expired global timer are eligible, both can be enqueued, in
  the selected order. Heartbeat is neither a fixed one-second interval nor
  a guarantee of one invocation on every busy round.
- Remaining heartbeat/global-timer tasks are removed at round end and
  reconsidered next round (`scheduler.rs:629–640`). There is no queue of missed
  heartbeat ticks. A paused heartbeat continues as the existing execution;
  a new heartbeat is not added alongside it.
- The application configuration remains 2B instructions per DTS slice, 40B
  per message and 4B per scheduler thread-round. `execution/call_or_task.rs:171–204`
  executes heartbeat through the same `execute_dts` path as updates and timers.
  The proposed 1.5B Counter0 cutoff is cooperative: a step or executor teardown
  can overshoot. It is not a hard IC limit, a byte cap or a fresh allowance per
  driver. Metering failure still applies at the finite IC message allowance.
- DTS resumes the same sandbox instance and page tracker. It does not reset
  the accessed/dirty union or commit each slice. New heartbeat invocations and
  asynchronous response callbacks are separate execution unions.

## Calls, wrappers and recovery

`ApiType::system_task` sets the caller to IC_00. There are no request arguments
or synchronous reply target. `system_api.rs:3030,3221` explicitly permits
`call_new` and `call_perform` for SystemTask: a heartbeat can launch ordinary
outbound calls, whose replies/rejects execute separately. It must invoke the
internal Reactor operation rather than the self-caller-guarded public endpoint.

The existing `#[cdk_rsx::heartbeat]` synchronous wrapper skips Wire argument and
reply codecs and enters the replicated executor context. Migratory tasks can
poll when that context exits. Existing TransportDriver already uses
`spawn_migratory`; retain its ExchangeGuard, exact packet/ACK limits and permit
lifetime. A heartbeat is not a background thread, and migratory-task trap and
cross-call lifetime constraints remain unchanged. No Store loan may cross await.

A synchronous heartbeat turn can rely on IC rollback: a trap restores the
previous scheduler/Store state, including an entry-false pumping flag. A later
eligible heartbeat can retry. Do not carry a stale timer-continuation flag into
the new path. A timer-future generation guard is unnecessary when that future
does not exist; asynchronous outgoing-call recovery remains necessary.

## Coherent implementation review

The selected experiment removes the controller timer/generation/backoff future,
self-call pump and `reactor_turn` endpoint. A synchronous heartbeat checks one
cached immediate/deadline plan, runs the unchanged scheduler once, then publishes
its next plan. Notifications mark that plan pending. The coherent isolated diff
has no IC API or rollback blocker: notifications preserve the cold deadline,
and the next plan is published before executor-exit polling can notify again.
The reentrant guard preserves an outer scheduler turn's pending plan. Receive
and the complete TransportDriver/ExchangeGuard block are byte-identical to the
base; no controller timer/reset/self-call pump remains.

One necessary accounting detail: scheduler `stats().ready` sums queued driver
backlog, not dirty notifications awaiting refresh. The cached pending heartbeat
participates in Fourcans' controller-busy completion test through
`heartbeat_pending || pumping`. Reporting removed timer/continuation flags as
false is correct; they alone would not establish that this producer is idle.

The source is frozen at `d52a47897b58b1b2f4145ee74cdf679e31737c27`.
The native receipt reports 42 unit, one composition and two documentation tests
passing in 43.84 seconds, with 474 inputs unchanged. Removing an unused workspace
timer alias afterward changed no Rust source/lock; four full locked/offline
SDK/RRT metadata stages passed. Independent checks matched the test-log hash,
before/after manifests and all 474 final source hashes to the frozen Git
objects; the sole post-test delta is that unused alias. The reviewed `ic.rs` SHA-256 is
`b402acd12c028c22797676ebd66a8e6cddace218e8bdb0c3f448f21c05cbd700`.
The fresh 143.56-second canonical build passed. All 694 archived contents match
the frozen Git/input hashes and unchanged after-build manifest; 23 packaging
records match disk. The exact five changed paths match the declared source
delta, and the reused typed host verifier's hash matches its qualification.
Candidate Wasm SHA-256 is
`e18ec43f207b6199d901a330c1a89ad1098dacf880a29121c2ef2a878c018555`.
Independent export inspection confirms heartbeat present and `reactor_turn`
absent. The unrelated SDK/application global-timer export remains present.
The [independent actual review](independent-review.json) passes for this isolated
experiment. It checks all sixteen gzip/raw hashes, ordered/bounded page sets,
dirty-subset-accessed and `80,000 × (A + D)`, primary prefixes, exact workload,
certified tips and queue/permit/retirement closure. Launch settings differ only
in the expected artifact and output directory; both explicitly use 1.5B.
Intervening host edits only add budget aliases/defaults, leaving numeric 1.5B
unchanged. The process exited zero with unchanged guarded inputs.

| Complete Heavy16 | Timer control | Heartbeat |
|---|---:|---:|
| Instructions | 373,417,518,523 | 370,417,052,674 |
| Included heap-page component | 55,584,320,000 | 53,075,200,000 |
| Cycles, primary plus maintenance | 919,446,112,728 | 908,317,234,699 |
| Primary + maintenance rounds | 65 + 0 | 68 + 1 |
| Peer calls | 1,708 | 1,933 |
| Root p50 / p95 / max, seconds | 12 / 22.8 / 32.4 | 16.8 / 24.6 / 34.8 |

Instructions improve 0.804%, heap-page charges 4.514%, and cycles 1.210%, while
complete rounds and root latency worsen. The candidate's 22,331 replicated
entries comprise 18,000 ingress, 1,933 receive, 1,933 reply-callback and 465
heartbeat executions. All count, including sixteen entries in the final normal
maintenance round. There are no old `reactor_turn` entries. All 19,200 root/child
workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint messages, 27,600
blocks and 360,000 frames complete, with 1,024 sample checks and all tips 1,724.
All sixteen retirement flags are false before and after maintenance. Each of
the 18,000 appends still accesses and dirties one mapped PageLog payload page.
The maximum heartbeat is 1,512,767,509 instructions, illustrating the soft cutoff.
These are combined scheduling/code-layout effects, not a CPU-only saving.

The separate fresh one-canister/no-peer control probe remained at zero turns
after five 600 ms ticks, with cached reclamation and an immediate wake pending
(`idle-control-r2/before.json`). This is an observation, not a proven startup
bug or an idle-cost baseline. The subsequent ordinary untimed update activates
the normal replicated executor context before an explicitly warmed idle
comparison; retain both states and do not attribute the difference to heartbeat
alone.
The resulting [warmed control](idle-control-warm/result.json) reports no work or
Store debt and zero replicated entries/instructions/cycles over ten 600 ms
rounds. This is one empty canister, not a populated Heavy16 operation.
The [matched heartbeat idle run](idle-heartbeat-warm/result.json), using the same
script/source hash and warmup, records ten heartbeats: 4,810,790 instructions,
including 4,800,000 heap-page instructions, and 59,621,580 cycles. Its mean is
481,079 instructions and three accessed plus three dirty regions per heartbeat.
Raw/index hashes and before/after state equality match independently. The
heartbeat's recurring idle cost is therefore a measured tradeoff, not hidden
behind the Heavy16 total. No actual heartbeat fault-injection or KEEP test was
run; IC rollback reasoning and focused native tests must not be relabeled as
those lifecycle guarantees.
