# Chat port notes

The round-one performance candidate combines append's retained/evicted counter
updates with the enclosing delivery/copy counter update. Each accepted message
uses one scoped Counts binding and one get/set pair, instead of two pairs and
four field projections. The snapshot is local to the dispatch-authorized commit;
no validation, persistence layout, retention limit or wire value changes.
Actual IC throughput/latency qualification is pending. Chat disables Rechain
recording in both implementations, so its reducer dispatch throughput is not a
permanent-block throughput measurement.

The next candidate keeps the validated user/channel snapshot in the private
prepared reducer plan, matching the source's captured commit callback. Commit
uses this snapshot in the same synchronous dispatch rather than decoding the
target DCID and looking up the same target again. It changes no retained types
or external contract. All five native Chat tests pass, including a new sender
copy case covering its 300-record eviction, duplicate count and unchanged
destination latency. Actual IC measurement and the original API suite remain
separate gates.

The receipt selector now receives only its target/sender/nonce key. Delivery
handlers can move their fresh Command into the action instead of cloning its
body solely to retain the receipt key for the result lookup. Both local and
Reactor handlers keep the same dispatch/result ordering and return fresh
workflow output. There is no actor, wire, graph or retained-layout change.

The business reducer, selectors and JSON graph follow the current fkinchat
source. The application owns users, channels, per-target receipt indexes and
histories; Rechain alone invokes mutations through its commit authority. Channel
and direct-message windows remain 3,000 and 300 records. Native tests cover
unauthorized calls, exact duplicate/conflicting nonces, complete population
prevalidation and both eviction boundaries.

The unchanged `send.takt.json` is a Cargo build input. Its operations bind scoped
services and return fresh carriers. Takt owns the frozen request bytes, so the
application carrier does not duplicate the source's `prepared` field. A Reactor
reply address still pins the execution until consumed or explicitly resolved.
The remote contract remains `Reconcile`: bounded chat receipts do not imply the
financial participant's 24-hour idempotency guarantee.

Persistent numeric IDs use checked `u128` and sequences/timestamps use `u64`.
The public Candid requests and replies retain Nat/Int fields. Inputs outside the
stored range are rejected; this is an explicit finite-width adaptation, not
lossless storage of arbitrary Motoko Nat/Int. Current source workload populations
and DCID identifiers fit. Error text is bounded to the original workflow error
budget; all built-in reducer diagnostics fit that budget.

One opaque workflow attachment contains its private admission-state module and
its typed engine handle. This lets startup bind the engine and dependencies once
without exposing child state to the actor root. Both attachments remain part of
the complete root signature and ownership graph.

The combined root exposed a compiler evaluation-budget issue after generic
memory derives were implemented. Its finite SHA-256 graph is larger than the
individual library fixtures. See [SDK notes](notes-sdk.md) for the bounded
compile-time solution; the application adds no lint escape or runtime registry.

The first canonical Rust artifact passed fourteen of the fifteen original IC
API checks, plus the complete matched 100,000-user workload. The remaining API
check found two Rechain settings wire names that differed from the source;
mainline fixes those names, with fresh-artifact qualification still required.
See the [matched results](rsx-motoko-comparison-2026-10-18.md) and separate
[placement comparison](rsx-placement-comparison-2026-10-18.md). Missing Rust
RTS/GC counters remain unavailable, not fabricated.

An additional source review found that the custom `workflow_status` endpoint
read a raw engine snapshot, bypassing the source's query-time retention check.
It now passes the current IC time to the engine's expiry-aware `status` method.
The regression case checks sender/owner access, outsider rejection, the exact
expiry boundary and a result that is still physically stored because cleanup
has not run. All four native chat tests passed, including this regression; the
changed endpoint still needs actual IC qualification. This correction is absent from both
frozen placement artifacts and cannot explain their performance difference.

The native-retained conversion now passes all four chat tests again. Users and
channels use native Maps; membership keys use an explicit principal slot, message
bodies use native Bytes, and counters use native Cells. User slots hold optional
history handles inline, so registering a user does not allocate a Cell or empty
history resources for that user. Native collections retain nested attachments
through the same module/root ownership graph. The `retained` placement feature
was removed. This is native behavior-test evidence; fresh canonical Wasm,
source API checks and workload measurements are still required.
