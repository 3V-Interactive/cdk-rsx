# cdk-rsx-reactor

Durable ordered Wire transport and one shared scheduler for canister services.
Nyxus state is owned by `memory::{RuntimeMemory, ReactorMemory}`; transient
services bind those modules and expose read/write views on the caller's scope.
Saved payloads use native retained collections and immutable shared slices.

Reactor owns the orchestration `Error` and `Result` types used by delivery,
scheduling and the libraries built on them. With `tripwire-workload`, its
`tripwire_codec` module supplies bounded value-message encoding/decoding,
canonical scalar frames and principal helpers. That feature is independent of
`tripwire`, which selects Reactor's packed peer transport.

Tripwire ingress places admitted operation, route and body bytes in shared
append-only chunks, leaving room for the owner header within 64 KiB. Queue
entries retain checked byte/text spans; larger frames own a dedicated chunk.
Authentication, descriptor validation and each frame's instruction-budget check
precede its source copies. The packed reader checks row geometry and dynamic
fields before iteration. Duplicate prefixes and unaccepted suffixes copy no
payload bytes. Chunk capacity can include zero-filled unused space, and the last
queued entry, completion or snapshot releases its owner.

Retries reuse each saved frame's payload bytes, origin and sequence. Reactor
assembles each exchange from the eligible queued frames. A partial
acknowledgement removes the accepted prefix, leaving the suffix queued.
Wire exchanges use sparse extension blocks on batches, segments and frames.
Each transport payload case has a stable tag and a bounded body. The records
inside a case, including the origin and response body, carry sparse extensions.
Borrowed reads validate extents and known fields against the shared message
budget before admission. An unknown required case leaves the batch
unacknowledged and eligible for retry. Acknowledgements use stable decision
and rejection tags with sparse prefix records. Turn messages carry their
own extension blocks.
Response mailboxes authenticate the original address and attempt. Logical
completion does not end an outstanding physical callback. Controller shutdown
and the actor's full-drain check precede KEEP. SDK cleanup opens a fresh Store
frame after a real callback trap.

The controller pumps from one-shot SDK timers. The SDK discards a timer
without running it when its message traps, or when its self-call is rejected
for good, as happens to a wake in flight when the canister is stopped. The
controller then forgets that timer and pumps again 60 seconds later. A pump
that keeps trapping therefore runs once a minute, and other wake requests
wait for that retry. A deadline pump that completes sooner cancels it.

## Author bounded replies and events

Install matching `max_batch_bytes` and `max_batch_items` settings across peers
that exchange frames. A single-frame batch accounts for 256 batch bytes, 512
frame bytes, the encoded payload, and the route name for a reply. Use the
smallest configured allowance when defining result limits for a route.

Keep typed results bounded and test their largest valid encoded values.
Use `typed::Endpoint::dispatch_evolving` with `typed::{encode_evolving, decode_evolving}`
to use a route DTO's Wire evolution projection in both directions. Derive
`Wire` on evolving records. Add an optional field with `#[wire(id = N)]` and
keep its ID attached to its original meaning. IC Wire stages present reply
extensions and open case bodies within the route's resource limits.
Preflight variable results before changing business state. If a route allows
an effect to commit without the full result, define a compact typed outcome
that says the result is unavailable and preserves the original effect
identity. Keep `Later` and `Blocked` decisions free of effects. An unexpected
oversized reply traps before enqueue, allowing the IC to roll back the turn.
An oversized publication leaves the recipient bucket intact.

A host can explicitly opt into a narrower reader-upgrade KEEP boundary with
`ReactorView::assert_reader_upgrade_ready` and
`ic::shutdown_for_reader_upgrade`. All business work must be drained separately;
only unblocked inbox frames requiring a newer reader may remain. Outgoing frames,
addresses, watches, subscriptions, publications and physical calls still block
that boundary. Ordinary `assert_drained` and `ic::shutdown` remain strict.

Cold restoration binds the same or a greater installed reader generation, then
calls `ReactorView<Scope>::restore_reader(now)` once before starting the controller.
It schedules newly supported frames using their original deadlines and saves the
advanced reader floor. Repeating restoration adds no readiness entries. Queued
bytes, sequence prefixes and blocked work are unchanged; downgrades reject.
The generation asserts installed capabilities. It never converts a positional
Wire contract or permits decoding a changed schema under an existing route.

The `spec/` protocol models remain useful checks of delivery, ordering,
subscriptions, reservations and scheduling. They do not establish Rust lifetime
or compiled-ABI safety. Native tests and actual IC fixtures cover those separate
boundaries. See [RRT](../../../docs/orchestration.md) for build and lifecycle policy.
