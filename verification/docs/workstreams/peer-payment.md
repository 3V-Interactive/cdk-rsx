# Model a payment peer in the application

A desk owes a payee three units. It starts with nine, enough to pay
twice including fees. A timeout leaves the desk uncertain about the first
transfer. What evidence would allow it to pay, retry or release the hold?

## Run the optional payment example

Start with the [small ticket example](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-a-peer-you-depend-on)
for the syntax. This larger example uses a sibling configuration and a
separate provider module. With the [pinned JAR](async-delivery.md#run-the-checks)
in `jar`, choose fresh directories.

```sh
cdk-rsx model export --target ic kit --standard icrc
cdk-rsx model check --target ic --standard icrc \
  --model kit/verification/standards/icrc/examples/Checkout.tla \
  --tlc-jar "$jar" --out-dir checkout \
  --witness NeverRecovered --witness NeverExpiredRetry --witness NeverLate \
  --witness NeverDropped --witness NeverReleased --witness NeverSkipped
```

[Checkout](../../proofs/peer-payment/Checkout.tla) imports both
`IC == INSTANCE ICRules` from the kit and `L == INSTANCE ICRCLedger`
from the optional ICRC library. Check those names in `loadedModules`
and review the `sourceSha256` hashes. To try your own ledger contract,
copy `ICRCLedger.tla` into your app and replace `--standard icrc` with
`--module providers/ICRCLedger.tla`. The [transfer and approval](icrc-ledger.md)
and [history reader](icrc-history.md) examples
exercise different provider assumptions. None establishes a deployed
ledger's behavior.

## How to specify your own peer

1. **Write a state transition for the provider.** Define the trusted
   caller separately from the request. Record the version, configuration,
   fees, identity, clock and deduplication rules. Separate protocol
   requirements from choices made by one implementation. Here a transfer
   burns a one-unit fee and expires after one time unit. The ledger checks
   age before duplicates. The app preserves every original argument.
2. **Choose the real commit boundaries.** Here `Peer` applies
   `L!Apply` in one execution and uses `IC!Commit` for rollback.
   [Delivered requests](https://docs.internetcomputer.org/references/message-execution-properties/#property-3)
   from this desk execute in send order on this ledger. A timed-out
   original can still run after the desk sends a retry, or disappear.
   An asynchronous peer needs additional actions for later turns.
3. **Keep the caller's knowledge local.** `Handle` uses only the response
   for that attempt. On a committed `Ok` or matching `Duplicate` it marks
   the order paid. An expired first and only request can release the hold
   in this policy. A later `TooOld` cannot rule out a prior payment.
   Cleanup can preserve a hold after a callback trap. If neither callback
   nor cleanup commits, the desk may remain waiting indefinitely.
4. **Give the checker an independent oracle.** The invariants can see
   both canisters. They check one transfer at most, the exact balances,
   a receipt for a paid order, and no payment after release. The desk
   itself cannot inspect the ledger's internal history. A production
   application needs an authenticated recovery path to resolve uncertainty.
5. **Require actual schedules.** In `NeverLate.log` the timeout and retry
   precede the original execution. The original succeeds and the retry
   observes a duplicate. In `NeverExpiredRetry.log` the ledger has already
   paid, but the desk sees an expired retry and keeps the hold. Compare
   these paths with the actual peer and installed caller before using the
   design to justify application behavior.

## Check that the design can fail

Change `Fault = "None"` in a copy of the [configuration](../../proofs/peer-payment/Checkout.cfg).
Use `--config` with that copy, omit witnesses and inspect `Safety.log`
in another output directory.

| Fault | Expected violation | Why |
| --- | --- | --- |
| `Refresh` | `Once` | A fresh timestamp can turn a retry into a second payment. |
| `ExpiryProvesMiss` | `NoDoublePayout` | The retry is too old even though the original transfer committed. |
| `RefundOnTrap` | `NoDoublePayout` | A failed caller callback can follow a committed payment. |
| `Overtake` | `Ordered` | The design allowed a delivery order forbidden for this pair. |

The [CLI regression](../../tools/peer_payment.py) requires 1,143 distinct
checkout states, six witnesses and those four counterexamples. Run
`python3 -B tools/test.py run --task downstream:peer-payment --output tmp/payments`
with the provisioned tools. It also checks the other two provider
examples and an application-owned module. All searches are bounded. This checkout uses one withdrawal,
one retry at time 1, clock values 0 through 2 and honest ledger replies.
It omits certified recovery, upgrades, concurrent withdrawals and progress.
The results describe a design. The runner executes no ledger Rust or Wasm.
