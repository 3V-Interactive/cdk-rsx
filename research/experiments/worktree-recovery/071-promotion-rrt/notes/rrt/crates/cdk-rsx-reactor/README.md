# cdk-rsx-reactor

Durable ordered Wire transport and one shared scheduler for canister services.
Retained state is owned by `memory::{RuntimeMemory, ReactorMemory}`; transient
services bind those modules and expose read/write views on the caller's scope.
Saved payloads use native retained collections and immutable shared slices.

Delivery retries preserve the original packet, origin and sequence. Response
mailboxes authenticate the original address and attempt. Logical completion does
not end an outstanding physical callback. Controller shutdown and the actor's
full-drain check precede KEEP; SDK cleanup opens a fresh Store frame after a
real callback trap.

The `spec/` protocol models remain useful checks of delivery, ordering,
subscriptions, reservations and scheduling. They do not establish Rust lifetime
or compiled-ABI safety. Native tests and actual IC fixtures cover those separate
boundaries. See [RRT](../../README.md) for build and lifecycle policy.
