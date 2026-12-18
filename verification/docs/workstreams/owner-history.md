# Prove a collection invariant across arbitrary histories

After many transfers, has each account spent only its own funds? A conserved
sum alone allows the wrong user to pay. Track one arbitrary account through
every operation and compare its balance with an independent record of the
funds it received and spent.

The [history runner](../../tools/owner_history.py) uses the same
[induction checker](induction.md) available to applications. Both checks
apply to any finite number of steps in their mathematical models. The
observer and its counters exist only in the proof. Neither requires an
on-chain log or a scan of previous actions.

## Run from an exported kit

Use Python 3.11 or newer, 64-bit Z3 4.15.4 on `PATH` and fresh output
directories. Both the portable and IC kits include these shared rules.

```sh
cdk-rsx model export --target portable kit
python3 -EB kit/verification/tools/owner_history.py --output tmp/owner-history
```

In the repository, run `python3 -B verification/tools/owner_history.py --output tmp/owner-history`.
The summary links the two induction reports and records the paired control
queries. A successful run checks 28 obligations, including reachable paths.
Each of nine deliberately altered models must violate its designated claim
on the last step of a path from initialization. The same violation must be
impossible on that path in the original model. A tenth control omits an
entire input class from the ledger.

## Replay a single key

[HistoryPoint](../../proofs/owner-collections/HistoryPoint.smt2) starts with
any [Map and Set](../../proofs/owner-collections/OwnerCollections.smt2). A
fixed but arbitrary integer key `watch` selects two reference registers.
Initialize them from the corresponding map slot and membership bit. Update
them from each admitted operation on this key, independently of `ocApply`.
The watcher never influences the book or the choice of actions.

Every key, operation and permission combination must have a successor.
After every prefix the observed slot and bit must agree with the registers.
An edit of an absent key cannot create a row. A zero value still occupies
a row. Marks and unmarks leave that row intact. `ExactReply` checks the
old value or change flag on the watched key. `Frame` checks that all
refusals preserve the entire book and unrelated writes preserve the
watched slot and bit. The arbitrary choice of watcher gives the property
for every key. The 11-step witness mixes edits, repeated marks, a nearby
insert, a refusal, repeated removal and reuse.

## Account for transfers

[HistoryLedger](../../proofs/owner-collections/HistoryLedger.smt2) starts with
any book whose `u64` accounts have `u64` balances and whose set indexes
exactly the positive balances. Source, destination and amount range over
`u64`. Each step uses the [ledger model](../../proofs/owner-collections/Ledger.smt2)
to classify the transfer and, on success, install the optimized
`ocApplyPlan`. An independent capacity rule updates two mathematical
counters for the watched account. Induction requires the index and balance
bounds to hold at every step, together with

```text
current balance + cumulative spending = opening balance + cumulative receipts
```

Consequently, spending cannot exceed available funds and membership is
equivalent to having funds left. The counters can exceed a machine word.
One connected witness transfers the maximum amount, returns it and sends
it again. Another funds a stored zero, spends part, refuses an overdraft,
spends the rest and receives funds after the row has been removed.

The [input coverage checks](induction.md#check-for-missing-inputs) start
from the complete unsigned input domain. Every such request must have a
successor. `Expected` uses the logical transfer and the observer's rule to
specify a required successor, including unchanged state on refusal. The
omission control removes every send of 17 units from `Next`. Z3 must
identify a 17-unit request with no successor and refute only
`inputCoverage`. Its prestate satisfies the invariant and may be
unreachable. There is no final ledger transition to replay.

The following command checks the ledger directly, including four extra
step guarantees. `Decision` checks refusal precedence and no writes on
rejection. `MatchesTransfer` compares the complete updated collections to
the simpler two-account rule. `ExactMovement` checks the amount at each
endpoint. `Frame` protects every unrelated account, including stored zeros.

```sh
p=kit/verification/proofs/owner-collections
cdk-rsx model induct --target portable \
  --module "$p/OwnerCollections.smt2" --module "$p/Ledger.smt2" \
  --model "$p/HistoryLedger.smt2" --enabled Enabled --successor Expected \
  --guarantee Decision --guarantee MatchesTransfer --guarantee Frame \
  --guarantee ExactMovement --cover Maximum --cover NoRoom --cover Self --cover NoUnits \
  --path FundZero,Partial,Overdraft,Exhaust,Refund \
  --path Maximum,ReturnMaximum,PastMaximum --out-dir tmp/ledger-induction
```

## Adapt the proof

Copy the model into your app and pass that copy to `--model`. Keep the
watcher independent of the transition. Add every writer to `Next`, including
fees, minting, recovery and migration where applicable. Account for each
authorized change separately in the reference rule. For several owners,
add [joint state predicates](induction.md#compose-owners-and-peer-effects).
Require witnesses that exercise new decisions and refusals.

The models assume one logical transition per operation. They establish no
caller authorization, atomicity across awaits, liveness or correspondence
with arbitrary Rust trees, storage failures or installed Wasm. Match the
app's initial state, decisions, key representation and poststates separately.
The [native comparisons](../../tools/owner_collections.py) exercise finite
populations. History reports carry `importable: false`.
