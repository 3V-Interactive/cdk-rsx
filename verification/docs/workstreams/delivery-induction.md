# Safety for arbitrarily long Order histories

[Order](../../proofs/async-delivery/Order.tla) may retry transport indefinitely.
Can an arbitrary number of late copies, callback traps and cleanups lead to two
charges or a shipment before payment? For this one preadmitted operation,
the [inductive invariant](../../proofs/delivery-induction/DeliveryInduction.tla)
rules out both outcomes. The state space is finite. The proof places no bound
on the length of a history.

## Reproduce the check

Use the [pilot's pinned TLC setup](async-delivery.md#run-the-checks). From the
repository root, use a fresh output directory for each run.

```sh
python3 -B tests/verification/run.py test_delivery_induction
python3 -B tools/test.py run --task tla:delivery-induction --output tmp/tla-induction
```

The [runner](../../tools/delivery_induction.py) writes configurations, TLC
reports and a JSON summary under `tla-delivery-induction/` in the run directory.
The [manifest](../../tools/delivery_induction.toml) pins the proof and links
the exact [pilot sources and TLC digest](../../tools/async_delivery.toml).
The offline `proof-audit:delivery-induction` task checks these pins and the
obligation lists. Only the TLC task checks the obligations themselves.

## Induction argument

1. **Base.** The initial predicate in `OrderSpec` is `Init /\ shipped = FALSE`.
   [Base.cfg](../../proofs/delivery-induction/Base.cfg) checks that the one
   initial state satisfies `Inductive` and all nine public safety predicates.
2. **Preservation.** [Step.cfg](../../proofs/delivery-induction/Step.cfg)
   starts from every state satisfying `Inductive`. For each such state TLC
   checks `~ENABLED (Step /\ ~Inductive')`. A violating successor would make
   that action enabled. `Step` is the imported `OrderNext` or stuttering,
   the action in `OrderSpec`. This includes both send outcomes, ordinary and
   late receipt, unknown outcomes, ACKs, both cleanup results after rollback,
   peer execution, deadline, business reply, reconciliation, manual retry,
   rest and shipment. There is no state constraint or fairness filter.
   A second effect or attempt would violate the successor invariant.
3. **Consequence.** On every invariant state, TLC checks all seven
   [protocol predicates](../../proofs/async-delivery/AsyncDelivery.tla) and
   both shipment predicates. It also checks that manual retry is disabled.
   A transport resend still uses the original operation and frame.

Induction on the number of steps now gives these properties at every finite
prefix of every behavior of this model. This check uses TLC's evaluation of
finite states and actions. It relies on the pinned model, TLC and the JVM.

### Why there are 576 invariant states

Physical accounting ties the charge to live or stranded calls. A retired
frame requires prior receipt. The peer has a queued receipt or a completed
effect whenever it has stored a frame. A blocked workflow retains uncertainty.
A business outcome requires an effect, and shipment requires completion.

| Peer | Call, sender and late copy choices | First receipt choices | Workflow and shipment choices |
| --- | ---: | ---: | ---: |
| No receipt | 3 pending phases × 2 late flags | 1 | 2 awaiting |
| Queued | 7 without a late copy, 3 with one | 2 | 2 awaiting |
| Applied | 7 without a late copy, 3 with one | 2 | 2 awaiting, 1 blocked after reply, 4 completed |

The two awaiting choices are calling and blocked. Completion allows both
resolution bits and both shipment bits. With no older copy in flight the
sender can be in any of six pending phases or idle after an ACK if the
peer has a receipt. A late copy requires a pending frame in the idle,
refused or sent phase. Three diagnostic recovery markers remain independent.
That gives `3 × (6 × 2 + 10 × 2 × (2 + 7)) = 576`. The runner checks this
independent initial count, 3,288 generated states including initial states, 576 distinct
states, depth one and an empty pending queue. A separate `OrderSpec` traversal
visits 346 distinct states. Preservation covers even the additional 230 states
permitted by the invariant.

### Evidence that the checks can fail

Three controls start from deliberately chosen predicates. A shipped initial
order fails the base. Removing the receipt relation permits a queued entry
with an already applied effect, from which dispatch would charge again.
Forgetting uncertainty after a malformed result breaks closure.

The runner separately requires traces from the real initial state. Forgetting
the duplicate prefix, committing tentative writes on trap, retrying an unknown
outcome, retaining an older delivery after receipt of a retry, releasing a
live callback on timeout and shipping on an ACK must each
fail the designated property. A success witness must reach shipment after
cleanup, replay, acknowledgement and explicit resolution of uncertainty.

## Boundaries and progress

This proves safety of the [two-canister design](async-delivery.md), with one
immutable frame, one callback slot, one admitted identity and a Boolean flag
for late deliveries. The peer effect represents a successful charge. The
model trusts correct reconciliation evidence for that identity. It excludes
other operations, receipt eviction, byte changes, batching, upgrades, memory
ownership and refinement to Rust or the replica. New actions or app state
require a fresh invariant, population derivation and controls.

Safety allows indefinitely refused dispatch, a cleanup trap that strands the
charge, a silent peer and indefinite stuttering. The separate
[progress experiment](../../proofs/async-delivery/Progress.cfg) requires
successful cleanup, strong fairness for successful send, receipt and ACK,
and weak fairness for peer execution and business reply. Its conclusion is
eventual classification as done or blocked. Resolution and shipment need
further evidence and scheduling. In a deployment, enough funding, instructions
and available capacity, wakeup delivery and rearming, fair dispatch and a
responsive peer must be justified independently.
