# Recover a prepaid order after a lost reply

A desk holds prepayments for two voucher orders. An issuer can supply two
units in total. Order 1 needs one unit and order 2 needs two. Either can win.
If the desk times out, can it safely return the money?

Consider a lookup that runs before the issuer processes a queued order.
The issuer reports an empty row. While that reply is in transit, the issuer processes the order
and issues a voucher. Refunding on the old reply would give the buyer
both the voucher and the money. The `RefundAndIssue` control reproduces
this four-step schedule with `Timeout`, `Lookup`, `Deliver` and `Callback`.

These are business actions. A job can wait in an application queue
while a lookup runs. For two single-turn IC methods sent directly from
the same canister to the same target, [request ordering](https://docs.internetcomputer.org/references/message-execution-properties/#property-3)
precludes that overtaking when both are delivered. See the [direct
payment example](peer-payment.md).

The [desk model](../../targets/ic/examples/RecoveryDesk.tla) instead asks the
issuer to **fence** the operation. In one issuer turn, return the recorded
decision if one exists. Otherwise store a permanent refusal for that key.
All copies arriving afterward must honor it. Now the desk can release funds
on a verified refusal, even if a copy is still in flight and valid.

## Run the design before writing Rust

Use the [application kit](app-kit.md) and set `jar` to the absolute path
of the [pinned TLC JAR](async-delivery.md#run-the-checks). From a fresh
directory, copy the example and its configuration. The CLI supplies the
shared [Recovery](../../proofs/app-kit/Recovery.tla) rules.
The `ic` target also supplies [ICRules](../../proofs/ic-protocol/ICRules.tla).

```sh
cdk-rsx model export --target ic kit
mkdir desk
cp kit/verification/targets/ic/examples/RecoveryDesk.* desk/
cdk-rsx model check --target ic --model desk/RecoveryDesk.tla --tlc-jar "$jar" \
  --witness NeverLostChargeRecovered --witness NeverLateAfterRefund \
  --witness NeverStaleMiss --out-dir desk-run
```

Look at the order IDs in `NeverLostChargeRecovered.log`. The issuer has
already issued the voucher and the desk still holds the funds. After the
last queued copy for that order is consumed, the reply is lost. A subsequent
`Seal` returns the original success and the desk collects the payment once.
In `NeverLateAfterRefund.log`, the fence wins. The delayed order arrives
while there is still time and supply to fulfill it. The issuer declines it.

To see an unsafe design, change `Fault = "None"` to `Fault = "IgnoreFence"`
in [RecoveryDesk.cfg](../../targets/ic/examples/RecoveryDesk.cfg). Rerun with
a fresh output directory and inspect the `NoFalseRefund` counterexample in
`Safety.log`. The issuer applies an order after promising to refuse it.

## Reuse the decision rules

Instantiate `R == INSTANCE Recovery`. Use a separate `R!Open` row per
authenticated business key at each canister. Save the original request,
including the intended `peer`, exclusive `expires` deadline and every
parameter that can change the effect. All operators are pure.

| Call | What the app commits |
| --- | --- |
| `R!Receive(row, request, now, available)` | Store the returned `row` and perform the effect only if `apply` is true. Do both in one peer turn. A fresh request that is expired or out of stock receives a final refusal. Retryable failures must preserve the old image. |
| `R!Inspect(row, request)` | Read a decision without changing state. An empty row gives `Unseen`. Different parameters under the same key give `Conflict`. Neither authorizes settlement. |
| `R!Fence(row, request)` | Persist the returned row before replying. Use `Inspect` on that row to answer the requester. |
| `R!Resolve(saved, request, source, answer)` | Supply the authenticated callback source separately from the reply body. Settle only on a transition from `Open` to `Applied` or `Fenced`. Store the decision and the financial change together. |

Use the issuer's clock at the point of effect. A timeout cannot recall
pending copies. Even after expiry, the issuer looks up the original
decision before declining a new effect. This protocol retains every
decision, including refusals. An [expiring receipt](transaction-expiry.md)
that can disappear after success requires another source of evidence.
Writing a fence after forgetting a success would allow a false refund.

## What TLC checks

The [runner](../../tools/recovery.py) checks safety without fairness and
runs the [shipped configuration](../../targets/ic/examples/RecoveryDesk.cfg)
with progress enabled. Both searches cover 2,895 distinct states. From
the directory where you exported the kit, run all 21 cases together.

```sh
python3 -B kit/verification/tools/recovery.py --jar "$jar" --output recovery-run
```

In a source checkout, use `verification/tools/recovery.py` from the
repository root and a fresh output directory under `tmp/`.

* Nine invariants check the issuer's quota, expiry, duplicate suppression,
  source and payload binding, backing for payments and refunds, and one
  local disposition of each prepayment.
* Nine reachability searches require recovery after a lost success, live
  delivery after a refund, wrong amount, wrong peer, competing orders,
  duplicate delivery, expiry, callback rollback and a stale empty lookup.
* Eight faults each have a designated invariant. The runner also follows
  `RefundOnMiss` past the first missing fence to the actual conflict
  between a voucher and a refund. Inspect each log and the action lists
  in `summary.json`.
* `EventuallyClassified` requires a decision for both orders. It assumes
  a funded desk that eventually requests recovery for each continuously
  unresolved order, and strong fairness for each order's `Seal` and valid
  callback. If an opportunity recurs infinitely often, the action must
  eventually run. Losses, traps and mismatches may intervene. Removing
  callback fairness must produce a temporal counterexample. An order
  may end in a refund even if the original delivery never runs.

The model starts after admission, with two identical pending copies of
order 1 and one of order 2. A standing request models repeated recovery
attempts. Each order has one reply slot. A newer reply can be lost when
the slot is full. The issuer clock has two values, before and at expiry.
Callback rollback uses the pre-callback desk image and leaves the issuer
unchanged. The `sample` variable records witness events only.

These are finite design checks. They assume an honest issuer, authenticated
callers, immutable requests, durable rows and atomic local turns. They omit
byte decoding, arbitrary forged replies, receipt eviction, upgrades, precise
timing, physical permit accounting and Rust or Wasm correspondence. See the
[delivery model](async-delivery.md) for call accounting and the
[three-canister model](ic-protocol.md) for transport and KEEP.
