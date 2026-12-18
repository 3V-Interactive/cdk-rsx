# Track a cycle attachment across messages

A sends 10 billion cycles to B. B accepts 4 billion, calls another
method and suspends. That first turn commits. In the callback B tries
to accept the remaining 6 billion and traps. With a guaranteed response
A gets 6 billion back.
If B had trapped in the first turn, A would have received all 10 billion.
Execution and transmission costs still affect the balances.

**Accept cycles before replying or rejecting.** The
[System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
specifies zero available cycles after a response. In the same Wasm
execution, the [reviewed replica and local PocketIC](../../../research/verification/experiments/2026-12-17-ic-services/cycles.md)
still allowed B to accept 4 billion after staging either response.

## Try it in an app

With the [pinned TLC JAR](async-delivery.md#run-the-checks) in `jar`
and fresh output paths, run the following.

```sh
cdk-rsx model export --target ic kit
cdk-rsx model check --target ic --model kit/verification/targets/ic/examples/CycleCall.tla \
  --tlc-jar "$jar" --out-dir cycles \
  --witness NeverFullRefund --witness NeverEarlierCredit \
  --witness NeverUnknownCredit --witness NeverUnknownCleanup \
  --witness NeverSpecWindow --witness NeverReplicaWindow \
  --witness NeverSeparateBefore --witness NeverSeparateAfter
```

Open `cycles/NeverEarlierCredit.log`. Compare the first committed
`flow.accepted` with `flow.inReply` after the peer traps. On delivery the
system credit moves to `flow.refunded` before application writes.

Use `C == INSTANCE ICCycles` in your own model. Keep one
[record](../../targets/ic/ICCycles.tla) per call.

1. Start with `C!Start(amount)` after the sender commits the outgoing call.
   An immediate refusal creates no callback. Use nonnegative integer units.
2. Stage `C!Accept(before, limit)` in a tentative copy. For repeated accepts
   in one execution, pass the previous tentative result. The model assumes
   room for the incoming credit. Use the actual amount accepted if a
   balance limit also applies.
   To explore existing code that accepts *after* staging a response, use
   `C!AfterResponse(before, limit, profile)` in that same turn. Check
   both `"Spec"` and `"Replica"`. The result gives `visible` cycles and
   the `staged` record to pass to `EndTurn`.
3. At the end of one execution use
   `C!EndTurn(before, staged, returned, fits, terminal)`. A normal return
   with an explicit reject can commit acceptance. A trap after staging a
   reply discards that turn. Set `terminal` when the context answers or
   finally fails. A normal return without a reply, reject or outstanding
   work commits before the system synthesizes a rejection. An outstanding
   call can keep an unanswered context open.
4. Deliver once with `C!Deliver`, then use `IC!HandleResponse` from
   [ICRules](../../proofs/ic-protocol/ICRules.tla) on the caller's
   application image. Keep the system credit outside callback rollback.
   For a bounded-wait `SYS_UNKNOWN`, select that response with `C!Unknown`.
   The reject callback can run, trap or be skipped. The peer may still
   execute.
5. To include the reviewed replica's balance behavior, allow
   `C!SeparateCredit(flow)` after the unknown response has been selected
   and the peer can no longer accept. It can occur before or after
   callback execution. Always include a path without the credit.
6. Check `C!Accounting(flow)` plus your own settlement invariant. It
   partitions the attachment among the open context, cumulative accepted
   principal, reply in transit, callback refund, unconfirmed remainder
   and separate balance credit. The caller cannot read this whole record.

[IC properties 9–11](https://docs.internetcomputer.org/references/message-execution-properties/#property-9)
give the scope of the refund guarantee. With a delivered result other
than `SYS_UNKNOWN`, accepted plus refunded equals attached. A synthetic
unknown outcome provides no such guarantee. Its callback carries zero
refund. A late reply or a pooled credit may still increase the caller's
balance in the reviewed implementation. Neither gives the application a
second callback or a receipt. A balance increase cannot settle an
individual business operation.

## Compare the design with installed Wasm

The [example](../../targets/ic/examples/CycleCall.tla) uses ten units,
at most two receiving turns and one caller response. It explores 17,602
states including partial acceptance, a system rejection before delivery,
limits above the remaining amount, budget failure and cleanup failure.
The [runner](../../tools/ic_cycles.py) checks twelve witnesses and eleven
faults. One fault treats a separate credit as a callback refund. Another
rolls back the first acceptance on a later trap.

In this repository, prepare the [PocketIC dependencies](../../../tests/pocketic/ic-cycles/README.md)
including `wat2wasm` and set `POCKET_IC_BIN` to the pinned binary. Run
either task in a fresh directory.

```sh
python3 -B tools/test.py run --task tla:ic-cycles --output tmp/cycles
python3 -B tools/test.py run --task downstream:ic-cycles --output tmp/installed-cycles
```

Each standalone task checks all 24 cases. If both tasks share a plan,
`tla:ic-cycles` runs the witnesses and faults. The installed task reruns
the safety search, records `coverage: projection` and checks the
[probe inputs](../../tools/ic_probes.py) against its fresh receipt.
The plan requires both results.

The second task compares twelve projections to fresh installed calls. Eleven use guaranteed responses. One times out across
two subnets after the peer commits. The comparison checks attachment,
saved availability, acceptance, refund, reply kind, suspension and
callback and cleanup outcomes. The probe checks balance deltas separately.
Skipped callbacks, exact fees and the route of any separate credit remain
outside that installed comparison.
Neither the finite model nor the probe verifies a replica implementation.
