# Takt retry decisions, saved rows and ready work

When Takt accepts a retry, does the correct saved row change, and does the
queue name that same visit exactly once? The [Kani cases](../../proofs/takt-persistence/cases.rs)
check both effects of the same engine call. They also check that refusing the
second task in a batch leaves the first untouched.

## What runs

The [runner](../../tools/takt_persistence.py) selects complete methods from
the [Takt engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) for
`resume`, `retry_execution`, lookup, admission, resumption, saving and
publication. The path uses the SDK's
[node table lookup](../../../cdk-rsx/crates/cdk-rsx-takt/src/memory/node_table.rs),
[existing-slot commit](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine/commit.rs)
with `std::mem::swap`, and [operation queue](../../../cdk-rsx/crates/cdk-rsx-takt/src/ready.rs).
The table, node, task, saved request and work declarations come from the
[retained types](../../../cdk-rsx/crates/cdk-rsx-takt/src/memory/v1.rs).
The [manifest](../../tools/takt_persistence.toml) pins the inputs and lists
each harness's assertions and covers by source function.

One running execution starts with two blocked nodes, IDs 3 and 71. Each has
eight independent symbolic request bytes. Work for a different execution
already occupies the head of the queue.

| Case | Expected decision and effect |
| --- | --- |
| `resume_first`, `resume_last` | Select either rank. Vary safety, uncertainty, a live Reactor address, a stale key version and the entire `u64` time range. Check stale key before pending address, then refuse uncertain Reconcile and Idempotent at or past `safe_until = 100`. Acceptance changes just the selected row and appends one work item. |
| `batch_saved` | Retry a ReadOnly task followed by a Reconcile task at time 99. Vary the second task's uncertainty. Acceptance saves both and flushes the spilled queue in table order. Late refusal saves neither. |

The oracle starts with the original rows. For each admitted row it changes
only the phase to Ready, the queued flag to true and all 16 retry counters
to zero. Full row equality checks the saved key, attempt, request bytes,
request expiry (130), task deadline (100) and other fields. Separate checks
count table write borrows, compare every queued execution, node and visit
including the older head, and require one namespace notification on success.
Refusal requires unchanged rows and queue, zero write borrows and no notification.

Five mutations must fail only at their designated assertion. They omit the
task swap, corrupt the last request byte, change the queued node ID, publish
twice or change the first row during late refusal. Admission covers run
before the effect checks so the same decisions must remain reachable under
each mutation.

## Bounds and interpretation

The [carrier](../../proofs/takt-persistence/carrier.rs) supplies a single
execution lookup and successful `RefCell` access to a shared two-slot sorted
table. The batch collector requires exactly two blocked rows. Inserting a
row or collecting any other count fails the harness. The operation queue
uses the SDK's inline and spilled representations. The destination uses a
standard deque with capacity for four items. The runtime records change
notifications. Payload handles are values, principals and application data
are bytes, and route names are equality labels. Kani checks native64 with
unwind 6 and larger bounds for byte comparison and the pinned compiler's
swap loop. No assumption filters the generated inputs.

This checks the logical saved slots of constructed candidates. It leaves
candidate reachability, Nyxus allocation, handle ownership and destruction,
Store access failures, byte layout, physical reload, scheduling, Wasm, IC
commit and peer effects unresolved. The result does not extend an app's
imported retry guarantee. See [retry and reconciliation](takt-retry.md)
for the separate attempt lifecycle and [Takt KEEP](takt-keep.md) for
queued-reply upgrade admission.

## Reproduce

Use a clean checkout with the [isolated Kani installation](kani-provenance.md).
The audit checks sources. The proof task runs both positive suites and all
five controls. The unit tests check the runner independently.

```sh
python3 -B tools/test.py run --task proof-audit:takt-persistence --task proof:takt-persistence
python3 -B tests/verification/run.py test_takt_persistence
```
