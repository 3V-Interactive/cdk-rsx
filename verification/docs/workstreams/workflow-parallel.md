# Check a Takt fork and join

`WorkflowParallel` checks how one admitted execution collects branch results
and starts the continuation. Use it when an operation such as awarding an
order must follow every quote. Keep a separate check for the quote values,
the winner chosen in Rust and the peer's handling of duplicate awards.

Use [WorkflowComposed](workflow-composed.md) for nested forks, child
notifications, multiple executions or a Local task that may need explicit
resolution. Check that the final business action happened on each path
that authorizes settlement.

## Check an application property

Suppose `Survey` starts four branches. Each calls a venue for a quote,
asks that venue to validate it, then finishes at its own `Succeed`.
The first path is `QuoteA → ValidateA → CapturedA`. After the join, the
parent runs `Select → Award → Post → Filled`. A local selector chooses
the winner. `Award` and `Post` call the venue and settlement service.
Save `proof/Join.tla` in the application before building.

```tla
-------------------------- MODULE Join --------------------------
EXTENDS WorkflowParallel
OrderedValidators ==
    /\ (Committed("ValidateA") => Committed("QuoteA"))
    /\ (Committed("ValidateB") => Committed("QuoteB"))
    /\ (Committed("ValidateC") => Committed("QuoteC"))
    /\ (Committed("ValidateD") => Committed("QuoteD"))
SettleAfterValidation ==
    /\ (Committed("Select") =>
        Committed("ValidateA") /\ Committed("ValidateB")
        /\ Committed("ValidateC") /\ Committed("ValidateD"))
    /\ (Committed("Award") => Committed("Select"))
    /\ (Committed("Post") => Committed("Award"))
    /\ (phase = "Succeeded" => Committed("Post"))
NeverFilled == ~(phase = "Succeeded" /\ Committed("Post"))
NeverUnconfirmed == ~(phase = "Blocked" /\ Committed("Award") /\ ~Committed("Post"))
=================================================================
```

Save `proof/Join.cfg` beside it.

```text
SPECIFICATION Spec
INVARIANTS OrderedValidators SettleAfterValidation
```

Include both files in the [CLI build inputs](../../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).
Choose a fresh output directory and set `jar` to the
[pinned TLC jar](async-delivery.md#run-the-checks).

```sh
cdk-rsx prove --build-manifest artifacts/auction.manifest.json \
  --workflow src/workflows/auction/auction.takt.json --tlc-jar "$jar" \
  --invariants proof/Join.tla --witness OrderedValidators,SettleAfterValidation=NeverFilled \
  --witness SettleAfterValidation=NeverUnconfirmed \
  --out-dir artifacts/auction-proof --bounded --explain
```

Compare `Parallel.log` with `Application.log` and `Application2.log`.
All three should exhaust the same state graph. Inspect `Coverage.log` for
successful settlement and `Coverage2.log` for an award followed by a
blocked settlement. This example assumes `Post` is a mutating operation.
`Committed(name)` means Takt accepted an Ok result at that task.
A refusal may itself be encoded in the Ok payload. Check the actual outcome
and the peer's durable writes in the installed application.

## What the checker follows

The [CLI](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/parallel.rs)
reads the locked generator's ordered edges and retry policies. It binds
each remote state to its safety mode from the compiled Wasm. The
[model](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/parallel.tla)
starts immediately after a successful fork. It permits any ordering of
branch steps. A branch can finish while another is still calling a peer.
Each step follows the generator's `Next` edge. The CLI separately walks
each path to its terminal state and rejects cycles and overlapping states.
`PathOrder` checks that each slot has accepted exactly the tasks preceding
its current state, including on failure. This also covers the continuation.

The [engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) stores a
child result by branch index in `complete`. The parent becomes ready when
its remaining count reaches zero. `Phase::Joining` inspects the results in
index order. Any failed branch prevents the merge. The first failing branch
in declaration order supplies the error even if another failed earlier.
On success the [generated join](../../../cdk-rsx/crates/cdk-rsx-takt-generator/src/emit.rs)
folds the results in declaration order. The model uses each branch's
terminal state ID as its result token.

| Trace field | Meaning |
| --- | --- |
| `node` | Zero-based state ID of the last step. The parent collects at the fork's ID. |
| `cursor`, `progress` | One slot per branch in declaration order, then the continuation. TLA+ slots start at one. The continuation stays dormant until a successful merge. |
| `used` | While retrying, each slot holds the current task's retry counts in rule order. Each count is a pair of high and low 16-bit words. Other slots have an empty sequence. |
| `remaining` | Number of branches without a terminal result. A paused or uncertain branch still counts. |
| `joined` | Ordered sequence of merged tokens. Empty before the merge and on branch failure. |
| `rejected` | One-based branch slot selected on failure. Zero if no branch error has propagated. |

`ParallelSuccess` requires a completed continuation. `ParallelFailure`
requires at least two failing branches. `ParallelReordered` reaches all
successful results with the first declared branch finishing last. If any
branch has multiple tasks, `ParallelStepFailure` requires a later task to
fail while a sibling is unfinished. When the graph permits them, the
search also requires overlapping remote calls,
an automatic retry and a blocked mutating call. The deliberate faults must
violate the matching invariants.

| Fault | Invariant |
| --- | --- |
| `EarlyJoin` collects with one result missing | `WaitForAll` |
| `IgnoreFailure` merges a failed branch | `SuccessfulMerge` |
| `ReverseMerge` reverses the result sequence | `SourceOrder` |
| `LastFailure` propagates the last failing slot | `FirstFailure` |
| `SkipTask` skips a task on a multi-step branch | `PathOrder` |

## Bounds and assumptions

* `StartAt` is the only `Parallel`. At least two branches each run a
  nonempty sequence of `Local` or saved-request `Remote` tasks and an
  explicit `Succeed`. The branches can have different lengths. The
  continuation runs zero or more such tasks in a line ending at `Succeed`.
  Catch edges, loops, nested forks, asynchronous Remote handlers and other
  shapes produce unsupported locations. For sequential graphs see
  [WorkflowLifecycle](workflow-lifecycle.md).
* The state space grows exponentially with the number of branches.
  Large retry budgets also increase the number of combinations.
  The CLI applies `--timeout` in seconds to each TLC run. A timeout
  leaves the check unresolved.
* Each literal retry rule has its own budget. A new task starts with fresh
  counts. The model assumes the task's attempt counter does not overflow.
  A typed error may select any rule as the first match or miss every
  predicate. Unknown selects the first rule if present. An uncertain
  Reconcile operation blocks. An uncertain Idempotent operation can
  retry with an open deadline and blocks if uncertainty
  persists. A definitive error after uncertainty requires a resolved reply.
  ReadOnly assumes a peer that makes no writes.
* A remote step assumes an admitted saved request and accepted dispatch.
  A retry represents scheduling and reissuing that task's same request.
  The model treats request bytes, deadlines and available capacity as
  premises. It abstracts the response as a task outcome. Immediate
  preparation replies, physical calls, Reactor addresses, timeout races,
  manual intervention, storage limits and upgrades are outside this search.
  No fairness or completion time is assumed.
* An application property remains conditional on the Rust bindings,
  including the merge and retry predicates, truthful participant contracts
  and correspondence with the SDK implementation. Use the
  [delivery checks](async-delivery.md) and
  [installed comparisons](installed-apps.md) for additional evidence.
