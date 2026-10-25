# cdk-rsx-rrts-reactor

Durable ordered Wire transport and one shared scheduler for canister services.
Stable state is owned by `memory::{RuntimeMemory, ReactorMemory}`; transient
services bind those modules and expose read/write views on the caller's scope.
Saved queues, indexes and scalar records live in the stable arena. Immutable
payloads, routes and origins use explicit reference-counted stable handles.
Temporary decoded rows do not add durable ownership; additional saved edges
require `share`, and displaced owners are retired explicitly.

Outgoing packets are encoded within the producing Store frame before a future
is spawned. `Exchange::to_batch` provides an owned receive DTO for native hosts
and fixtures under that same producer frame. The asynchronous send carries owned
packet bytes, and callbacks reacquire a fresh frame.

Delivery retries preserve the original packet, origin and sequence. Response
mailboxes authenticate the original address and attempt. Logical completion does
not end an outstanding physical callback. Controller shutdown and the actor's
full-drain check precede KEEP; SDK cleanup opens a fresh Store frame after a
real callback trap.

The `spec/` protocol models remain useful checks of delivery, ordering,
subscriptions, reservations and scheduling. They do not establish Rust lifetime
or compiled-ABI safety. Native tests and actual IC fixtures cover those separate
boundaries. See [RRT](../../README.md) for build and lifecycle policy.
