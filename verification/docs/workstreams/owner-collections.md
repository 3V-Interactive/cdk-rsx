# Prove a change to an owner's Map and Set

The [SMT-LIB library](../../proofs/owner-collections/OwnerCollections.smt2)
lets a reducer reason about its own rows, membership, lengths, balance sum and
key order. It contains definitions only. The [runner](../../tools/owner_collections.py)
checks those definitions with Z3 and compares separate native executions on
Nyxus and Hylix to the same functions. It always reports `importable: false`.
The mathematical results apply to the logical operations. The native checks
cover the specific inputs described below. An application still has to connect
its own Rust operations, decisions and installed behavior to this model.

## Use the logical model

Use the repository's `verification/` directory or the `verification/` directory
exported in a workflow or installed proof's output. Run this command from that directory
with Python 3.11 or newer, 64-bit Z3 4.15.4 on PATH and a fresh output path
outside the exported inputs.

```sh
python3 -B tools/owner_collections.py model --output "$scratch/owner-model"
```

An `OCBook` contains a logical map and set. Keys and amounts are mathematical
integers. For `u64` fields, check inputs and intermediate arithmetic against
the machine bounds. `ocRead` distinguishes `OCEmpty` from `(OCValue 0)`.
`ocBalance` counts both as zero. Use `ocHas` when existence matters and
`ocMember` to test the separate set.

| Operation passed to `ocApply` | Admitted change | Admitted `ocReply` |
| --- | --- | --- |
| `(OCPut v)` | Insert or replace | Previous map slot |
| `OCRemove` | Remove if present | Previous map slot |
| `(OCEdit v)` | Replace **only if present**, as with a successful `get_mut` | Slot before editing |
| `OCJoin`, `OCLeave` | Set membership to true or false | Whether membership changed |

With `allow = false` every operation preserves the book and returns
`OCRefused`. The caller must establish the admission decision. An ordinary
refusal after a write in application code violates this model.

### Move a balance to a fresh key

For a decision on `(Map<Account, Balance>, Summary)`, reject `from == to`
before reading the two balances. Model `remove` with `OCEmpty` and `insert`
with `OCValue`. The following query moves the entire balance without changing
the set. It first checks that the inputs are possible, then asks
whether any such move can retain the source row, lose the destination amount,
change membership or alter the aggregate totals. Expect `sat`, then `unsat`.

```sh
cat proofs/owner-collections/OwnerCollections.smt2 - <<'SMT' | z3 -in
(declare-const before OCBook)
(declare-const src Int)
(declare-const dst Int)
(declare-const totals OCTotals)
(define-fun limit () Int 18446744073709551616)
(assert (and (distinct src dst) (<= 0 src) (< src limit) (<= 0 dst) (< dst limit)
             (ocHas before src) (not (ocHas before dst))
             (< 0 (ocBalance before src)) (< (ocBalance before src) limit)))
(check-sat)
(define-fun midway () OCBook (ocWriteRow before src OCEmpty))
(define-fun after () OCBook (ocWriteRow midway dst (ocRead before src)))
(define-fun updated () OCTotals
  (ocAdjust (ocAdjust totals before midway src limit) midway after dst limit))
(assert (not (and (not (ocHas after src)) (= (ocRead after dst) (ocRead before src))
                  (= (ocSet after) (ocSet before)) (= updated totals))))
(check-sat)
SMT
```

For an owner with a cached summary, also check that the plan writes exactly
`updated` and that the initial summary matches the initial rows. Check every
writer that can bypass this decision, including timers and lifecycle code.
Separate authorization, replay, dispatch, trap and peer obligations remain.

### Update a balance map and its funded-account set

The [ledger fixture](../../proofs/owner-collections/ledger.rs) gives each
private owner a `(Map<u64, u64>, Set<u64>)`. The owner supplies two functions.
`decide` reads the real collections and returns a move-only plan or a refusal.
`apply` consumes the plan and updates the same collections. Neither receives
a Store binding or another owner's memory.

```rust
type Transfer = (u64, u64, u64);
struct Plan {
    from: u64,
    to: u64,
    remaining: u64,
    credited: u64,
    newly_funded: bool,
}

// For an owner whose changes must be recorded, pass this reducer to dispatch.
let reducer = recorded::<Transfers, _>(reducer::pure(view, decide, apply));

// For a separate, unlogged owner with the same rules.
let local = reducer::pure(other_view, decide, apply);
let outcome = reducer::dispatch(&action, &local)?;
```

Use [Rechain dispatch](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs)
for a recorded owner. Keep its writes behind that authority. The unlogged
[Store transition](../../../cdk-rsx/crates/cdk-rsx-store/src/reducer.rs)
lets an independent owner use the same domain rules without a log entry.

The decision rejects equal accounts, zero amount, insufficient funds and
overflow in that order. On success, `apply` edits a partial debit with
`get_mut`, removes a depleted row and inserts the credit. Only an exhausted
source leaves the set. A destination joins when its prior balance is zero,
including an existing row storing zero. These scalar values need no extra
retirement on Hylix. A transfer followed by the inverse restores every
balance and membership. If the destination originally held a stored zero,
the inverse removes that row. The count of stored rows can change.

Use `ocWriteRow` and `ocWriteMember` to specify a sparse change. For two
keys in the same order in both collections, `ocPair` takes the original
book, both keys, two replacement slots, two membership bits and a Boolean
admission decision. The [ledger model](../../proofs/owner-collections/Ledger.smt2)
specifies each account's business change with `ocFund`. Z3 compares this
specification to both `ocPair` and the optimized edits in `ocApplyPlan`.
The latter comparison requires a consistent funded index at both accounts.
Adapt the business rule when zero rows have a different meaning or a denial
takes precedence.

## What the laws establish

The [19 propositions](../../proofs/owner-collections/claims.smt2) use
arbitrary arrays and keys. Z3 checks that each negation is unsatisfiable.
The first four check refusal, preservation of every other key, map behavior
and membership behavior. A point update leaves the other collection intact.

Fold `ocRow` with `ocPlus` starting at `ocZero` over the keys in `[0,n)`.
This gives the map length, sum of balances and set length for that prefix.
For nonnegative updated key `k`, `ocAdjust` adds the change at `k` exactly
when `k < n`. `PrefixBase` proves that rule at the empty prefix.
`PrefixStep` advances the two folds independently from the inductive
hypothesis at `n` to the relation at `n+1`. Mathematical induction therefore
gives the rule for every finite prefix. At an observed key the two counts
are its insertion ranks. `RankBase` and `RankStep` show that each present
key contributes one to every later rank. The ninth proposition composes two
edits of existing rows with an explicit credit bound.

`PairInstall` compares the conditional point writes to simultaneous array
updates for arbitrary slots and membership bits. Duplicate keys and refusals
must preserve both arrays. The nine ledger propositions check admission,
refusal precedence, every other key, the funded index, exact rows, agreement
with `ocPair` and `ocApplyPlan`, total supply and the inverse transfer.
The balance proof uses the unsigned input bounds. The index, plan and inverse
claims require consistent initial membership at the keys where they use it.

Eleven satisfiable witnesses exercise the operations, including a full-width
transfer, a partial debit with unchanged membership, overflow and the
distinction between an absent row and a stored zero. Each of 17 mutations
must yield a counterexample to its designated law. Examples include a write
through duplicate keys, a wrong partial debit, failure to index a funded
stored zero, ignoring overflow and claiming exact row restoration.

## Compare both storage engines

From the repository root, use a private Cargo home with the locked dependencies
cached, the pinned Rust compiler and the exact Z3 binary identified in the
runner. The model-only command above records the local binary digest and
requires the same Z3 version.

```sh
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 -B verification/tools/owner_collections.py check --output "$scratch/owner-native"
python3 -B tests/verification/run.py test_owner_collections
```

The root task is `downstream:owner-collections`. The runner checks the
[SDK source and compiler pins](sdk-contracts.md) and builds a separate
[native owner](../../proofs/owner-collections/native.rs) against those
locked dependencies. The [Nyxus wrappers](../../../cdk-rsx/crates/cdk-rsx-collections/src/nyxus/collections.rs)
use the native standard library's B-trees with the Nyxus allocator.
The [Hylix trees](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs)
use an Arena over VecMemory. After every Hylix point step, the test decodes the
carriers and reopens the Arena from its bytes before reading the result.

Each engine gets 55,296 one-step cases. Three unsigned keys, zero, a key
above the signed maximum and the unsigned maximum, each start with four
possible slots and two independent membership states. The fixture tries
every combination with zero or 40 fixed neighbors, seeded in descending
order. Each of the three keys gets nine operations under both admission
values. Inserts and edits use zero, one and the unsigned maximum.

The independent array oracle checks replies and the complete logical
poststate. All 43 keys, lengths and ordered iterators are checked before
and after each change. Two extra writes hidden behind refusals change a
neighbor or move a membership while preserving lengths. The observer
must detect both. After those checks the runner compares all 432 distinct
point observations **per engine** against `ocApply` and `ocReply`, leaving
the other keys symbolic. A changed observed value on refusal must make
that comparison fail.

### Compare Rechain and unlogged Store transitions to the ledger model

The same native consumer links Store and Rechain from the pinned workspace,
including its local `ic-certification` override. It seeds two independent
owners on a single actor, then dispatches the same request separately to
each. A fresh installation repeats the request through the unlogged Store
path. Each run uses four possible slots at three keys, the corresponding
funded membership, both neighbor populations, all nine ordered key pairs
and amounts 0, 1, `u64::MAX - 1` and `u64::MAX`. This yields 4,608 requests
per engine per path. Each success triggers an inverse transfer in a fresh frame.

After each transition, including refusals and inverse transfers, native reads
check the sibling owner, lengths, all 43 candidate keys, ordered iteration
and either the exact recorded action payloads or an empty history. Both paths
must agree on the result and complete poststate. The checker verifies the
full case inventory before comparing the first request's observed result and all
three variable rows and memberships to `ocStatus` and `ocTransfer` in Z3.
The native inverse check compares the entire book against the normalized
prestate described in `LedgerRoundTrip`. Only the single-operation Hylix
fixture reopens the arena.

The runner also requires three independent mismatches on each engine.
Reversing two equally funded accounts in the decision moves funds in the
wrong direction while conserving supply. Keeping the old set makes the
balances correct and the index stale. Writing a bystander's balance before
a refused dispatch leaves history unchanged. Look under
`native.engines.<engine>.ledger` in `summary.json` for the outcome counts,
inverse transfers and controls.

Successful allocation, the compiler, the standard library, the solver and
the host memory provider remain trusted. This check covers native `u64`
ordering and values, two seeded tree shapes per logical state and the
specified operations. General B-tree refinement, arbitrary histories, other
comparators and application-specific plans, allocator correctness, authorization,
Wasm, rollback and upgrades remain open. The separate [packed-node proof](packed-nodes-batch11.md)
covers selected byte movements with different codec widths.
