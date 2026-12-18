# Check real inputs against the proved transition

[Induction](induction.md) can prove that every permitted payment conserves
credit even when the relation accidentally omits some payments.
[Graph comparison](reducer-graph.md) can match Rust and TLA+ while both
still allow a payment missing from that relation. Run `cdk-rsx model steps`
to check the actual amounts, states and responses across those results.

## Try a payment between two owners

Use a fresh directory, the [pinned TLC jar](async-delivery.md#run-the-checks)
in `$jar`, Rust, Python 3.11 or newer, Java and 64-bit Z3 4.15.4. The
[Bank fixture](../../proofs/reducer-graph/Bank.tla) has two writers, an
untouched neighbor and a log with room for two payments.

```sh
cdk-rsx model export --target portable kit
g="$PWD/kit/verification/proofs/reducer-graph"
cp "$g/Bank.tla" .
CDK_RSX_GRAPH_HELPER="$g/reducer_graph.rs" rustc --edition=2024 "$g/bank.rs" -o bank

cat > project.py <<'PY'
ABSTRACTIONS = ['Only the length of the payment log appears in State.',
                'Busy and trap simulate a plan that was never applied.']

def state(v):
    cash, escrow, neighbor, *payments = v
    return f'(Book {cash} {escrow} {neighbor} {len(payments)})'

def project(row):
    amount, mode = row['action']
    reply = [1] if amount == 0 else [2] if amount > row['before'][0] else []
    return dict(projection='bank', operation='pay', reply=reply,
                before=state(row['before']), after=state(row['after']),
                actions=[f'(Send {amount} {mode})'],
                cases=['Pay' if row['kind'] == 'commit' else 'NoMove'])
PY

cdk-rsx model compare --target portable --model Bank.tla --tlc-jar "$jar" \
  --input project.py --input "$g/bank.rs" --input "$g/reducer_graph.rs" \
  --input bank --require-outcome commit --require-outcome refusal \
  --out-dir graph -- ./bank
```

The adapter predicts replies from the input. The business model uses
mathematical integers. It requires the neighboring balance to stay at seven
and a successful payment to credit exactly what it debits.

```sh
cat > bank.smt2 <<'SMT'
(declare-datatype State ((Book (cash Int) (held Int) (neighbor Int) (depth Int))))
(declare-datatype Action ((Send (amount Int) (mode Int))))
(define-fun Initial ((s State)) Bool (= s (Book 3 0 7 0)))
(define-fun Safety ((s State)) Bool
  (and (>= (cash s) 0) (>= (held s) 0) (= (+ (cash s) (held s)) 3)))
(define-fun Invariant ((s State)) Bool
  (and (Safety s) (<= 0 (depth s) 2)))
(define-fun Frame ((s State)) Bool (= (neighbor s) 7))
(define-fun Pay ((s State) (a Action) (t State)) Bool
  (and (< 0 (amount a)) (<= (amount a) (cash s))
       (= (mode a) 0) (< (depth s) 2)))
(define-fun NoMove ((s State) (a Action) (t State)) Bool (not (Pay s a t)))
(define-fun Balanced ((s State) (a Action) (t State)) Bool
  (= (- (cash s) (cash t)) (- (held t) (held s))))
(define-fun Next ((s State) (a Action) (t State)) Bool
  (ite (Pay s a t)
    (and true (= t (Book (- (cash s) (amount a)) (+ (held s) (amount a))
                         (neighbor s) (+ (depth s) 1))))
    (= t s)))
SMT

prove_bank() {
  cdk-rsx model induct --target portable --model "$1.smt2" --component Frame \
    --case Pay --case NoMove --guarantee Balanced --out-dir "$1-proof"
}
check_bank() {
  cdk-rsx model steps --target portable --comparison graph/report.json \
    --adapter project.py --induction "$1-proof/result.json" \
    --require-case Pay --out-dir "$1-check"
}
prove_bank bank
check_bank bank
```

Expect 105 checked native edges with six commits, 84 refusals, six
simulated traps and nine busy outcomes. For a negative control change
only the relation so it omits successful payments of two credits.
Induction still passes. The observed payment must fail the step check.

```sh
sed 's/(and true /(and (distinct (amount a) 2) /' bank.smt2 > missing.smt2
prove_bank missing
if check_bank missing; then exit 1; fi
python3 - <<'PY'
import json
with open('missing-check/result.json') as f:
    result = json.load(f)
assert result['status'] == 'refuted'
edge = result['incompatiblePrefixEndsAt']['row']
assert edge['kind'] == 'commit' and edge['action'] == [2, 0]
PY
```

## Bind your own observations

1. Decide which business facts survive projection. Define `State`, `Action`,
   `Initial`, `Next`, `Invariant`, `Safety` and any components, cases and
   guarantees in SMT-LIB. Run `model induct`. For input completeness add
   [an independent enabled domain](induction.md). A step check alone covers
   only observed inputs.
2. Write an application Python adapter with `ABSTRACTIONS` and
   `project(row)`. Include it and any helpers with `--input` in
   `model compare`. For [installed comparison](reducer-graph.md) also
   include those sources in the build. Keep both result directories, the
   original files and the solver in place.
3. Pass the final comparison's `report.json` and the successful induction's
   `result.json` to `model steps`. Select the comparison target and the same
   optional standards. For an IC comparison and a portable theorem, explain
   the mapping explicitly, for example
   `--boundary "Observed token units only. Ledger finality is external."`
   This records a reviewed assumption. It adds no platform guarantees.
4. Require the highest-risk cases, inspect the projected inputs, and run a
   negative control that leaves the induction successful. Change the
   adapter or a pinned application input only before regenerating its graph.

The checker passes `{before, action, kind, reply, after}` from every matched
native edge to the adapter once. The four vectors contain signed integer
coordinates. Identical edges on the installed path reuse that mapping,
including repeated calls. Return one of the following.

| Return | Meaning |
| --- | --- |
| `projection`, `operation`, `before`, `after`, `actions`, `reply` | Give names for reporting, exact SMT-LIB state terms, an ordered array of SMT-LIB action terms and the predicted reply vector. Derive replies independently from the prestate and request. |
| Same fields plus `cases` | Each element names an induction `--case` predicate or is `None`. Each named predicate must hold on that very action and its adjacent states. |
| Same fields with `actions=[]` and `stutter="reason"` | Require an unchanged observation and the same projected term. No `Next` is claimed. Use this for a refusal outside the modeled action domain. |
| Only `exclude="reason"` | Count the row as outside the claim. An installed selection must be one contiguous interval. |

Use `ABSTRACTIONS` to list missing evidence, aggregation, reconstructed
inputs or effects omitted from the SMT model. Use an empty list when no
abstractions are known. Supply concrete action fields, including amounts,
identities, modes and versions where relevant. A symbolic constant is an
existential choice shared across the query. It cannot establish that the
application used a particular value. Keep the names and rendering of a
projected state consistent each time the raw state occurs.

For example, one public operation can map to
`actions=['(Exit 90)', 'Send', 'Lost']`. The checker introduces two fresh
intermediate states. It asserts the proved `Next` three times, each time
with the supplied action, the preceding state and the successor. Each
intermediate state must satisfy the joint invariant and safety predicates.
Every substep must satisfy all proved guarantees. The final state is the
exact observed projection and becomes the next installed input. A
satisfying result shows such a decomposition exists. Observing only the
endpoints cannot establish which hidden events actually occurred.

By default, the selected native graph must connect to the graph's initial
state and an installed history must start at its first row. The checker
asserts `Initial` there. If setup is outside the theorem, record why those
rows are excluded and pass `--entry invariant`. This checks membership in
the joint invariant at entry. It makes no claim of reachability from
`Initial`. In either mode, each phase must include a selected commit with
actions. Every `--require-case` needs a witnessed action on a selected
commit in each phase. A native edge alone cannot fill an installed gap.

## Read the evidence

The [checker](../../tools/step_check.py) reconstructs the native graph
from the TLC and Rust output and checks the matched rows against it. It
also replays the order, frame and replies in an installed receipt when
present. It validates input digests, the adapter, the pinned solver and
induction evidence, then reruns the induction. Keep the original result
trees intact. A new build, relocated input or changed solver needs fresh
evidence.

Inspect `projection.ndjson` for the one-based row numbers, source inputs,
terms and exclusions. In `result.json`, `phases` separates installed and
native counts. The solver checks all selected observations together in
one context with installed rows first. Each query and answer is retained
with its digest.

- `bounded` means the joint query was satisfiable.
- `refuted` identifies the first incompatible extension of the prefix in
  `incompatiblePrefixEndsAt`. Earlier constraints can contribute to the
  failure. Check the adapter, proposed intermediate actions and theorem
  before attributing a defect to Rust.
- `unresolved` covers missing prerequisites, malformed evidence, stale
  files, invalid projections, absent cases and inconclusive solver results.

This local evidence always has `importable: false`. Use trusted comparison
results and reviewed Python code. A digest detects drift but cannot
authenticate fabricated inputs. The checker runs the adapter as local
application code and trusts its field interpretation. It does not rebuild
or reinstall the canister, establish completeness of hidden state, prove
all schedules or extend the induction theorem to arbitrary Wasm executions.
