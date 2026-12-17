# Check a Rust reducer against its TLA+ design

Use `cdk-rsx model compare` to check a **finite deterministic** reducer. The
[checker](../../tools/reducer_graph.py) asks TLC and a fresh native process to
independently enumerate every supplied action in each reachable projected
state. It compares argument values, outcome, reply **and** next state.
Two actions that both leave state unchanged can still disagree on who was
refused and why.

## Try the included example

With Python 3.11 or newer, Rust, Java and the [pinned TLC jar](async-delivery.md#run-the-checks),
set `jar` to the jar's path and run the following in a fresh directory.

```sh
cdk-rsx model compare --example --tlc-jar "$jar" --out-dir result
```

[Bank.tla](../../proofs/reducer-graph/Bank.tla) uses the
[Rechain model](../../proofs/app-kit/Rechain.tla) to move three credits from
cash into escrow. Cash and escrow have separate reducers. A third balance
must never change. The two-entry history must replay, and a business refusal
must win over a full history. The [Rust fixture](../../proofs/reducer-graph/bank.rs)
simulates a failed admission and a trap by leaving the plan unapplied.
An actual callback or listener trap requires a separate
[installed check](installed-apps.md#check-a-private-owner).

The example checks 7 states and 15 actions, for 105 transitions. Four
separate native variants must disagree with the model. They credit an extra
unit, write a neighboring balance on refusal, exchange action labels or
return the wrong error. Read `result/report.json` for the first differing
input and its prefix in each variant. A compiler failure cannot satisfy
a negative control.

## Check nested private owners

The [road register](../../../tests/canisters/nested-owner/README.md)
dispatches one notice to a serial counter and two private children.
One child counts closures. The other maintains an Ashroot table with a
unique road and a required zone. A local display preference lives with
the count and has its own unlogged Store transition.

Run both tasks with the [prepared harness](../../../docs/testing.md).

```sh
python3 tools/test.py run --task tla:nested-owner --task downstream:nested-owner \
  --cargo-home tmp/dependencies
```

The [finite model](../../proofs/nested-owner/Nested.tla) tries three
serials, two roads, two valid zones, one missing zone and both settings.
Its 20 actions at each of 74 reachable states produce 220 commits and
1,260 refusals. The [native test](../../proofs/nested-owner/nested.rs)
reopens child links and reads the serial, count, preference, rows, both
indexes and original recorded actions. It compares all of them and the
reply on each step. The [runner](../../tools/nested_owner.py) also changes
one line of the private counter in a disposable copy. Enabling compact
display and then publishing the first notice must expose a count of two
where the model expects one. The history cannot explain this difference.
Separate model checks at each state test that a late child refusal and
a trap during a preference change preserve all local memory. Those
two checks exercise the kit's unlogged rules only.
The native harness also runs the same Store tree on an independently
initialized owner without history. Both routes must agree on every
business response, row, index and local value when recording has room.
Separate compile controls require the parent to be denied the directory
key and the caller to be denied the raw tree. These test specific privacy
boundaries. They cannot detect every writer a service might expose.

The [installed scenario](../../../tests/pocketic/nested-owner/rehearse.mjs)
separately checks refusal order, rollback after a listener trap, certified
tips and the 64-record limit. It replays nine original payloads on a
fresh canister, where compact display stays off. A same-image KEEP on the
source preserves the setting. The two chains have different identities.
This tests selected executions and does not establish a general theorem
about Ashroot, migration, arbitrary writers or native to Wasm translation.

## Bind an application

Start with the same pure reducer operators you use in your
[design](app-kit.md). Put the following seven operators in a concrete module,
for example `proof/Votes.tla`. Bind constants inside the module. Keep
`VARIABLES` in a separate design module that extends this one. The runner
supplies `INIT`, `NEXT` and the invariant, with no user state constraints.
Pass additional application modules with repeated `--module path/to/Rules.tla`.
Shared IC, Reactor, Takt and Rechain modules come from the packaged kit.

| Operator | Contract |
| --- | --- |
| `GraphInitial` | One initial state, including all participating owners |
| `GraphActions` | One finite set of actions, including invalid requests |
| `GraphStep(s, a)` | Total deterministic function returning a record with `state` and `kind`. It can return `R!Dispatch(...)` directly. |
| `GraphInvariant(s)` | Business predicate checked at installation and every reachable state |
| `GraphLabel(a)` | Distinct label for each complete action including arguments and caller class |
| `GraphProject(s)` | Lossless coordinates for the reachable model states |
| `GraphResult(r)` | Reply coordinates including any observable refusal reason or result |

Use flat tuples of signed 32-bit integers for the three coordinate operators.
Only the reply tuple may be empty. Choose a stable order for keys, distinguish
absence from zero, and encode wider values in bounded limbs. Use the same
coordinate contract in Rust. For example, `<<1, motion, voter>>` could mean
vote and `<<2, voter>>` could mean revoke. Include the approval sets and
counts for *both* motions when checking a change to just one.

The four outcomes are `"commit"`, `"refusal"`, `"busy"` and `"trap"`. Only a
commit may change modeled state. The default `--min-states 2` requires a
reachable state change. Raise the minimum to catch a shrinking exploration.
For an intentionally frozen account use `--min-states 1 --require-outcome refusal`.
Every declared action still has to match its reply and unchanged state.
Use `--require-outcome refusal` for a fallible reducer. Repeat the flag for
each other outcome that must occur. The packaged bank requires all four.
An infallible reducer can omit the refusal requirement. An unexpected panic
in Rust fails the run. Never catch a
native Store panic and continue on the damaged image.

In a test module of the app crate, gate the helper behind a dedicated
Cargo feature, for example `graph = []`. The checker sets
`CDK_RSX_GRAPH_HELPER` for the command after `--`. Keep that feature off for
normal builds and standalone tests that lack the helper.

```rust,ignore
#[cfg(all(test, feature = "graph"))]
mod proof {
    use super::*;
    mod graph {
        include!(env!("CDK_RSX_GRAPH_HELPER"));
    }

    #[test]
    fn actual_graph() {
        graph::explore(
            fresh_owner, &actions(), label, readback,
            |app, action| match app.dispatch(action).expect("owner failure") {
                Ok(id) => (graph::Outcome::Commit, vec![i32::try_from(id).unwrap()]),
                Err(Refusal::Full) => (graph::Outcome::Busy, vec![]),
                Err(Refusal::Duplicate) => (graph::Outcome::Refusal, vec![1]),
            },
        );
    }
}
```

Supply the five app-specific pieces shown above. `fresh_owner()` creates a
fresh native instance. `actions()` generates the input domain independently
of TLC. `label(&action)` and `readback(&owner)` return `Vec<i32>`. The last
closure calls the implementation and encodes its actual reply. Use the
application's own result type. Exercise the real dispatch or local Store
transition. Read selectors that include unrelated entries. Deriving the
expected result from the reducer's own plan can hide a wrong-key write.

```sh
cdk-rsx model compare --model proof/Votes.tla --tlc-jar "$jar" \
  --input src/votes/reducer.rs --input Cargo.lock \
  --out-dir result-votes -- cargo test --locked --offline --features graph \
  --lib proof::actual_graph
```

The native command runs in the current working directory. Run only trusted
commands and specifications. Use a fresh output directory for each check.
The output includes actual observable states, inputs and replies.
Each optional `--input` records one more application file, for example a
reducer, a projection, the native test or a lockfile. The runner compares
file hashes before and after execution and rejects missing or duplicate
paths. It trusts the caller to identify relevant inputs.

## Interpret the result

- **Bounded** means the two projected graphs agree, including the initial
  state, every label, all outcomes and replies, and every destination.
  The checker requires exactly one row per state and action, a drained
  TLC queue and a complete native run. Duplicate labels, missing transitions,
  extra disconnected states and aliases in the reachable model fail. Track
  `graphSha256` to see when the normalized projected graph changes across runs.
- **Refuted** identifies a different initial projection or a mismatching
  transition. In `counterexample`, replay the actions in `prefix`, then apply
  `action` at `before` and compare the `expected` and `observed` records.
  Initial mismatches instead provide `expectedInitial` and `observedInitial`.
- **Unresolved** covers mismatched action domains, failed commands and
  incomplete evidence. Inspect `tlc.log` and `native.log`. A partial graph
  diagnostic can pinpoint an earlier bad write before a Rust assertion.

The [native helper](../../proofs/reducer-graph/reducer_graph.rs) reconstructs
one representative prefix for each projected state. Different hidden state
or histories with the same projection can behave differently in the future.
Include any such fields in the projection or separately establish their
irrelevance. The native command and observation functions are trusted.
The report records model and helper hashes and the command. Packaged inputs
use stable `verification/` names and application modules retain resolved paths.
The comparison does not
authenticate the app's Cargo source closure, establish reducer purity,
prove arbitrary histories or connect native code to installed Wasm.
Results remain `importable: false`. Pair these checks with
[installed observations](installed-apps.md#check-the-calls-against-tla)
and independently review other writers and authentication.
