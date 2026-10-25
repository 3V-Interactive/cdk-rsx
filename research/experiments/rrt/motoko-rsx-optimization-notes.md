# What we are learning from Motoko

This is a living comparison for the RRT optimization work, begun 18 October
2026. The goal is equivalent application behavior with lower execution cost.
CDK-RSX APIs, ownership implementation, allocation and physical layouts may
change. Workflow results, ordering guarantees, retries, uncertainty, admission,
delivery and upgrade safety must remain equivalent to the Motoko application.

Distinguish source observations, proposed explanations and measured results.
Motoko's implementation can supply a better idea without proving that Rust
cannot implement it. Likewise, using native retained memory does not by itself
make our current access path equivalent to an ordinary heap access.

## Differences that matter

| Area | Motoko approach | Current RSX cost or difference | What we are learning or testing |
| --- | --- | --- | --- |
| Immutable payloads | Language records can share immutable blobs and values. Reactor fanout retains the same payload. | The initial port allocated saved payload storage per recipient and cloned loaded bytes for the outgoing DTO. | The adopted runtime shares native byte slots and borrows them during encoding. Phase four also embeds small immutable Takt values in ValueSlot. Native and actual IC gates cover aliases, rollback, fallback and KEEP; complete-pipeline results are below. |
| Workflow state access | Engine code works with native records and language references. | Lifting a saved record can recreate owned Rust values. Many transitions reread or rewrite an unchanged head. | Private execution/node heads and parallel outcomes now use NativeMap's pooled slots behind a compact index. Immutable payload slots and unchanged-publication elision remain. The typed owning graph, bounded cleanup and callback lifetimes still apply. |
| Ownership and reclamation | Runtime-managed reachability supplies language-object lifetime management. Its costs belong in complete execution measurements. | RSX tracks persistent owning edges explicitly. Replacing a record can collect/sort references even when its owning fields are unchanged. Many small resources also incur metadata and retirement work. | Compile a same-reference proof; skip edge work only when identities and multiplicities are unchanged. Private pooled heads now track external edges at the collection boundary. Current experiments target immutable payload duplication and compact ownership-index allocation; per-object global bookkeeping is an implementation choice, not a product requirement. |
| Access metadata | Motoko's generated native access does not reopen our Store capabilities for every operation. | Scope-local proofs and scratch are rebuilt, but decoded write descriptors now survive successful scopes. | A bounded, lazily grouped descriptor cache and page-aligned allocator controls are adopted. Final matched Fourcans instructions fall 10.60% at eight canisters and 10.93% at sixteen; Chat falls 3.54%. Lifecycle checks pass. Individual SDK regressions remain explicit in the final packet. |
| Scheduler fairness | A driver may batch synchronous steps but rotates after one physical launch. | The initial Rust port allowed up to 32 launch steps before rotating. | Restore the source's launch boundary. This is a parity correction, not permission to alter fairness to manufacture throughput. |
| Readiness | Motoko publishes targeted driver changes and reconciles readiness before arming wakes. | Rust dirtied more drivers and sometimes recomputed readiness already produced by a step. | Publish precise readiness and reuse the step result. Keep genuine higher-priority work and callback capacity authoritative. |
| Async execution | Ordinary local Motoko `async` uses a message boundary; `async*` executes through the calling continuation. | Rust futures can first poll after the scheduler loop in the same IC execution, including encoding and handler prefixes. | Measure the entire update/timer/callback. Work after the scheduler's soft-budget check is still real metered work. Extra self-calls are not automatically an improvement. |
| Reducer preparation | The Chat reducer can carry validated target information into its synchronous commit. | The initial Rust path decoded/looked up some targets again and cloned bodies for dispatch. | The adopted runtime preserves the validated private plan, moves owned bodies and combines counter writes. The original 15 Chat API scenarios and populated matched workload pass; the fixed offered load does not establish capacity. |
| Failure handling | The source distinguishes rejected admission from owed output, unresolved calls from timeouts, and protocol errors from ordinary transport failures. | The port still has specific differences in these paths. | Fix them explicitly with failure/recovery tests. Successful benchmark totals cannot qualify them. |

Source comparisons and exact locations are in the
[Takt/app review](behavior-review/takt-and-apps.md),
[Reactor review](behavior-review/reactor.md),
[Rechain review](behavior-review/rechain.md) and
[async/runtime review](behavior-review/async-runtime.md).
Those reviews describe their recorded source checkpoint; candidate changes and
their qualification must be read separately.

The [current selected composition](final-compact-body-qualification-2026-10-19.md)
combines compact ValueSlots with Reactor's 256-byte inline bodies and compact
indexes for widened private records. It preserves the preceding runtime's pooled
parallel outcomes. Against that runtime, full eight-canister instructions fall
900.225→710.155 billion (−21.11%), with ordinary completion 174→149 rounds;
sixteen-canister instructions fall 897.359→707.560 billion (−21.15%), with
141→116 rounds. Completion throughput improves 16.78% and 21.55%. Chat uses
10.05% fewer instructions, keeps 129 rounds, and its ordinary mean latency rises
0.64 ms (+0.082%). Exact work and empty tails pass. The populated SDK screen
retains exact counts across 2,568 calls; actual upgrade/lifetime gates pass.
Aggregate logical Wasm high-water falls 27/34 MiB for full8/full16 and rises
23 MiB across Chat's 64 canisters; stable lengths are unchanged. These reported
lengths include fixed reserved space and do not measure live payloads or RSS.

The observer changes full8 completion to 150 rounds and changes Chat packing;
ordinary binaries supply throughput and latency, while instrumented runs supply
whole-entry instructions. Do not subtract a fixed observer cost. Full8 is still
about 3.70 times the matched Motoko instruction total. Small/larger payload
regressions from the isolated body matrix and memory changes remain explicit;
this does not establish a universal gain or completed source feature parity.

The preceding [pooled-outcome packet](qualification/takt-join-results-full-ic-2026-10-19/README.md)
uses `d117e851`, integrated as `8b239b71`. Its 900.225/897.359-billion Fourcans
totals are the unchanged controls above. The isolated
[body-policy experiment](reactor-body-inline-fourcans-2026-10-19.md) reduced
full8 instructions 19.70% but added a short-run round. Its gains and compact
ValueSlot's isolated gains cannot be added; the selected composition is measured
directly. The [source review](compact-result-pool-body-composition-2026-10-19.md)
pins the exact components. Earlier results below retain their historical source
boundaries rather than describing alternative product paths.

## Where the measured instructions go

The earlier [pooled-head runtime coarse profile](selected-coarse-profile-2026-10-19.md)
includes pooled NativeMap slots, their lift/lower work and the compact index.
Its disjoint write/read categories account for 11.65%/9.88%; ownership
release/retain for 7.67%/5.76%; metadata for 6.68%; allocation for 5.68%; and
reclamation for 3.62%. Cell get/set has fallen to 2.81%/0.56%. Span counts are
not operation counts, and the widened map boundary differs from the older
index-only category. The diagnostic adds 14.88% instructions and changes
completion from 18 to 20 rounds; no fixed overhead subtraction is valid.
Another 28.14% is unassigned, including unprobed serialization, wrappers,
executor, scheduler and application work. It must not be described as free.

The independent [internal descriptor-reuse candidate](qualification/descriptor-internals-2026-10-19/README.md)
removes repeated decoding in creation, ownership and retirement paths. Its full
eight-canister test improves instructions by 2.23% and rounds from 187 to 185,
while its short test adds one round. Its [later combination with generated-writer improvements](qualification/native-writer-descriptors-2026-10-19/README.md)
on the selected pooled-result runtime is held: full-work instructions fall 1.13%,
but ordinary completion rises from 174 to 176 rounds and maximum latency grows
2.4 seconds. The observer changes that candidate's scheduling, so its faster
172-round drain is not a production throughput result. The
[saved-wire candidate](reactor-saved-wire-tiny-ic-2026-10-19.md)
is held after a small complete IC screen: gains are modest and singletons
regress. These screens prevent spending full qualification time on every idea.

The [refreshed ownership trace](selected-owning-degree-2026-10-19.md) also changes
the allocation priority. Pooling removed the short-lived single-target Node and
outcome Cells: no work-created source in its single-actor cases remains eligible
for a first-edge-only optimization. Larger ranked sources now hold the useful
population. A bounded promotion from ordinary graph allocations into existing
source-private slots is being investigated, preserving exact incoming counts and
generic destruction. The [source review](ranked-graph-pool-source-review-2026-10-19.md)
checks bounded promotion, private-link lifetime and retirement ordering. A warm
pool also costs memory and additional bounded cleanup turns; packing nodes alone
does not establish an end-to-end gain. It is not implemented on main. Compiled payload visitors
alone cannot replace the outgoing ledger across upgrades: retired resources can
outlive their Rust types. The [destruction boundary review](ranked-destruction-boundary-2026-10-19.md)
records that constraint and the additional persistent layout machinery a tracing
alternative would require.

The [global Takt Node-map experiment](global-takt-nodes-native-2026-10-19.md)
is also held. It saves resources and improves sequential native work, but its
larger key/index costs outweigh those savings in the concurrent twelve-branch
screen. A no-rebuild, one-fork follow-up matches the actual Fanout graph more
closely and still regresses. Fanout accounts for 94.55% of the full workload's
visits, a work count rather than an instruction weight; the serial win alone
does not justify a heavy IC build for this policy.

The fine-instrumented heavy eight-canister Rust workload completed the same
19,200 workflows, 594,000 visits, 180,000 logical deliveries and 27,600 blocks.
This profile predates phase four; its percentages must not be applied to the
later phase-four or pooled-head instruction totals. Its largest disjoint cost categories
included:

| Category | Share of instrumented complete instructions |
| --- | ---: |
| Native Cell reads | 10.82% |
| Ownership release | 8.28% |
| Native Map read sessions | 8.02% |
| Reclamation | 6.90% |
| Ownership retain | 6.29% |
| Allocation | 5.87% |
| Module reads | 5.08% |

These are implementation spans, not isolated algorithm costs. For example,
Cell reads include access and value reconstruction; the enclosing scheduler
turn also includes workflow and reducer work. The fine probes add about 8.29%
to complete instructions and change scheduling, so they diagnose the bottleneck
but do not establish a production throughput result. See the
[profile and raw receipts](instruction-profile/results-2026-10-18.md).

A [fresh phase-four coarse profile](phase4-coarse-profile-2026-10-19.md)
attributes 14.98% to descriptor access, 12.19% to Cell get/set and 11.99% to
ownership retain/release. These are disjoint spans in that instrumented short
workload, not additive savings estimates. The probes themselves add 11.54%
instructions and change scheduling; matched uninstrumented/whole-entry screens
remain the performance gate.

The initial small profile assigned about 7% to generic Candid encode/decode
spans. Production currently uses registry Candid; the earlier header-cache
experiment was not adopted. This is a reason to prioritize Store access and
resource churn, not evidence that serialization is free.

## Results so far, including regressions

The qualified complete-entry Motoko observer measures **192.094 billion
instructions** for the same heavy eight-canister work. The adopted phase-four
Rust runtime uses **1.196 trillion**, about **6.23 times more**. Both include admission,
scheduled processing, reducers, transport and returning callbacks. This makes
cheap native access and less per-object bookkeeping the main opportunities;
the improvements so far are insufficient. See the
[matched observation](instruction-profile/results-2026-10-18.md#matched-motoko-complete-message-control).

Phase four was adopted in `e44b8efd`. It retains the behavior corrections and
uses ranked owning edges, inline immutable payloads and the reference-free Cell
write path. Compared with phase three, full eight-/sixteen-canister throughput
improves **36.4% / 20.5%**, and complete eight-canister instructions fall **15.4%**.
It completes in 217/195 rounds, still only 24.9%/25.6% of matched Motoko throughput.
Populated Chat instructions fall **4.46%** to 1.615 trillion, about **12.47% more**
than Motoko. All runs preserve exact work and drain their queues. Chat's fixed
low offered load and unchanged 129 rounds do not demonstrate a capacity gain.
[Full results and measurement boundaries](phase4-ic-results-2026-10-19/README.md).

The selected runtime passes 1,017 SDK native tests/doctests, the 2,568-call
populated SDK screen with no instruction regression, ten ValueSlot IC checks
and all sixteen combined Takt lifecycle checks. The subsequent private pooled-head
selection is described below. Singleton leaf reuse is unselected:
its large eligible native microbenchmark win produced only a **0.15%** instruction
reduction in the short IC workload, with no round improvement.
[Short IC result](singleton-leaf-reuse-ic-screen-2026-10-19.md).

The separate Cell read candidate is also unselected. Its short IC workload uses
3.91% fewer instructions but finishes in 25 rather than 20 feed-plus-drain
rounds. One full eight-canister exploratory run confirms the throughput
regression: 225 rather than 217 rounds, with worse median and p95 latency.
It therefore stops before canonical rebuild and lifecycle qualification.
[Cell results and scheduling evidence](native-cell-root-ic-screen-2026-10-19.md).

The independent [descriptor-cache short screen](write-descriptor-cache-short-ic-2026-10-19.md)
uses 12.39% fewer complete-entry instructions and finishes in 17 rather than 20
rounds, with exact work and zero tails. It reuses only a bounded 64-entry decoded
descriptor cache under exclusive backend authority, retaining every existing
scope-finalization boundary. Its 17 actual IC lifecycle checks pass, but the
[SDK screen](performance/write-descriptor-cache-sdk-app-screen-2026-10-19/README.md)
finds ten large-heap regressions despite improving every retained/stable case.
Summed heap row-mean instructions rise 1.06%, with a 21.06% worst case. Their
80,000-instruction increments suggest IC tracking-region effects, but do not
prove the allocation cause. Production integration is on hold; this is separate
from the earlier rejected multi-cache candidate.

The [startup-cleanup revision](performance/write-descriptor-cache-sdk-app-screen-2026-10-19/startup-cleanup/README.md)
discards constructor-only cache entries after successful actor installation,
then retains normal cross-call reuse. It eliminates those large penalties:
all N=100,000 heap cases are exact. Small deterministic regressions remain,
at most 0.13%; retained/stable row-mean sums improve about 0.54%/0.51%, while
heap rises 0.0079%. The literal per-case nonregression test is still false.
These residuals are accepted because the material penalty is gone; this is a
measured tradeoff, not an equality claim or a production cache adoption.
The revision now passes [17 actual IC lifecycle checks](../../ver1/research/experiments/descriptor-cache-startup-ic/README.md)
and a [fresh canonical heavy RRT gate](qualification/descriptor-cache-startup-rrt-2026-10-19/README.md).
Complete eight-canister instructions fall 11.59% against phase four, with
209 instead of 217 rounds and all work retained. This revision is distinct from
the uncleared cache's 195-round result. Its combination with the selected pooled
heads is under separate SDK, workload and lifecycle qualification; the individual
improvements must not be added to predict the combined result. Smaller fixed
caches were rejected separately.

The combined candidate's [wider 1,024-case SDK screen](qualification/descriptor-cache-api-n100-2026-10-19/README.md)
preserves every outcome and memory sample, but exposes material first-population
costs: Cell and Blob regress by 12.8–15.3% even though the collection's inner
operation improves. Several population cases add exactly 160,375 instructions
outside that inner interval. This localizes the problem near scope/cache setup;
it does not yet establish which accesses incur the charge. The suite's summed
instruction reduction of 0.056% does not erase those cases. Cache adoption is
on hold while its cold construction is investigated. The no-op warmup remains
empty; moving Store setup outside the timer would hide the cost rather than fix it.

Removing the 64 empty-slot initialization writes [did not fix that gap](experiments/descriptor-cache-cold-2026-10-19/README.md):
the saving is only 144–194 instructions per population. A
[lazy eight-group cache](qualification/descriptor-cache-groups-2026-10-19/README.md)
keeps the same 64-entry capacity and fixes all four cold Cell/Blob regressions.
Its populated-app screen also reduces retained/stable summed instructions by
0.53%/0.67%, but some small heap-only calls add 80,449 instructions each, with
a worst case of 12.17%. Every outcome and memory observation still matches.
The grouped candidate is held while startup allocation effects are traced;
neither unchanged semantics nor a favorable aggregate erases those costs.

The separate [NativeMap IC screen](native-map-heads-ic-2026-10-19.md)
reduces populated wide-record lookup, mutation, insertion and churn costs by
pooling values behind a compact index. Singleton mutation can still regress;
the 32-operation single-call example costs 4.11% more. Its selected Takt adoption
retires empty terminal node pools while preserving separate per-execution
ownership. All full-workload, canonical interface and actual IC upgrade/async
gates pass. Against phase four, complete eight-canister instructions fall 8.60%;
eight-/sixteen-canister rounds fall 217→212 and 195→167. Populated Chat instructions
fall 0.73% at the same 129 rounds. The SDK screen preserves stable/heap/upstream
instructions exactly and adds only 6–10 instructions to some retained operations.
These results remain far from the Motoko target; the eight-canister instruction
total is still about 5.69 times Motoko's. See
[Takt pooled-head results](takt-native-heads-final-2026-10-19.md),
[primitive lifecycle](native-map-lifecycle-ic-2026-10-19.md) and
[SDK regression screen](native-map-sdk-regression-2026-10-19.md).

After these measurements, `a7502038` fixes completed-result retention ordering.
An older execution completing after a newer one must evict a prior result before
publishing its own result and expiry, as Motoko does. The regression fails on the
previous runtime and passes after the fix, including reopen and bounded cleanup.
This is a separate correctness change; the recorded phase-four artifacts do not
include it. [Source comparison and test evidence](result-retention-parity-2026-10-19.md).

Earlier checkpoints below retain their original comparisons and limitations.

The third candidate was adopted in `d1a14f8d`. It completes the heavy
eight-/sixteen-canister trials in 296/235 rounds, versus 325/255 for the previous
main runtime: throughput improves 9.80%/8.51%. The exact previous-main Chat
control costs 1.783 trillion complete instructions; the candidate uses 1.690
trillion, a 5.22% reduction for identical graph and transport work. Motoko uses
1.436 trillion, so the adopted Rust increment still costs about 17.72% more.
See the [matched current-main comparison](main59-chat-results-2026-10-18/comparison-receipt.json).

The third candidate's SDK subset passes the
[populated-app screen](performance/sdk-phase3-app-screen/README.md): 2,568 calls,
96 rows, no per-case instruction regression. Stable, heap and upstream controls
are exactly unchanged; retained summed instructions fall 0.538%. This excludes
the later persistent write-cache candidate. Moving that later cache behind a Box
[did not cure its regressions](performance/sdk-app-cache-screen/layout-candidate/README.md).

The first combined library candidate is `308b0a80`. It does not include the
later SDK, shared-payload, launch-rotation or Chat-plan candidates.

- Heavy Fourcans, 16 canisters: 139.2 seconds versus 153 seconds for the prepared-
  call-priority Rust control, about 9.91% higher throughput. Motoko takes 30
  seconds for the same work.
- Heavy Fourcans, eight canisters: 189 seconds versus 195 seconds for that
  control. Complete instructions fall 3.653%. The earlier original Rust control
  took 183 seconds, so this is not a win against every prior Rust artifact.
- Populated Chat: all 79,920 messages complete in the same 129 rounds, but the
  matched observer measures 1.779596 trillion instructions versus 1.738251
  trillion for the original native control: **2.379% more instructions**.
  Physical batches also increase. The combined candidate is not qualified as
  a performance win across workloads.
- The first SDK candidate has an exact-match 1,024-case encoded collection API
  screen at N=100. This establishes no regression in that screen, not a native
  retained speedup or large-population qualification.
- The subsequent Store cache candidate passes 2,568 matched application calls at
  N=100 and N=100,000, but has mixed performance: retained summed instructions
  fall 0.72%, stable is nearly unchanged and heap rises 1.57%. Several short
  cases regress more. This layout was not accepted; see the
  [complete screen](performance/sdk-app-cache-screen/README.md). The later grouped
  cache with aligned allocator controls is qualified separately in the current
  packet linked above.

Full settings, latency, batching and accounting are in the
[round-one comparison](perf-round1-ic.md) and
[SDK regression screen](performance/sdk-first-api-screen/README.md).
The [fresh Motoko baseline](motoko-baseline-2026-10-18.md) and
[populated Chat baseline](motoko-chat-baseline-2026-10-18.md) remain the controls.

## What would make a better SDK design

The most promising source idea is cheap access to shared native values. A Rust
implementation can adopt that idea through compiled slots, direct scoped views,
private collection pools and immutable shared payloads. Keeping root signatures,
opaque modules and explicit upgrades does not require a separately described
global resource for every small internal record.

The pool experiment must still handle aliases, stale identities, bounded churn,
external owning handles, temporary detach/reattach and safe upgrades. Pooling
must not turn reclamation into an unbounded leak or remove supported payload
sizes. The proposal must invalidate unowned slots at the command boundary while
releasing their descendants through bounded cleanup. Releasing arbitrary
payload graphs in the command finalizer would introduce an unbounded pause.
The private pooled replacement is adopted and qualified as described above.
An [independent terminal-owner experiment](takt-terminal-nodes-native-2026-10-19.md)
goes further: terminal executions own no empty current-node map, while live and
definition-blocked executions keep their independent owners. Its focused native
tests and matched host screen pass, with one disclosed 2-KiB parallel-case
allocation increase. The [short IC screen](takt-terminal-nodes-ic-screen-2026-10-19.md)
then saves only 0.28% of instructions and takes 19 rather than 18 rounds, so the
layout is rejected without spending a full-workload or lifecycle build on it.

The [next access and ownership review](../../ver1/research/ic-reviews/native-access-ownership-opportunities-2026-10-19.md)
identifies compiled field projections and counted edge publication as shared-layer
opportunities. Motoko's word field access motivates measuring narrow access;
RSX's existing net reference counts need not expand into repeated identical edge
updates. These are proposals, not measured instruction savings. The independent
[counted-publication screen](../../ver1/research/experiments/counted-ownership/README.md)
passes 888 native tests and all 96 populated SDK rows with exactly unchanged
endpoint instructions, memory and outcomes. Its host probe reduces writes for
an existing count-one edge, but the RRT diagnostic finds almost exclusively
single-occurrence changes. Large alias-count speedups therefore cannot be
projected onto RRT. Its [short IC gate](../../ver1/research/experiments/counted-ownership/ic-short/README.md)
preserves all work but adds 0.189% complete instructions and takes 19 instead of
18 rounds. This composite also includes the separately qualified compile-time
SHA dependency; the report preserves that attribution limit. The counted runtime
is rejected for now, without a full workload or ownership lifecycle build.

The [compiled field-access prototype](native-map-field-access-2026-10-19.md)
reduces native scalar update work by roughly 21–28% in its head fixture, with
unchanged ownership and memory accounting. Its first Takt adaptation improves
the relevant parallel workflow by only 1.38%; tiny serial results are mixed.
It remains unselected, without an IC build. Most ordinary engine paths still
need the whole active task, so a cheap scalar read would often add another
lookup instead of removing work.

The [payload counter diagnostic](immutable-payload-materialization-2026-10-19.md)
also corrects a possible overestimate: reading a Takt Node does not lift its
application Data. Its ValueSlots are opaque copies. Explicit ValueSlot reads
create owned dynamic fields, and lowering a nonempty bounded vector currently
creates a NativeSlice even for one scalar. Those are separate optimization
targets. Skipping a seemingly redundant Data lift is not automatically valid:
custom Native implementations can fail, affecting rollback behavior.

A [Rechain snapshot experiment](rechain-idempotency-snapshot-2026-10-19.md)
reduces repeated access to immutable module configuration and collection
identities. It takes fresh snapshots separately in preparation and commit;
mutable collection contents are still read normally. The accepted native path
improves 2.35%, with small mixed error-path results and exact canonical output.
It is a source-reviewed candidate for further screening, not an IC result.

Keep recording failed approaches and regressions alongside wins. A proposal is
adopted only after source review, appropriate behavior tests, actual IC lifecycle
checks, matched complete-work measurements and SDK regression checks. The
[behavior backlog](behavior-review/README.md) remains separate from performance
qualification. Kernel documentation changes when a new design is adopted;
these notes retain the reasoning and experimental evidence behind that choice.

## Making experiments faster

The complete Fourcans contract still performs expensive compile-time evaluation.
The [contract compilation research](contract-graph-scalability.md) separates
earlier lint-limit fixes from actual build-time improvements. Moving checks to
ordinary canister calls is not a solution to slow builds.

A [paired contract-hashing experiment](../../ver1/research/experiments/contract-pair/README.md)
reduced synthetic compile time but made a real small module-root fixture 10.25%
slower. It was rejected without changing production derives or leaving an unused
helper. Native interface generation and raw Wasm compilation are also independent
until final transformation; the [build overlap review](canonical-build-parallelism-2026-10-19.md)
identifies how they can run concurrently while preserving source checks and final
artifact validation. The implemented research driver passes cancellation and
failure tests; its matched tiny canonical builds reduce mean wall time by 29.53%
with identical Wasm and DID. The selected Chat build overlaps 69.770 seconds of
native compilation with 102.573 seconds of Wasm compilation in 103.162 seconds
overall; the separate startup-cache Fourcans build overlaps 269.952 and 367.950
seconds in 368.672 seconds. These are observed overlapping stages, not matched
sequential-heavy speedup percentages.

A fresh build-cache reproduction found that different worktree symlink paths
caused Cargo to rebuild the same eight registry dependencies: 4.37–4.45 seconds
instead of about 0.03 seconds warm. Canonical paths preserved the cache across
the main checkout and two worktrees in the experiment. This small test identifies
an avoidable cache miss; it does not measure an entire Fourcans build. A shared
build-environment fix is committed. Reusing fixed hash prefixes and named
complete contracts was also adopted: the measured Fourcans native application
compile interval falls from 302.10 to 237.25 seconds, with identical full root
digests. This is one comparison, not a Wasm compilation or runtime claim.
See the [cache reproduction and source evidence](../../ver1/research/build-iteration-evidence/README.md).

The [short exact-work screen](heavy-screen-2026-10-18.md) runs existing artifacts
in 17–18 seconds, versus roughly four minutes for the heavy trial. It audits all
work and queues, and ranks the current main and second/third candidates by
instructions consistently with the full trial. Historical results also expose
a scheduling-rank inversion, so it selects experiments for full testing rather
than replacing the final performance gate.

The [provisional build path](../../ver1/research/experiments/provisional-interface/README.md)
also avoids recompiling the native application and descriptor driver when a
reviewed source closure proves the interface unchanged. It preserves the normal
Wasm build and validation, and marks its output unqualified. Selected candidates
still need a fresh canonical build. This removes redundant work rather than
moving contract validation into canister calls. Keep source content fingerprints
active across worktrees; timestamp-only caching previously linked stale code.

Use focused native tests first, reuse unchanged controls and caches, and run
independent measurements in parallel. Full IC and complete-workload gates remain
necessary for selected runtime candidates. Record build, cache wait and benchmark
execution time separately so iteration improvements are measurable too.

The [fixed-rotation const SHA experiment](const-sha-four-native-2026-10-19.md)
reduces one matched fresh native Fourcans build from 273.141 to 139.613 seconds,
with byte-identical native executables, root contracts, generated code and Candid.
It changes neither graph validation nor the digest format. This is one native
pair on a shared host. The small `cdk-rsx-const-sha256` product fork is now adopted
after 353 native checks, 101 static rejection checks, a fresh canonical small
Wasm build and a 96-row populated application screen. All 2,568 measured calls
retain exact complete endpoint instruction counts, outcomes and reported memory.
The product Wasm differs in bytes; equal contracts and actual performance are
qualified separately from binary identity. See the
[product qualification](const-sha-product-2026-10-19.md).

An actual shared-cache failure also motivated [runtime checkout selection](../../ver1/research/build-iteration-evidence/benchmark-runtime-root.md)
for host benchmark runners. An identical-source binary had retained another
worktree's compile-time path and failed before PocketIC. The fix passes the
current artifact/source root at launch, preserving output containment and avoiding
another canister rebuild for an orchestration-only problem.

The [grouped API builder](../../ver1/research/build-iteration-evidence/grouped-api-build.md)
now submits packages together per placement, reducing the default matrix from
26 Wasm Cargo invocations to two. All 26 canisters' Wasm, interfaces and inspection
outputs match the earlier control byte-for-byte. Cargo can schedule independent
canister compilations concurrently; the measured 2.957-second warm run is not a
matched cold-build speedup claim.

The body candidate's fresh Fourcans build overlaps 94.05 seconds of native work
with 146.47 seconds of Wasm work, finishing in 147.24 seconds. Its short and full
trials then reuse those exact artifacts without rebuilding. New worktrees start
with sparse paths before checkout: a full experiment tree otherwise duplicates
about 4.8 GiB of tracked historical results and artifacts. Retiring old checkouts
preserves their unique evidence and shared warm targets.
