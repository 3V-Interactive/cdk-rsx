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

## Define the application

Keep the files in the app. Repeat `--module` in dependency order, followed
by one model. Choose your own sorts, action cases, relations and data
structures. `State` and `Action` may be datatypes or sort aliases. Use
`define-fun` for these Boolean predicates with the indicated argument sorts.

| Predicate | Meaning |
| --- | --- |
| `Initial(State)` | Every admitted starting state, including reopened states if claimed |
| `Next(State, Action, State)` | Every modeled transition, including refusals and interleavings |
| `Invariant(State)` | Facts needed to establish safety again after one arbitrary step |
| `Safety(State)` | The property the user relies on |
| Each requested cover `NAME(State, Action, State)` | An example of a particular step that should be possible |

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

## Read the evidence

Each obligation runs in a fresh Z3 process with a 20-second solver limit.
The table uses `s`, `a` and `t` for the arbitrary state, action and successor.

| Obligation | Formula checked | Required answer |
| --- | --- | --- |
| Initial population | `Initial(s)` | sat |
| Initial transition | `Initial(s) ∧ Next(s,a,t)` | sat |
| Base counterexample | `Initial(s) ∧ ¬Invariant(s)` | unsat |
| Preservation counterexample | `Invariant(s) ∧ Next(s,a,t) ∧ ¬Invariant(t)` | unsat |
| Consequence counterexample | `Invariant(s) ∧ ¬Safety(s)` | unsat |
| `--cover NAME` or `--cover initial:NAME` | `Initial(s) ∧ Next(s,a,t) ∧ NAME(s,a,t)` | sat |
| `--cover invariant:NAME` | `Invariant(s) ∧ Next(s,a,t) ∧ NAME(s,a,t)` | sat |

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

* `inductive` means all obligations passed for this model.
* `refuted` identifies failed obligations, including empty populations or
  impossible covers. These do not all imply a safety violation.
* `error` indicates an invalid input, changed source, timeout, unknown answer
  or solver failure. Both error and refutation return a nonzero exit code.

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
stuck system, bad initial balance, overpayment, lost index update and a false
safety claim with a shadowed negation operator.
