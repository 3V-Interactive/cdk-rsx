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
precede its source copies. Duplicate prefixes and unaccepted suffixes copy no
payload bytes. Chunk capacity can include zero-filled unused space, and the last
queued entry, completion or snapshot releases its owner.

Delivery retries preserve the original packet, origin and sequence. Response
mailboxes authenticate the original address and attempt. Logical completion does
not end an outstanding physical callback. Controller shutdown and the actor's
full-drain check precede KEEP; SDK cleanup opens a fresh Store frame after a
real callback trap.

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
boundaries. See [RRT](../../../../docs/orchestration.md) for build and lifecycle policy.
