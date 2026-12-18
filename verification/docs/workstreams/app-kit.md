# Design an application in TLA+ before writing Rust

Start with two canisters. A payment peer charges one order. A marketplace
reserves stock and records the sale only after confirmation. A timeout,
late delivery, trapped callback or rejected reservation can happen along
the way. Design the business rules and explore those schedules before
creating a Cargo project.

## Choose a proof target

Run `cdk-rsx model targets` to see the available targets, starters and
standards. For automation, read `cdk-rsx model targets --json`. A target
chooses the execution model independently of the compiler's Wasm target.

- Use `ic` (the default) for the marketplace below, IC delivery and
  service rules, optional ICRC models and comparisons with a build.
  `cdk-rsx prove` currently supports only `ic`.
- Use `portable` for [a notice register](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-proof-target),
  [nested owners](owner-laws.md), [native graphs](reducer-graph.md) or
  your own protocol. It supplies no runtime model. Provide any required
  host behavior in the design and check it separately.

Both targets share [Rechain](../../proofs/app-kit/Rechain.tla),
[OwnerLaws](../../proofs/app-kit/OwnerLaws.tla), [Recovery](../../proofs/app-kit/Recovery.tla),
[ReactorFrame](../../proofs/async-delivery/ReactorFrame.tla) and
[TaktRemote](../../proofs/async-delivery/TaktRemote.tla).
Set `--target` on each `model init`, `model check`, `model compare` and
`model export`. The selection appears as `target` in model and graph
results, `inputs.proofTarget` in proof reports and `contracts/selected-target.txt`
under the exported `verification/` tree.

## Run the first model

Use Python 3.11 or newer, Java and the [pinned TLC JAR](async-delivery.md#run-the-checks).
Set `jar` to its absolute path. From a new directory, run the following.

```sh
cdk-rsx model init --target ic proof
cdk-rsx model check --target ic --model proof/Market.tla --tlc-jar "$jar" \
  --witness NeverSettled --witness NeverRolledBack --out-dir result
```

The app owns all three editable files.

| File | What to change |
| --- | --- |
| [MarketReducers.tla](../../targets/ic/examples/MarketReducers.tla) | Private initial memory and pure reducers for inventory and sales |
| [Market.tla](../../targets/ic/examples/Market.tla) | The thunk, interleavings, invariants and negated reachability questions |
| [Market.cfg](../../targets/ic/examples/Market.cfg) | Constants and the properties to check |

The full safety search visits 766 distinct states. A witness is a separate
search for a counterexample to a predicate such as `NeverSettled == ~Sold`.
This requires a successful sale to be reachable. A model that refuses every
order could otherwise satisfy payment safety. Inspect `Safety.log`,
`NeverSettled.log`, `NeverRolledBack.log` and `summary.json` in the output.
A missing witness fails the run. Each invocation needs a fresh output directory.

To test a bad design, change `Fault = "None"` to `Fault = "ShipOnAck"`
in your configuration and run the same check with another output directory.
Read the counterexample in `Safety.log`. For an app model, a confirmed
safety violation produces a nonzero exit and a `refuted` summary. Inspect
`counterexample.invariant`, `initial` and `actions` in `summary.json`.
Edge export is skipped. A parse error or missing witness cannot establish
a safety violation.

The peer stores the request and
acknowledges transport. The shop can now reserve a unit while the payment
is still queued. Restore `Fault = "None"` and try `--witness NeverReconciledSale`
to see settlement after an undecodable reply and explicit reconciliation.

## Choose a boundary

Use only the modules your design needs. The `ic` target supplies the following
ordinary TLA+ modules on the model search path.

| Need | Starting point |
| --- | --- |
| Synchronous reducers in one canister | `R == INSTANCE Rechain` |
| One admitted, immutable payment over a shared frame | `EXTENDS AsyncDelivery` supplies `Init`, `Next`, `vars` and callback accounting |
| Different scheduling or more than one operation | Instantiate [ICCall](../../proofs/async-delivery/ICCall.tla), [ReactorFrame](../../proofs/async-delivery/ReactorFrame.tla) and [TaktRemote](../../proofs/async-delivery/TaktRemote.tla) over your own records |
| Entry, suspension, callback, cleanup and timer boundaries | [ICRules](../../proofs/ic-protocol/ICRules.tla) supplies commit and rollback operators. [CallTurns](../../proofs/ic-protocol/CallTurns.tla) shows a complete example. |
| Attached cycles, refunds and unknown outcomes | [ICCycles](ic-cycles.md) separates attachment accounting from fees and caller writes. |
| IC execution, identity and recovery | [IC platform models](ic-platform.md) cover ingress, queries, storage, timers, code changes, clocks and snapshots. |
| Multiple callbacks for one incoming call | [ICContext](ic-services.md#two-outstanding-callbacks) tracks which siblings remain after a reply or trap. |
| Stop, start, status and deposits | [ICManagement](ic-services.md#management-calls) models management decisions and outstanding work. |
| An HTTP client calling a canister | [ICHttpGateway](ic-services.md#inbound-http) separates the query, upgrade, ingress and streaming evidence. |
| A canister calling an HTTPS service | [ICHttpOutcall](ic-services.md#outbound-https) separates provider effects, votes, timeouts and costs. |
| External services with their own rules | [Write your own module](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-a-peer-you-depend-on) or explore [a payment retry](peer-payment.md). |
| Token transfers, allowances or history | [Select a token standard](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-token-standard) with `--standard icrc`. |
| Three canisters, pending replies, permit accounting and KEEP | [DeliveryCluster](../../proofs/ic-protocol/DeliveryCluster.tla) and its [scope](ic-protocol.md#add-an-application-property-to-the-cluster) |

For a different protocol, declare your own records indexed by canister or
operation key. Supply your own enabled actions, peer policy and transaction
identity. For example, an app can add a separate peer decision for each
key, use `IC!Commit` from `IC == INSTANCE ICRules` to commit only that peer's
local changes and preserve the other canisters with `UNCHANGED`. A callback
trap cannot rewind the peer. Keep every observer's knowledge explicit.
The shop can inspect the local Takt task. Only the invariant and the trusted
reconciliation abstraction can inspect the peer's effect in this example.

To add local state to `AsyncDelivery`, initialize it alongside `Init`. Combine
`Next /\ UNCHANGED localVars` with local actions that preserve `vars`. If a
protocol action and a local write must commit together, compose their
relations into **one** step. Splitting them lets the model interleave a
second request between them.

## Model a pure reducer

[Rechain](../../proofs/app-kit/Rechain.tla) accepts any collection of private
slices in a finite function or record. A slice can be a number, a set, a map
or an app-defined nested record. The example uses an ordered owner sequence.
Each call receives the name of its owner, that owner's old slice and the
same immutable action. The local thunk builds the action.

```tla
R == INSTANCE Rechain
Owners == <<"stock", "orders">>
Memory == [stock |-> 2, orders |-> {}, neighbor |-> 7]

Reduce(owner, mine, a) ==
    CASE owner = "stock" ->
           IF mine < a.qty THEN R!Refuse("SoldOut")
           ELSE R!Accept(mine - a.qty)
      [] owner = "orders" ->
           IF a.id \in mine THEN R!Refuse("Duplicate")
           ELSE R!Accept(mine \cup {a.id})

Settle(before, action, space, trap) ==
    R!Dispatch(before, Owners, action, Reduce, space, trap)
```

Use `EXTENDS Naturals` for arithmetic. Start with `R!Start(Memory)`. The
result has `kind`, `reason` and `state`. The first refusal in owner order
stops preparation. If all accept, a failed admission produces `"busy"`.
A successful dispatch changes all participating owners and appends exactly
one action. A listener trap discards the entire local change. Only
`"refusal"` carries the application reason. Other kinds use the empty string.
This models atomic rollback. Verify that the host discards every local
write and the history append together on a trap. If a host can leave a
partial write, model the intermediate state and recovery explicitly.

For nested private services, concatenate the child sequences in preparation
order. For example, `Owners == <<"serial">> \o <<"count", "directory">>`
models the Rust tuple `(serial, (count, directory))`. Each name must refer
to a distinct owner. A child can represent several related Ashroot tables
in one slice if that service enforces their joint invariants.

Use `R!Transition(memory, owners, action, Reduce, trap)` for a synchronous
Store change without a chain. It runs the same owner decisions and returns
the new memory in `state`. Keep local-only fields outside the replay image.
Include them in the complete observed state so the checker can explore
their effect on future calls. The [nested example](reducer-graph.md#check-nested-private-owners)
models the count and the display preference separately even though the
implementation stores both in one private record. The app must check that
the two writers preserve each other's fields.

* Check `R!Frame(before, Owners, action, result)` against the **actual**
  resulting image, including other writers. It checks refusal and trap
  atomicity, preservation of unrelated owners and history extension.
* State a separate invariant about unselected rows **within** an owner and
  the joint effect of the action. The kit cannot infer what quantity an
  order should reserve.
* Check `R!Replays(Memory, Owners, Reduce, current)` for a chain retaining
  all original actions in order. Supply your own reconstruction for
  transformed records, pruning or checkpoints.
* Keep reducers in a module without state variables. The starter also
  places a concrete guest refusal in a top-level `ASSUME`. The TLA+ front
  end requires that expression, including the called reducer, to have
  constant level. Reading a hidden protocol variable there fails semantic
  analysis. TLC evaluates the exact example before state exploration and
  stops on a wrong result. This check covers the supplied call in the
  model. It cannot establish Rust purity, exclude nondeterministic helper
  operators or check actors the model omits.

## Use an optional token library

The [catalog](../../contracts/standards.toml) lists the reviewed sources and
examples for each family. `cdk-rsx model export --target ic kit --standard icrc` writes
the selected modules and their hashes under `kit/verification/standards/icrc/`.
The editable designs live in its `examples/` subdirectory. Choose
[transfers and allowances](icrc-ledger.md), [history](icrc-history.md),
or [a retry across IC calls](peer-payment.md).

For an application, pass `--target ic --standard icrc` to `model check` or `model compare`
and import the relevant operators. The CLI uses its own copies. A custom
module with a conflicting name will fail. To change the contract, leave
that family unselected and pass your own files with `--module`. On every
run, identify the actual provider, assumed policies and unverified parts.

To package another family, add a separate catalog table with module paths
mapped to their reviewed manifests and a list of example files. Each
manifest pins its source in `[files]` by filename and SHA-256. Use distinct
module names for families designed to run together. Keep the sources,
bounded tests and negative controls with the corresponding verification
workstream. List the family under `standards` on each supported proof
target in the [target catalog](../../contracts/targets.toml).

## Bring your own model or checker

Replace the example entirely if desired. Set `--model` to the top-level
`.tla` file. The runner stages adjacent application `.tla` files and the
shared library in an isolated directory. Repeat `--module path/to/Rule.tla`
for dependencies elsewhere in your app. Each flag adds one regular file.
Both `model check` and `model compare` accept an adjacent file listed
explicitly once. Installed comparisons can discover only siblings in
the verified build inventory. Use `INSTANCE` or `EXTENDS` to import a
module. In `summary.json`, compare `stagedModules` and `sourceSha256`
with `loadedModules` for modules processed during safety checking.
An import alone does not establish coverage.
Require relevant witnesses and try a deliberately broken rule.
Match each filename to its module name. Avoid collisions with TLA+
standard modules, the selected target's libraries and any selected
token modules. A portable model can supply its own protocol without
reserving the names of unselected IC libraries. The adjacent `.cfg` is
the default. Use `--config` for another set of bounds. Supply
`SPECIFICATION` or `INIT` and `NEXT`. Place optional `CONSTANTS` blocks
before or after that declaration. Use literal natural numbers, booleans,
simple strings or finite sets of them. Finish with
`INVARIANTS` and optionally `PROPERTIES`. Keep constant names distinct
from the specification, checks and witnesses. Use a separate `Never…` predicate
for each witness. The runner requires more than one distinct state and a
nonempty path to each witness. It runs one worker with a 512 MiB Java
heap and a 120-second limit per search. State any fairness and funding
assumptions in your specification when checking progress. See
[the progress example](async-delivery.md).

For an advanced configuration, a different proof tool or a custom library,
export the ordinary source modules and use them directly. No SDK source
edits or Rust build are required. For example, on Linux or macOS with
the app files above and an absolute JAR path, run the following.

```sh
cdk-rsx model export --target ic kit
kit="$PWD/kit/verification"
lib="$kit/proofs"
run=$(mktemp -d)
(
  set -e
  cp "$jar" "$run/tlc.jar"
  cd proof
  env -i PATH="$PATH" java -Djava.io.tmpdir="$run" -XX:+UseParallelGC -Xmx512m \
    -DTLA-Library="$lib/app-kit:$kit/targets/ic:$lib/ic-protocol:$lib/async-delivery" \
    -cp "$run/tlc.jar" tlc2.TLC -workers 1 -fp 0 -seed 1 \
    -metadir "$run/states" -config Market.cfg Market.tla
)
```

Add your own modules in `proof/` or extend the library path. You can model
alternative storage, build a custom workflow interpreter, use symmetry
reduction or drive your own schedule explorer. Review the resolved module
paths and document any changes or state constraints. Raw tool runs have
their own scope and skip the kit's inventory and report checks.

## Export transitions for an app replay

Use JDK 21 and add a projection to your model. It can read the starting
state and the next state with primed variables. For example, put the
following operator before the closing line of the portable
[notice design](../../proofs/reducer-graph/Notices.tla).

```tla
Observe == [prior |-> register.last, serial |-> register'.last,
            appended |-> register'.count > register.count]
```

```sh
cdk-rsx model check --target portable --model proof/Notices.tla \
  --witness NeverPublished --edges Observe --tlc-jar "$jar" --out-dir replay
```

In `summary.json`, verify the safety and witness results, the input
hashes and the `edges` object. Check its `sha256` against the bytes of
`edges.ndjson`. Schema 1 writes one JSON object per line in breadth-first
order. IDs start at zero and are local to the file.

| Row | `from` | `to` | `action` | `observation` |
| --- | --- | --- | --- | --- |
| Each generated initial state | `null` | Initial ID | `Init` | `null` |
| Each generated transition | Source ID | Destination ID | TLC action name | Projected JSON value |

Keep repeated edges and self-loops. TLC can give different requests the
same action name and the same state change. This example observes only
the register. To reconstruct exact requests, store the choices in model
state and include them in the projection. See the [ticket replay](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#export-model-transitions)
for an event recorded across two participants.

The exported [Node.js helper](../../tools/edge-path.mjs) accepts an array
of application predicates, one per transition. `match` follows the full
state IDs from initialization and fails at the first step with no
compatible successor. Each returned count is the number of possible
endpoint IDs at that depth. The example in the consumer guide shows how
to bind a ticket across a missed reply. Check the original model and
configuration hashes separately. A matching path is existential and
depends on the supplied predicates and mappings.

Supply a state or action operator with no arguments. Use booleans,
integers, strings, sequences and string-keyed records. Convert sets to
ordered sequences and map other functions explicitly. The exporter
accepts up to 64 nested containers, 1 MiB per row and 256 MiB overall.
It runs after the safety and witness checks with the same heap and time
limits. A failed export leaves the logs for diagnosis.

The [exporter](../../tools/ModelEdges.java) uses the pinned TLC version
for a second traversal of the safety relation. It checks generated and
distinct counts against the first search. Equal counts cannot establish
equal behavior when modeling with clocks or random inputs. Represent
choices as finite branches. The graph can merge histories or contain
cycles. Choose your own replay bounds, codecs, principal mappings, clocks
and scheduler. Test the selected paths against actual software separately.

## Add a proof target

For an app-specific protocol, start with `--target portable` and import
your own modules. To ship a reusable target in the SDK, follow the
[target catalog](../../contracts/targets.toml) and [IC manifest](../../targets/ic/kit.toml).

1. Put the platform rules in `targets/<id>/` and editable designs in its
   `examples/` directory. Pin the reviewed files in `kit.toml` and add
   the inputs to the [packaging inventory](../../contracts/inputs.txt).
   Pin common operators in the [shared manifest](../../tools/app_kit.toml)
   only when they work without any platform imports.
2. Register `[target.<id>]`. Give it a description, `include` paths,
   starter files, a `Never…` witness and supported standards. A trailing
   slash selects inventoried files below that directory. Put the main
   `.tla` file first in `starter` and include its matching `.cfg` and any
   editable helpers. Use distinct filenames in the starter.
3. Keep `installed = false` for model-only support. Installed checks
   require a runner that can bind the build, verify the installed
   artifact and observe transitions on that host.
4. Check the packaged starter and a deliberate invariant violation.
   Export each target, verify the file lists and exercise a custom
   module. Check that unavailable standards and installed checks fail.

## Keep the design connected to implementation

Use the same business operators in the [native graph comparison](reducer-graph.md).
Check the [generated Takt lifecycle](workflow-lifecycle.md) for the actual
workflow. Test [installed state transitions](installed-apps.md#check-a-private-owner)
for the surrounding endpoints, callbacks and rollback. Include other methods
that can mutate the same rows.

The design check covers bounded models. It does not import a Rust or Wasm
guarantee. The starter fixes one admitted Reconcile operation, one immutable
frame, an honest reply or reconciliation, a retained receipt, one recorded
local chain and two units of stock. It omits arbitrary handlers, payload
verification, exact time, multiple conflicting purchases, upgrades and
unbounded progress. See the [transport assumptions](async-delivery.md#what-the-model-checks).
A timeout alone cannot rule out a committed payment.

In this repository, run `python3 -B tools/test.py run --task tla:app-kit --output tmp/kit-run`
with a fresh directory. The [runner](../../tools/app_kit.py) requires a full
search, six reachable outcomes, six designated counterexamples and two
preflight failures. The preflight controls introduce a hidden variable read
and change the expected guest refusal. Neither should reach initialization.
