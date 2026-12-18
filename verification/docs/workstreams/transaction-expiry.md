# Expiring transactions with bounded receipts

The [receiver model](../../proofs/transaction-expiry/TransactionExpiry.tla)
checks that one immutable transaction A has at most one effect at every
finite prefix, even if a retry arrives after its receipt has been evicted.
An expired retry gives no evidence about whether an earlier attempt applied.

The [Chat expiry pilot](../../../tests/canisters/rrt-chat/src/chat/mod.rs)
derives an exclusive deadline from the saved timestamp plus 60 seconds. In the
model A and B are valid at ticks 0 and 1, and C at ticks 1 and 2. Each name
stands for one identity, payload, origin and deadline. Retries reuse A unchanged.
The caller can queue a retry before expiry and lose the reply to any attempt.
The receiver's clock can advance while a copy waits.

In one atomic step the receiver rejects a request outside its validity window,
suppresses a retained duplicate, then checks the exact FIFO slot a new effect
would replace. A live receipt blocks admission when both slots are full.
An expired receipt can be overwritten. Committing A records its effect and
receipt together.

## Installed contract

The [test client](../../../tests/pocketic/rrt-chat/expiry-pilot.mjs) installs
two fresh `expiry-pilot` shards. This feature selects the Idempotent participant
with receipt evidence and the distinct `chat.deliver.expiring` route. Ordinary
Chat continues to use Reconcile and `chat.deliver`. The two protocols cannot
handle one another's requests. The experiment covers no mixed upgrade.

The client supplies `expires_at` in IC nanoseconds. Both a new submission and a
retry must keep the original deadline. Admission requires a creation time no
later than the current time and a deadline strictly in the future. The stored
creation time determines the deadline for Takt retry admission, Reactor message
expiry and the receiver's Rechain prepare step. A running attempt's timeout is
a separate clock. Changing the deadline conflicts with a retained sender and
nonce. Once the receipt is gone a renewed deadline denotes a new transaction.
An application that needs permanent business-key uniqueness needs an independent
rule for that key.

The FIFO keeps at most 300 direct or 3,000 channel messages. Admission checks
the specific receipt to be evicted, even for sender copies. A live head can
force `ReceiptCapacity` while a later slot has already expired. This bounds
storage by applying backpressure. A retained duplicate can still read its
original sequence while valid. Expiry allows reuse on demand without a timer.

The installed test observes a malformed business reply, an exact retry at
capacity and a third attempt acknowledged before expiry. The test pauses
peer dispatch, advances time, evicts the expired receipt with a local send
and resumes dispatch. Reactor discards the queued attempt before the route
runs. Native tests exercise the reducer directly at the exact boundary.
A blocked caller remains uncertain. The controller must supply the original
committed row to reconcile it. A late or refused sender copy is reported as
`DeliveredWithoutCopy` with that delivery sequence. This test trusts the
controller's saved evidence and makes no progress guarantee if it is lost.

## What TLC checks

- **Reachable** checks all 190 states reachable from the initial state. The
  strengthened invariant ties each retained A to an effect and requires the
  receipt while an applied A remains live.
- **Step** enumerates every invariant state, including unreachable ones.
  At each state **Closed** checks that no real successor violates the
  invariant. TLC also checks at most one effect and disallows any new effect
  at or after expiry. There is no successor constraint or fairness premise.
  Ten ordered rings are possible, five containing A. Before expiry the ring
  determines the effect count. After expiry each ring missing A permits
  either count. Two ticks of each kind, five phases and two observation bits
  give (2 × 10 + 2 × 15) × 5 × 4 = 1,000 candidate states.
- **NeverAtExpiry** and **NeverLate** must each fail on a reachable trace.
  A applies with an unknown outcome, an exact retry is suppressed, C is
  refused under pressure, then C replaces the expired A. The queued retry
  arrives at tick 2 or 3 and leaves the count at one.
- **NeverLateUnapplied** shows the same rejection and the same final pair of
  receipts after the first attempt was lost and A never took effect.
- **DropLive** and **SkipExpiry** must each produce two effects from the real
  initial state. The first discards a live receipt at tick 1. The second
  admits a delayed copy at tick 2, exactly on the deadline.

This is finite model induction with a monotonic receiver clock, one outstanding
copy and two competing identities. It assumes immutable requests and atomic
admission. It does not establish Rust or Wasm correspondence, arbitrary ring
sizes, clock synchronization, progress, reconciliation or safety under a
renewed timestamp. A new deadline changes the transaction.

## Reproduce

Use the [pinned TLC setup](async-delivery.md#run-the-checks). The
[runner](../../tools/transaction_expiry.py) checks the source digest, state
counts and designated traces. The offline audit checks the model digest
without running TLC. Choose a fresh output directory for each run.

```sh
python3 -B tests/verification/run.py test_transaction_expiry
python3 -B tools/test.py run --task proof-audit:transaction-expiry
python3 -B tools/test.py run --task tla:transaction-expiry --output tmp/tla-expiry
python3 -B tools/test.py run --task downstream:transaction-expiry
```
