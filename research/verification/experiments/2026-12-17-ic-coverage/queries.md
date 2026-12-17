# A replicated query can receive cycles without saving a receipt

A canister pays for an ordinary query. The peer accepts four billion
cycles, writes a receipt in memory and rejects the request. The caller
gets back six of the original ten billion. The receipt is gone. An
application that needs a durable receipt should use an update and keep
acceptance and recording together in one successful execution.

## What was checked

The starting harness was `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. Replica paths below
are relative to `/srv/shared/ic/rs` at base
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The working copy includes
instrumentation in the embedder, call executor and query handler. The
tested PocketIC executable has a separate identity.

The [mode table and API permissions](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L197-L306)
allow replicated query methods to accept attached cycles. In
[query_as_update](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1505-L1518)
the system preserves the old Wasm image. A successful replicated query
also requires a [version increment](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L536-L544).
The [abstract transition](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1348-L1351)
leaves the counter unchanged here. The model follows the System API
guarantee, which agrees with both local observations and replica source.
A version change alone cannot identify a particular business write.

- In `embedders/src/wasmtime_embedder/system_api.rs` lines 1669–1693
  and 1783–1816, normal return keeps the cycle change and marks the
  version for increment. A trap discards the acceptance. The sibling
  file `system_api/sandbox_safe_system_state.rs` lines 656–657 applies
  the version change. In `execution_environment/src/execution/call_or_task.rs`
  lines 476–483, 714–740 and 772–793 reject replicated composite queries,
  apply system changes and return the remaining attachment.
- [Deadline prose](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L443-L447)
  gives all queries a zero deadline. In the reviewed implementation
  `system_api.rs` lines 4239–4258 and `sandbox_safe_system_state.rs`
  lines 909, 956 and 1051–1053 propagate the call context deadline
  to a replicated query. The installed peer saw a future deadline for
  the 60-second bounded call and zero for the guaranteed calls. Both
  profiles are represented. Check transaction expiry in the business
  request independently of this transport deadline.
- For a user query, `execution_environment/src/query_handler.rs` lines
  233–253, 294–331 and 434–469 permit a cached result or execution on
  a certified snapshot. A later update must still recheck the price.
  In that directory's `query_handler/query_context.rs` lines 212–259,
  395–445 and 841–875, each invocation clones the target from the same
  snapshot, even during self-recursion. A parent callback can still read
  the parent's temporary writes. See `execution/nonreplicated_query.rs`
  lines 72–145 and `query_handler/query_call_graph.rs` lines 53–140.
  An early answer discards outstanding branches.
- In `query_context.rs` lines 1211–1220 and `system_api.rs` lines 3844–3867,
  the [certificate](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L889-L899)
  is available when evaluating a user query on its original target.
  It is absent in callbacks and calls on other canisters.
- The [query interface](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L345-L358)
  allows five management reads on the calling subnet. In
  `query_handler/query_context.rs` lines 829–835 and 914–968,
  `aaaaa-aa` selects `query_handler/subnet_query.rs` lines 39–103.
  The calling canister needs the applicable permissions. No remote
  subnet executes these queries.

## Three differences worth exercising

[ICQuery](../../../../verification/proofs/app-kit/ICQuery.tla) keeps two
profiles. `Spec` follows the [published call traversal](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L4853-L4947).
`Replica` covers the following observed implementation choices.

1. For a known remote child, line 4918 ends the current branch. In the
   local source a failed active-canister lookup instead produces a
   reject for the caller's callback (`query_context.rs` lines 841–848).
   The probe received code 3 and the parent answered successfully.
   Neither path executed the remote child.
2. Line 4929 ends a branch on a callback trap. The replica can instead
   run cleanup and let a sibling answer. See `query_context.rs` lines
   661–725, 782–789, 1016–1036 and 1104–1112 and
   `replicated_state/src/canister_state/system_state/call_context_manager.rs`
   lines 525–530. The sibling observed marker 3 from cleanup. The failed
   callback's 9 and all temporary query changes disappeared.
3. An [ordinary query](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L5463-L5510)
   has no outgoing calls in the specification. Direct invocation of
   `via` trapped at `call_new`. As a child of a composite query, that
   same export successfully invoked another query. The nested dispatch
   uses a stateful API for both export kinds (`query_context.rs` lines
   856–875, `nonreplicated_query.rs` lines 88–120 and `system_api.rs`
   lines 3073–3102). Declare methods that make calls as composite.

## A committed send can fail before executing the method

The [minimum payment setting](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L80-L84)
is checked at the receiving canister. The [abstract rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1049-L1075)
and `execution_environment/src/execution_environment.rs` lines 2674–2755
place the check before choosing a replicated query or update.
[ICCycles](../../../../verification/proofs/app-kit/ICCycles.tla) applies
the current minimum at execution. The model admits a change after dispatch.
Ingress and self-calls bypass this check. Responses and system tasks
have separate paths.

The installed probe sets the minimum before sending. With an attachment
of ten billion and the same minimum, the query accepted four billion.
With an eleven billion minimum, the peer never entered Wasm. The sender
saw code 5 and a full refund, as it also did after a trap. The self-call
still ran. A code alone cannot establish that the receiver never ran.
The fixture inspects a diagnostic, marker, refund and version change.
For the self-call the version also includes the outer update and callback.

## Results and limits

[QueryDesk](../../../../verification/proofs/app-kit/QueryDesk.tla) explored
42 states with TLC 1.7.4, reached 17 required cases and detected 12
deliberate faults at their designated invariants. It models one price
change, a maximum of two child levels, two siblings in a fixed order
and a delivered response to each paid query. The quote can already be
old or the price can change after the quote. The purchase checks the
current price again. Authorization and other purchase conditions are
outside this example.

Two fresh [installed runs](../../../../tests/pocketic/ic-queries/README.md)
produced byte-identical reports matching all twelve projected cases.
WABT 1.0.36 compiled Wasm SHA-256
`773b1df74e3cb53c2a4997b6c6f8b47f93fb25b08908ef72a9f0b8297a6ecba8`.
PocketIC server SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The model takes readiness, resource limits and management authorization
as inputs. It omits exact fees, query quotas, cache invalidation,
signatures, independent version increments and arbitrary call graphs.
The probes cover a fixed marker and observed callback order. They do
not establish replica conformance or guarantee future behavior.
