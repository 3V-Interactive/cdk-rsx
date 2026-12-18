# Prove safety over arbitrary finite histories

Use `cdk-rsx model induct` when you can state why one step preserves an
application invariant. The [runner](../../tools/induct.py) asks Z3 about an
arbitrary prestate, action and successor. It does not enumerate histories.
A successful check covers every finite prefix of the supplied transition
system, including histories longer than a bounded scenario.

## Run the examples

Install 64-bit Z3 4.15.4 on `PATH` and use a fresh output directory for each
run. No Python solver bindings are required. The same models work with the
portable and IC kits. The selected kit appears as `target` in `result.json`.
Selecting a target alone adds no platform rules.

```sh
cdk-rsx model export --target portable kit
proofs=kit/verification/proofs
cdk-rsx model induct --target portable \
  --module "$proofs/induction/Escrow.smt2" \
  --model "$proofs/induction/Settlement.smt2" \
  --cover Reserve --cover Refuse \
  --cover invariant:Complete --cover invariant:Uncertain \
  --out-dir tmp/settlement

cdk-rsx model induct --target portable \
  --module "$proofs/owner-collections/OwnerCollections.smt2" \
  --model "$proofs/induction/IndexedOwner.smt2" \
  --cover StoredZero --cover invariant:Clear \
  --out-dir tmp/indexed-owner
```

[Escrow](../../proofs/induction/Escrow.smt2) accepts a positive initial
deposit of any size. One settlement can hold funds at a time. An unknown
outcome keeps the reservation. A definitive reply for its ticket can settle
or release it. [Settlement](../../proofs/induction/Settlement.smt2) proves
that paid plus held funds never exceed the deposit. Its stronger invariant
accounts for all three nonnegative buckets. Without that accounting,
a prestate could have an arbitrarily large available balance and still
satisfy the spending limit before the next reservation.

The proof concerns local books. It assumes the app has classified and
authenticated definitive replies correctly. It does not prove a peer paid
once, responded, supplied reliable evidence or preserved its receipts.
Amounts and tickets use mathematical integers. Include explicit overflow
checks or bit vectors for machine arithmetic.

[IndexedOwner](../../proofs/induction/IndexedOwner.smt2) uses the exported
[Map and Set definitions](../../proofs/owner-collections/OwnerCollections.smt2).
For every integer key, the index contains the key exactly when the balance
is positive. Setting a balance to zero leaves a stored row outside the
index. An inadmissible update leaves both structures unchanged. The proof
covers these mathematical operations. See the [collection checks](../../tools/owner_collections.py)
for independent comparisons with native operations.

## Reuse the nested owner index

Use the [index library](../../proofs/owner-collections/OwnerIndex.smt2)
after `OwnerCollections.smt2`. Both files leave the application free to
define its own `State`, `Action` and update algorithm. For example, an app
can project two private owners into an `OCBook` with `books`, then check
this relation with `--guarantee IndexStep` on its balance changes.

```smt2
(define-fun IndexStep ((s State) (a Action) (t State)) Bool
  (=> (isBalanceChange a)
      (oiAgrees (books s) (books t) (account a) (newAmount a)
                (open s) (expectedRow a) (expectedMember a) (reply t))))
```

Replace the projection names with the app's own definitions. Keep `Next`
independent. Cover both acceptance and rejection, and check other actions
that can change either owner. `oiAgrees` requires a nonnegative amount and
the first matching reply code. A closed gate returns 1, a stale row returns
2, and stale membership returns 3. Every refusal preserves the entire book.
Reply 0 writes the amount, adjusts membership and preserves every other key.
Distinguish `OCEmpty` from `(OCValue 0)` in both the selector and the action.

To reproduce the [reference adapter](../../proofs/induction/OwnerIndexContract.smt2)
with the exported kit, run

```sh
cdk-rsx model induct --target portable \
  --module "$proofs/owner-collections/OwnerCollections.smt2" \
  --module "$proofs/owner-collections/OwnerIndex.smt2" \
  --module "$proofs/induction/IndexedOwner.smt2" \
  --model "$proofs/induction/OwnerIndexContract.smt2" \
  --enabled Enabled --successor Expected --guarantee Exact --guarantee Admission \
  --cover StoredZero --cover Denied --path Fund,Clear --out-dir tmp/owner-index
```

The adapter checks every successor against independent array updates and
checks the three owner decisions against the abstract admission bit. It
also witnesses a positive balance followed by a clear. In a built app with
Store and Collections, add `--require owner-index` to `cdk-rsx proof contracts`
for a fresh comparison with actual nested Store dispatches. That finite
sample cannot extend the mathematical theorem to arbitrary Rust executions.

## Compose owners and peer effects

The [custody example](../../proofs/induction/Custody.smt2) combines two
users' spendable balances with a peer that may already have paid a
withdrawal while the local book still holds the funds. A callback can
trap. Other transfers can proceed while the original receipt is missing.

```sh
cdk-rsx model induct --target portable \
  --model "$proofs/induction/Custody.smt2" \
  --component Books --component Backing \
  --case LocalStep --case PeerStep --case ReplyStep \
  --guarantee AuthorizedPay --guarantee ExactReceipt \
  --path Reserve,Commit,Lost,Interleave,LateReceipt,Reserve,StaleReceipt \
  --out-dir tmp/custody
```

1. Define one `Next` relation for the joint state. Include every actor
   that can change a shared balance, release a hold or publish evidence.
   Keep independent IC messages separate. Preserve unchanged fields
   explicitly. In the example only the peer can change actual payouts.
2. Keep the ticket protocol in `Invariant`. Give each additional state
   predicate its own `--component`. `Books` accounts for available, reserved
   and settled amounts. `Backing` accounts for peer payments, fees and
   the gap between a committed payment and its local acknowledgement.
3. Optionally split the work with `--case`. Each case selects transitions
   from the same `Next`. Each must admit a step from the joint invariant
   and together they must cover every such step. Overlap is allowed.
   Omitting recovery from the cases fails `coverage`. Omitting it from
   `Next` itself requires [an independent domain](#check-for-missing-inputs),
   a recovery path or comparison against the implementation.
4. Require transition properties with `--guarantee`. Paying the wrong
   recipient can preserve every total. `AuthorizedPay` checks the
   sender's debit, which owner can change and the actual beneficiary.
   The example has two users. For more users, also require unchanged
   balances for every uninvolved account. `ExactReceipt` checks the
   evidence used to clear a pending payout, including on recovery.
5. Use `--path` to witness a specific sequence from initialization. The
   example pays Alice, loses the callback, processes Bob's transfer,
   reconciles the first payout and refuses the old receipt for a second
   withdrawal of the same amount. Try `--path Reserve,LateReceipt` alone
   in fresh output. No payment has happened yet, so the path must fail.

The peer here charges a fixed fee of one, has one private monotone ticket
lane and retains its latest receipt. Authentication is a premise. An
ICRC ledger can have a finite deduplication window, changing fees and
archived blocks. Model the actual provider rules and check them against
installed transactions before applying a claim to a ledger integration.

## Define the application

Keep the files in the app. Repeat `--module` in dependency order, followed
by one model. Choose your own sorts, action cases, relations and data
structures. `State` and `Action` may be datatypes or sort aliases. Use
`define-fun` for these functions. They return `Bool` unless specified.

| Predicate | Meaning |
| --- | --- |
| `Initial(State)` | Every admitted starting state, including reopened states if claimed |
| `Next(State, Action, State)` | Every modeled transition, including refusals and interleavings |
| `Invariant(State)` | Facts needed to establish safety again after one arbitrary step |
| `Safety(State)` | The property the user relies on |
| Each requested cover `NAME(State, Action, State)` | An example of a particular step that should be possible |
| `--component NAME` | `NAME(State)` strengthens the joint invariant |
| `--case NAME` | `NAME(State, Action, State)` selects a group of steps to check |
| `--enabled NAME` | `NAME(State, Action)` identifies inputs that must have a successor |
| `--successor NAME` | `NAME(State, Action)` returns a required successor of sort `State`. Requires `--enabled` |
| `--guarantee NAME` | `NAME(State, Action, State)` must hold on every modeled step from the joint invariant |
| `--path First,Second` | One initial execution with one step per named three-argument predicate, in order |

For an asynchronous workflow, split the send, response, trap, cleanup and
reconciliation into their actual atomic turns. Represent a pending attempt
in the state. Include stale replies, failure paths and other owners' allowed
steps. Use a history field when the property depends on a past event.

Input supports `declare-sort`, `define-sort`, `declare-datatype`,
`declare-datatypes`, `declare-const`, `declare-fun` and `define-fun`.
Use nonrecursive definitions. The runner owns assertions and solver commands.
It rejects includes, solver settings, raw assertions, recursive definitions
and the reserved `rsxInduct_` namespace. Free constants and uninterpreted
functions have no hidden axioms. The universal checks range over all their
interpretations. Encode changing values in the state.

## Check for missing inputs

A transfer model could omit every request for 17 units and still balance
on all remaining steps. Supply `--enabled` with the input domain from the
application contract. Include requests that should reach a business
refusal. For example, the [ledger](../../proofs/owner-collections/HistoryLedger.smt2)
admits every triple of unsigned 64-bit values, even a zero amount or an
overdraft. It uses a separate reference transfer to calculate the required
outcome of a send.

```sh
p=kit/verification/proofs/owner-collections
cdk-rsx model induct --target portable \
  --module "$p/OwnerCollections.smt2" --module "$p/Ledger.smt2" \
  --model "$p/HistoryLedger.smt2" --enabled Enabled --successor Expected \
  --guarantee MatchesTransfer --out-dir tmp/transfer-inputs
```

For nondeterministic protocols, `--enabled` alone requires at least one
possible successor per selected input. Add `--successor` when a particular
outcome must be among those allowed. The checker still permits other
outcomes. To enforce determinism, also pass `--guarantee Exact` with a
predicate such as

```smt2
(define-fun Exact ((s State) (a Action) (t State)) Bool
  (=> (Enabled s a) (= t (Expected s a))))
```

The runner rejects references to `Next` from the domain or reference
function, including references through earlier helper definitions. This
check compares symbol names. Avoid reusing `Next` or the name of a helper
that calls it as a local binding in either definition or its dependencies.
The runner cannot detect a missing operation copied into both specifications.
Review shared helpers and check each important input class with an
initial witness or a path. A nonempty domain alone can miss an entire
operation family. Compare the model with the application entry points.

## Read the evidence

Each obligation runs in a fresh Z3 process with a 20-second solver limit.
The table uses `s`, `a` and `t` for the arbitrary state, action and successor.

| Obligation | Formula checked | Required answer |
| --- | --- | --- |
| Initial population | `Initial(s)` | sat |
| Initial transition | `Initial(s) ∧ Next(s,a,t)` | sat |
| Base counterexample | `Initial(s) ∧ ¬Invariant(s)` | unsat |
| `enabled` | `Invariant(s) ∧ Enabled(s,a)` | sat |
| `inputCoverage` | `Invariant(s) ∧ Enabled(s,a) ∧ ¬∃t. Next(s,a,t)` | unsat |
| `expectedSuccessor` | `Invariant(s) ∧ Enabled(s,a) ∧ Next(s,a,t) ∧ ¬Next(s,a,Expected(s,a))` | unsat |
| Preservation counterexample | `Invariant(s) ∧ Next(s,a,t) ∧ ¬Invariant(t)` | unsat |
| Consequence counterexample | `Invariant(s) ∧ ¬Safety(s)` | unsat |
| `--cover NAME` or `--cover initial:NAME` | `Initial(s) ∧ Next(s,a,t) ∧ NAME(s,a,t)` | sat |
| `--cover invariant:NAME` | `Invariant(s) ∧ Next(s,a,t) ∧ NAME(s,a,t)` | sat |

The first two input checks run with `--enabled`. Only `--successor` adds
`expectedSuccessor`. Splitting the checks distinguishes an absent step
from an existing step with the wrong result. Together they require the
reference successor for every selected input. They leave preservation
and guarantees unrestricted by the domain.

With components, replace `Invariant` in the table with the conjunction
of all components and `Invariant` itself. The base is checked separately
for every conjunct. For each case the runner assumes the joint prestate,
`Next` and the case predicate. It tries to refute each successor conjunct
and each guarantee separately. No proof can assume another component's
postcondition. With no cases, the checks apply to all of `Next` directly.
The runner records the selected names in `composition` and identifies
failures such as `preservation:PeerStep:Backing` or
`guarantee:ReplyStep:ExactReceipt`.

A path query asserts `Initial(s0)`, every `Next(si,ai,si+1)` and the
corresponding step predicates together in one solver invocation. The
successor of one step is the prestate of the next. Repeated predicates
are allowed. Inspect `rsxInduct_post`, `rsxInduct_post2` and later states
in the witness. Each path is existential. Use an invariant or a guarantee
for claims about all executions.

An initial transition can be a refusal or a self-loop. Require concrete
success and failure covers. Each witness is existential and can choose
different parameters. Only the initial covers guarantee a step directly
from an initial state. For a later event, add a reachable prefix to that
cover, as `Clear` does in the index example.

```smt2
(define-fun Clear ((s State) (a Action) (t State)) Bool
  (and (exists ((u State) (first Action)) (and (Initial u) (Next u first s)))
       (ocMember s (key a)) (not (ocMember t (key a)))))
```

This prefix constrains the witness alone. Preservation still checks all
invariant states. A preservation counterexample may start from an unreachable
state. Check a trace from initialization or strengthen the invariant before
concluding that users can trigger the failure.

Open `result.json` in the output directory. It records input order and hashes,
runner and solver identities, the requested covers and each answer. Follow
the `witness` or `counterexample` log to see values of `rsxInduct_pre`,
`rsxInduct_action` and `rsxInduct_post`, followed by the Z3 model. Values
outside an obligation's formula are unconstrained. Each recorded query can
be replayed with `z3 -smt2 FILE`.

### Replay a solver witness

Read `witness.values` or `counterexample.values` relative to the result
directory. Verify its SHA-256 against `valuesSha256` and check its
`obligation`, `querySha256` and `logSha256` against the selected row and
solver files. Check the original model and module hashes as well.
Schema 1 stores the values of sort `State` in `states` and of sort
`Action` in `actions`. Each SMT-LIB list is a JSON array and every atom
is a string. For example, `(Withdraw Alice 18446744073709551615)` becomes
`["Withdraw", "Alice", "18446744073709551615"]`. A negative integer may
appear as `["-", "7"]`. Handle only terms the app understands. Keep the
solver log for interpretations of free functions and model-specific terms.

On a successful path, replay `actions[i]` from `states[i]` and compare
the outcome with `states[i+1]`. Use actual callers and observe the ledger
as well as the app. If a pair of modeled steps finishes before the next
query, compare the observable boundary and record which steps remain
unseen. A counterexample to preservation can start in an unreachable
state. The values for an initial population or consequence check do
not describe a transition. The `enabled` and `inputCoverage` queries record
one prestate and one action. They make no observation of a successor.

* `inductive` means all obligations passed for this model.
* `refuted` identifies failed obligations, including empty populations or
  impossible covers. These do not all imply a safety violation.
* `unresolved` indicates a timeout or unknown solver answer.
* `error` indicates an invalid input, changed source or solver failure.
  Only `inductive` returns a zero exit code.

Results trust Z3 and the supplied model. They establish no liveness,
deadlock freedom, source correspondence, installed Wasm behavior or
completeness of the app's transition relation. Keep the model paired with
[implementation comparisons](../../tools/reducer_graph.py) and [TLA+ scenarios](../../tools/app_kit.py).
The runner marks the report `importable: false`.

## Check the runner in the repository

```sh
python3 -B tests/verification/run.py test_induct
python3 -B verification/proofs/induction/check.py --output tmp/induction
```

The [real solver controls](../../proofs/induction/check.py) require the exact
failed obligations for an impossible initial completion, empty population,
stuck system, omitted lost reply, empty input domain, wrong reference
successor, bad initial balance, overpayment, lost index update and a false
safety claim with a shadowed negation operator.
