# Track a cycle attachment across messages

A sends 10 billion cycles to B. B accepts 4 billion, calls another
method and suspends. That first turn commits. In the callback B tries
to accept the remaining 6 billion and traps. A gets 6 billion back.
If B had trapped in the first turn, A would have received all 10 billion.
Execution and transmission costs still affect the balances.

## Try it in an app

With the [pinned TLC JAR](async-delivery.md#run-the-checks) in `jar`
and fresh output paths, run the following.

```sh
cdk-rsx model export kit
cdk-rsx model check --model kit/verification/proofs/app-kit/CycleCall.tla \
  --tlc-jar "$jar" --out-dir cycles \
  --witness NeverFullRefund --witness NeverEarlierCredit \
  --witness NeverUnknownCredit --witness NeverUnknownCleanup
```

Open `cycles/NeverEarlierCredit.log`. Compare the first committed
`flow.accepted` with `flow.inReply` after the peer traps. On delivery the
system credit moves to `flow.refunded` before application writes.

Use `C == INSTANCE ICCycles` in your own model. Keep one
[record](../../proofs/app-kit/ICCycles.tla) per call.

1. Start with `C!Start(amount)` after the sender commits the outgoing call.
   An immediate refusal creates no callback. Use nonnegative integer units.
2. Stage `C!Accept(before, limit)` in a tentative copy. For repeated accepts
   in one execution, pass the previous tentative result. The model assumes
   room for the incoming credit. Use the actual amount accepted if a
   balance limit also applies.
3. At the end of one execution use
   `C!EndTurn(before, staged, returned, fits, terminal)`. A normal return
   with an explicit reject can commit acceptance. A trap after staging a
   reply discards that turn. Set `terminal` when the context answers or
   finally fails. An outstanding call can keep the context open.
4. Deliver once with `C!Deliver`, then use `IC!HandleResponse` from
   [ICRules](../../proofs/ic-protocol/ICRules.tla) on the caller's
   application image. Keep the system credit outside callback rollback.
   For a bounded-wait `SYS_UNKNOWN`, use `C!Unknown` instead. The reject
   callback can run, trap or be skipped. The peer may still execute.
5. Check `C!Accounting(flow)` plus your own settlement invariant. It
   partitions the attachment among the open context, cumulative accepted
   principal, reply in transit, confirmed refund and unconfirmed amount.
   The caller cannot read this whole record. Only credit funds the caller
   has actually received.

[IC properties 9–11](https://docs.internetcomputer.org/references/message-execution-properties/#property-9)
give the scope of the refund guarantee. With a delivered result other
than `SYS_UNKNOWN`, accepted plus refunded equals attached. A synthetic
unknown outcome provides no such guarantee. The model leaves any residual
amount unconfirmed. It never uses that amount for a second payment.
It excludes any separate credit from a dropped-message refund pool.
See the [source review](../../../research/verification/experiments/2026-12-17-ic-turns/README.md).

## Compare the design with installed Wasm

The [example](../../proofs/app-kit/CycleCall.tla) uses ten units,
at most two receiving turns and one caller response. It explores 9,433
states including partial acceptance, a system rejection before delivery,
limits above the remaining amount, budget failure and cleanup failure.
The [runner](../../tools/ic_cycles.py) checks seven witnesses and seven
faults. One fault runs no reject callback for an unknown result. Another
rolls back the first acceptance on a later trap.

In this repository, prepare the [PocketIC dependencies](../../../tests/pocketic/ic-cycles/README.md)
including `wat2wasm` and set `POCKET_IC_BIN` to the pinned binary. Run
either task in a fresh directory.

```sh
python3 -B tools/test.py run --task tla:ic-cycles --output tmp/cycles
python3 -B tools/test.py run --task downstream:ic-cycles --output tmp/installed-cycles
```

The second task runs TLC and compares eight reachable projections to
fresh guaranteed-response calls. It checks attachment, acceptance,
refund, reply kind, suspension and callback and cleanup outcomes. The
probe also checks balance deltas separately. Unknown outcomes, skipped
callbacks and precise charges remain outside that installed comparison.
Neither the finite model nor the probe verifies a replica implementation.
