# Request order and sibling callbacks

The sender timed out, resent an immutable frame and reached the peer.
Could the earlier request **start** at the peer after that retry? For the
same pair of ordinary canisters, no. The first request could still have
committed an effect, or its later callbacks could run after the retry.

## What changed in the model

Before the change, TLC found `Perform → Unknown → Perform → Receive`.
The new request had reached the peer with `call.late = TRUE`, so
`LateReceive` could still deliver an older copy. This was an intentional
overapproximation for one immutable frame. It matters when a reader
interprets the trace as a possible IC schedule.

[ICCall](../../../../verification/proofs/async-delivery/ICCall.tla) now clears
that possibility at receipt of the newer request. In
[AsyncDelivery](../../../../verification/proofs/async-delivery/AsyncDelivery.tla),
`NeverRetryRace` reaches the overlap and checks both successors. The older
copy can arrive first even after retransmission. Otherwise, when the newer
request arrives first, the earlier copy has been dropped. The `Overtake`
control restores the old behavior and violates `RequestOrder`.

The pinned TLC 1.7.4 runner passed 21 delivery cases, including the progress
check and its counterexample without ACK fairness. [Induction](../../../../verification/docs/workstreams/delivery-induction.md)
passed all 13 cases and checked closure over 576 invariant states, including
346 reachable Order states. One bit still coalesces delayed copies. These
results concern a fixed pair, one immutable frame and a single outstanding
callback. They do not prove replica conformance or bound completion time.

## When siblings share a call context

The separate [ContextDesk](../../../../verification/targets/ic/examples/ContextDesk.tla)
accepts one of six attached units and dispatches two children. One child
can trigger a third call. In `NeverTrapThenReply`, callback 1 stages a
reply and traps. Cleanup records its own write. Callback 2 then accepts
one unit and answers. The caller receives the remaining four units. In
`NeverLateWrite`, a sibling commits a write after the caller has already
received the answer. A reply is insufficient evidence that the peer
has finished its work.

[ICContext](../../../../verification/targets/ic/ICContext.tla) keeps
the answer, pending callback IDs and incoming cycle attachment separate.
The model checked 372 states, seven witnesses and six deliberate faults.
The example assumes a guaranteed incoming call, funded execution and
cycle acceptance before proposing an answer. It omits uninstallation,
fees, attachment to child calls and code changes during suspension.

## Evidence and scope

I reviewed harness `4507930a31708f4de112f539515fdf4767fbe6fe`, SDK tree
`1351abe556bfe30ca145ee5e75cd83a966dfddcd` and the local IC tree at base
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Paths and lines below refer to
that working copy. The queue and call-context files matched the base.
The stream handler and response executor included local instrumentation.
This was a source review without a replica build.

- [Property 3](https://docs.internetcomputer.org/references/message-execution-properties/#property-3)
  orders delivered requests by sender and receiver. In the
  [pinned abstract behavior](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1426-L1444)
  the queue key omits the deadline. The rule also applies across different
  wait modes. Lines 1093–1117 and 1307–1308 require the head of the queue.
  Expiry leaves a message in place (1557–1581). It can subsequently be
  dropped (4250–4264). Callback execution is unordered (4205–4215).
- Under `rs/replicated_state/src/canister_state/`, `queues.rs` lines
  1097–1116 and 748–825 select the peer queue for both wait modes.
  `queues/queue.rs` lines 134–138 and 204–205 append at the back and take
  from the front. `queues.rs` lines 388–415 and 914–943 skip stale entries
  and rotate senders. `rs/messaging/src/routing/stream_handler.rs` lines
  670–691 check successive stream indices and 938–944 reject requests
  from a migrating sender on the wrong subnet.
- `rs/execution_environment/src/execution/response.rs` lines 519–598 and
  616–697 separate application of callback and cleanup writes. A successful
  cleanup can commit while the executor still returns the callback error.
  Lines 1339–1360 cover a response consumed without running Wasm. The
  [System API](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L571-L587)
  invokes a registered cleanup when a callback executes and traps.
- `rs/replicated_state/src/canister_state/system_state/call_context_manager.rs`
  lines 122–129 and 525–589 distinguish an unanswered context with siblings,
  an early response with siblings and a final unanswered failure. A first callback
  trap need not reject the original call. A sibling can still answer it.
  An earlier committed response survives a later callback trap. The
  [single callback example](../../../../verification/proofs/ic-protocol/CallTurns.tla)
  assumes no such sibling.
- `rs/embedders/src/wasmtime_embedder/system_api.rs` lines 2823–2839 and
  2890–2923 refuse a second reply or reject. In
  `rs/execution_environment/src/execution/common.rs` lines 102–136, an
  already answered or still pending context sends nothing. A silent
  final return and a final failure both produce a reject with the unused
  attachment. Compare [call starvation](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1626-L1657).
