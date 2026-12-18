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
cdk-rsx model compare --target portable --example --tlc-jar "$jar" --out-dir result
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
The runner stages sibling `.tla` modules automatically. Use repeated
`--module path/to/Rules.tla` for external modules. An adjacent module
listed explicitly once is staged once. Inspect `stagedModules` to see
what was available and `loadedModules` to see what TLC processed.
Both [proof targets](app-kit.md#choose-a-proof-target) supply Rechain,
owner laws, recovery, Reactor frames and Takt remote rules. Use
`--target portable` for native comparisons without a platform model.
Select `--target ic` for IC modules or a comparison bound to a build.
Check the `target` field in `report.json`.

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

## Compose Rust checks across private owners

Inside `readback`, use the owners' selectors to take a consistent snapshot.
Keep the memory keys and reducer bindings private. Import `graph::Owners`
from the included helper. A leaf can hold a single value with a checked
conversion to `i32` or a typed snapshot with its own encoder. Nest pairs
to match the order of `GraphProject`.

For example, the [nested register](../../proofs/nested-owner/nested.rs)
reads a notice snapshot and decodes the original actions independently.
Its directory encoder includes the rows and both indexes.

```rust,ignore
use graph::Owners;

let totals = (graph::scalar(snap.count), graph::scalar(snap.compact));
let children = (totals, graph::owner(snap.index, directory));
let notices = (graph::scalar(snap.last), children).check(|(last, (_, index))| {
    assert_eq!(*last, index.rows.last().map_or(0, |row| row.0));
});
(notices, graph::owner(actions, rows))
    .check(|((_, (_, index)), history)| assert_eq!(&index.rows, history))
    .project()
```

`check` runs an assertion on a reference to the typed leaf or subtree.
The parent receives those same values. A child can check private fields
inside its test module and return `impl graph::Owners<Snapshot = usize>`
to share just a count for joint assertions. `project()` concatenates the
encoded coordinates from left to right without adding separators. Use
lengths or unambiguous delimiters between variable-length fields in both
languages.
The [Rechain starter](../../proofs/reducer-graph/notices.rs) shows the
two-scalar case where a skipped serial can differ from the record count.

The register's `wrong_directory_with_the_same_serial_and_count` unit test
substitutes another installation's valid directory. The serial check passes
and the history check fails on the different road. In a graph run a failed
Rust assertion stops the native command and makes the result **unresolved**.
For a replayable model counterexample, project the suspect values and let
the graph comparison report the first difference.

## Try alternate prefixes

`graph::explore` replays one shortest commit history per projected state.
If both the model and the native test omit a field, they can agree on
every edge while another history gives a different result. Try this
separate native test from a [Rechain starter](../../proofs/reducer-graph/notices.rs)
after resolving its dependencies.

```sh
cargo test --locked --lib challenge_alternate_prefixes -- --ignored --nocapture
```

The test calls the same Store and Rechain services as the graph test.
It tries the empty prefix and every one- and two-request prefix over
`[1, 0]`, `[2, 0]` and `[3, 5]`, including refused repeats. For each
prefix it tries all three next requests on separate fresh owners.
With both the last serial and record count visible, 21 of the 39 probes
revisit a projected state and action. All 21 agree with the first visit.

The negative control hides the count and requires the following conflict.
Both histories end at serial 2. Publishing notice 3 at the two text limits
commits in either case, yet the returned index depends on the history.

| Prefix | Next action | Reply | Next serial |
| --- | --- | --- | --- |
| `[[2, 0]]` | `[3, 5]` | `[1]` | 3 |
| `[[1, 0], [2, 0]]` | `[3, 5]` | `[2]` | 3 |

Use the [editable helper](../../proofs/reducer-graph/reducer_graph.rs) in
your own native test with the same five arguments as `graph::explore`,
then a maximum prefix length and a probe budget.

```rust,ignore
let coverage = graph::check_prefixes(fresh, &actions, label, project, step, 2, 39)
    .expect("projection lost a state distinction");
assert!(coverage.comparisons > 0, "choose histories that overlap");
```

Choose a small domain with distinct labels. For `n` actions and depth `d`
the helper needs `n + n² + … + n^(d+1)` probes, each replaying up to `d`
requests before the next action. It rejects a budget too small for the
whole search. The first disagreement in outcome, reply or successor
returns a `PrefixConflict` with both prefixes, the shared projection,
the next action and both observations. A panic or unstable replay fails
the test. A pass covers the supplied histories and observations only.
This check runs independently of TLC and does not change `report.json`.

When a conflict reveals a missing field, fix the design and both
readbacks. Put the distinguishing prefix and next action in your
[installed scenario](../../../cdk-rsx/crates/cdk-rsx-cli/templates/rechain/test/graph.mjs).
The starter publishes 1, 2 and 3 along with refusal checks. Use separate
fresh installations when replaying both histories.

## Interpret the result

Require a zero exit and the top-level `report.json` with `final = true`,
`status = bounded` and `native.status = matched`. The `phase` field
identifies where the check finished. For native-only success expect
`native`. For installed success expect `installed` and
`installed.status = matched`. Treat a missing report as incomplete.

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

[Try alternate prefixes](#try-alternate-prefixes) to look for missing
state. Include any fields that can affect future behavior in the
projection or separately establish their irrelevance. The native command
and observation functions are trusted.
The report records model and helper hashes and the command. Packaged inputs
use stable `verification/` names and application modules retain resolved paths.
The comparison does not
authenticate the app's Cargo source closure, establish reducer purity,
prove arbitrary histories or connect native code to installed Wasm.
Results remain `importable: false`. Pair these checks with
[installed observations](installed-apps.md#check-the-calls-against-tla)
and independently review other writers and authentication.

## Compare an installed path

Use the [Rechain starter commands](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compare-an-installed-path)
to compare generated Wire calls with the same model. Keep the model,
additional modules, native inputs and scenario in the build inventory.
Use `build --source-file` for each additional file. Only recorded
siblings of the selected model are discovered in an installed run.
The CLI checks the installed module hash and reruns the native comparison.
It verifies the source inventory and receipts before publishing the root
`report.json`. An observation receipt can say `PASS` when the installed
reply differs from the model. Its `comparison` field reads `not-run`.
The intermediate `comparison/pending.json` has `final = false`. Use
the top-level report even for a refutation. It preserves the matched
native counts, graph digest, input hashes and installation identity
alongside the first installed difference.

The [nested scenario](../../../tests/pocketic/nested-owner/graph.mjs)
distinguishes a local setting from a recorded notice. It checks all eight
successive replies and public projections, including two roads sharing a
zone. The [negative control](../../tools/installed_graph.py) builds a
second image whose endpoint passes the opposite setting to a correct
reducer. The native graph still matches. The installed reply still reports
success. Only the readback reveals the wrong bit.

A mismatch includes the prefix, action, expected edge and observation.
Model state coverage and installed transitions are separate counts.
Each requested outcome must occur in both. The command trusts the adapter,
scenario, selectors and mapping from actions to calls. It checks one
fresh path, with no inference about hidden state, unvisited schedules,
other binaries or general compiler correctness.

The [matched transition export](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#reuse-matched-transitions)
provides a sorted native graph and the installed path in observation
order. Use the digest and row count for each in the final report.
The nested scenario checks the installed file against the original
readbacks and the corresponding native rows. A failed comparison has
no matched export in the final report.
