# Shared value/object contract evaluation

2026-10-19, isolated SDK base `e44b8efd`. No Fourcans or Wasm application build,
runtime change, contract change or production codec selection is claimed here.

The small cross-crate probe supports reusing completed DAG digest bytes between
value and object evaluation. It rejects carrying the entire traversal cache.
The complete-boundary trial below was slower. No production helper or codec
selection is retained; ordinary single-projection methods keep their original
laziness. Both the safe mechanism and the rejected integration are archived.

## Measured work and acceptance

A module-shaped root has two wrappers whose value/object children both use a
shared child's object graph, as `ModuleRef<R>` does. Independent traversals need
44 graph-node/backreference SHA finalizations and 86 descriptor visits. Both
experiments preserve the exact value/object bytes and reduce SHA finalizations
to 25. These counts exclude already-compiled local descriptor digests.

| Object evaluation after value | Visits | SHA finalizations | Object cache entries | Ordinary cache hits |
| --- | ---: | ---: | ---: | ---: |
| Fresh context | 43 | 22 | 20 | 17 |
| Carry value context | 5 | 3 | 21 | 2 |
| Fresh context, reuse DAG digest bytes | 43 | 3 | 20 | 17 |

Carrying the value context is rejected. A valid value projection can fill all
1,024 entries with unrelated types. Its object projection independently needs
only 30 visits, but the carried full cache prevents ordinary object memoization
and exhausts 16,384 visits. Resetting the budget alone therefore rejects valid
source. This is an executed counterexample, not a hypothetical concern.

The bounded alternative keeps two contexts. Object evaluation owns its original
fresh cache and visit budget. After its normal cache miss, it may find a matching
anchor/projection in the completed value cache. Only a proven nonrecursive entry
can supply digest bytes; recursive entries are ignored. It still traverses the
object children, performs the ordinary ancestor/depth checks and inserts entries
in the same order. Only SHA state construction/finalization is skipped. Cached
height remains checked.

By induction, each returned child's height, earliest ancestor and recursive flag
match the cold traversal. Its own cache consequently has the same keys, order,
capacity and recursion decisions at the next step. The fallback changes no
visit accounting or cache insertion. This avoids the acceptance problem of a
subtree shortcut, including the subtler possibility of freeing capacity for
additional recursive memoization. The value context was computed with hashing
enabled; a validation-only context containing zero placeholder digests is never
used as fallback.

The instrumented focused gate passes all 18 graph tests, including existing
recursive/mixed projection, depth, collision and saturation cases. Fresh and
fallback object visits/cache lengths/hits agree on nine graph fixtures,
including the saturation counterexample. Cargo compilation/linking took about
86 seconds and test execution 0.09 seconds; the 1,024 distinct generic filler
descriptors make this a costly compiler fixture. It was not a full SDK test run.
The final helper removes instrumentation and the rejected entry point; its
additional public integration gate is recorded separately in `receipt.json`.

## Cross-crate const compilation

The producer declares generic descriptor roots over a shared ten-level DAG.
The consumer forces both named projections for four concrete roots. Dependencies
and each producer feature are warmed first. Each measured command uses a new
`-Cmetadata` argument to force the consumer to compile again; the logs show only
that consumer recompiling. Incremental compilation is disabled, and the pinned
Cargo uses both content-freshness settings. Source inputs remain unchanged.

| Consumer model | Two compile/link wall times | Mean relative to control |
| --- | --- | ---: |
| Independent projections | 4.401 s, 4.387 s | 1.000 |
| Carried context, rejected | 2.548 s, 2.517 s | 0.576 |
| Fresh context, DAG hash reuse | 2.520 s, 2.517 s | 0.573 |

All nine successful normal runs (three warm builds and six forced builds) print
byte-identical contracts. Two samples and a synthetic shared DAG do not project
a Fourcans improvement. Other lanes were compiling during this experiment;
the balanced order and close pairs help assess noise but do not establish a
controlled application build benchmark.

A separate value-only fixture compiles under the original lazy projection and
fails under either paired selection because its unused object graph is invalid.
The compiler reports a const-evaluation stack limit while attempting that object.
The ordinary `contract()` method still compiles the valid value. Pairing must
therefore be restricted to consumers already requiring both projections.

An initial twenty-level generic producer was stopped after more than two minutes
without a result. No timing benefit is inferred from it. A pilot also exposed
that a nongeneric invalid associated constant evaluates even when unused; the
negative fixture was then placed behind its own feature. Neither pilot is part
of the timed comparison.

## Candidate consumer boundary

`MemoryContract` is the useful explicit boundary. Its derive already forces
`OBJECT_CONTRACT` and full codec validation; actual `Module<R>` construction and
catalog checks also require `SCHEMA` and `OBJECT_CONTRACT`. Plain `Persistent`
records may legitimately use only one projection and must stay lazy.

`Persistent` cannot detect a sibling `MemoryContract` derive: a tiny pinned
compiler probe shows both derive inputs with the entire derive attribute removed.
The isolated trial used one `MemoryContract` derive that also emits
the record/codec implementation and selects a named paired constant. Ordinary
values keep `Persistent`. It should not retain the former dual-derive authoring
form or introduce specialization/implicit method-resolution machinery. No
repository-wide conversion has been performed.

## Actual complete-boundary trial: rejected

The second fixture uses real Persistent records, a Native Cell, an opaque child
ModuleRef wrapper and a complete actor-root memory. It compares eight full
value/object/schema/layout/rank summaries against independent graph evaluation.
The executable creates shared child attachments, changes the child through its
owner, partially detaches it, reopens the Store and verifies the exact data and
owning multiplicities. These checks and all printed bytes agree between the
original dual derive and the proposed single derive with a named paired digest.

The actual root consumer compiles **slower**:

| Actual root | Forced fresh compile/link wall times | Mean |
| --- | --- | ---: |
| Original derives | 5.813 s, 5.822 s | 5.817 s |
| Single derive with named pair | 6.449 s, 6.379 s | 6.414 s |

The observed regression is **10.25%**. The warm candidate build also rebuilt
the derive and Store, and is excluded. The two trials within each arm recompile
only the consumer with fresh metadata arguments. Their compiled inputs remain
unchanged within each arm. This result does not attribute the regression to a
specific compiler mechanism. The extra context/lookup work and the generic
memoization boundary are possible costs, not measured explanations.

Invalid version and object alignment still produce the same compile-time panic
messages. The alignment fixture additionally has the same missing MemoryField
implementation error in both arms; the recorded E0080 confirms that the layout
assertion executes, rather than providing an isolated single-error fixture.
An ordinary Persistent record with a valid value graph and an invalid unused
object graph continues to compile, with identical output. No value-only Codec
path was rewired.

The trial therefore does not justify an API migration, another application
build or a general cache mechanism. The single-derive implementation and fixture
are retained only inside `actual-root-evidence.tar.gz`. Production derives and
the unused helper are restored to their original state. The synthetic timing
win remains a useful mechanism result, not evidence of an application speedup.
The [actual-root receipt](actual-root-receipt.json) identifies exact source,
errors, commands and matching before/after source guards.

## Reproduction and evidence

`evidence.tar.gz` contains the exact instrumented prototype patch, all graph
tests, the original three-model fixture, executed runner, raw logs/results,
compiler details and matching 81-input snapshots. `manifest.json` inside the
archive hashes every member. `receipt.json` gives the archive digest and times.
The rejected carried-context method exists only in that research archive.
`safe-helper.patch.gz` preserves the subsequently reviewed minimal implementation
and its three passing public integration tests; it is not selected production code.

To reproduce the original comparison, extract the archive in a fresh worktree
at its recorded base, apply `source/prototype.patch`, copy `fixture/` into this
experiment directory, and run the archived Python runner from the checkout root
after sourcing `ver1/tools/env.sh`. Its original target path assumes the recorded
`perf-round2/worktrees` layout; adjust the runner's target for another layout.
The plain producer/consumer sources here retain only the control and safe
`hash-reuse` models; apply the archived safe helper before building that feature.
