# Seventh verification batch

Started 5 November 2026 from factory
`fbf8d31a693584455cf15128477bec66032cac74`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The user authorized implementation
of the ten workstreams in the [reviewed plan](../experiments/2026-11-05-next-batch/plan.md), followed by review
and integration. This page records execution status; a queued task is not a
qualified result. Historical research and previous proof identities stay intact.

| Workstream | Integrated checkpoint | Qualification boundary |
| --- | --- | --- |
| N1 Receipt coverage | Eight older runners; source `92aa8e3b`, SDK409 | [All replayed scopes and target limits](../../../verification/docs/workstreams/receipt-coverage-batch7.md); no general host theorem |
| N2 Kani representation | Final candidate `69f64b73`; ordinary admission `9f316cb8` | [48 paired C variants and six Rust clients](../../../verification/docs/workstreams/kani-representation-batch7.md); broader corrected-profile replay is tracked separately below |
| N3 Callback capability | Repaired dense replay `6594b158`, SDK16: three positives and two exact negatives | [Native, compiler and corrected-backend controls qualified](../../../verification/docs/workstreams/native-callback-batch7.md); sparse handoff open |
| N4 Claim completeness | Actual producer `46fd62c4`, SDK409: 19 reports / 114 goals / 419 leaves | [Specialized committed-fit success/count/frame contract](../../../verification/docs/workstreams/claim-completeness-batch7.md); full post-state and physical provider refinement open |
| N5 Owned buddy acquisition | Native source `1ffe2a96` checkpoint; artifact admission repaired at `897ea1e0`, SDK16 | [Actual native acquisition witnesses](../../../verification/docs/workstreams/buddy-owned-batch7.md); all attempted whole-page symbolic models timed out, no physical ownership theorem |
| N6 Slab invariant | Source `bd79b40c`, SDK409: 34 model obligations and five exact controls | [Conditional general partition model](../../../verification/docs/workstreams/slab-chain-batch7.md); actual native fixtures are empty/singleton lists |
| N7 Successful facade path | Source `bfad1d30`, SDK409: 10 reports / 93 goals / 93 leaves | [Selected direct arms and copy/retirement suffix](../../../verification/docs/workstreams/resize-success-batch7.md); initialized owned runs, not full Heap entry or grow_zeroed |
| N8 Minima seed | SDK correction `16bbcc1f`; target source `a1167de9`, later artifact/source-binding repairs | [Actual Wasm32 and native comparison](../../../verification/docs/workstreams/minima-batch7.md); full mapping/generation/physical ownership proof open |
| N9 Hylix publication | Fresh replay `6594b158`, SDK16: five positive harnesses and four exact negatives | [Conditional actual working-set/context checks](../../../verification/docs/workstreams/hylix-publication-batch7.md); full cache/Arena/Store authority open |
| N10 Ashroot admission | Owning caller `6b34b875`, SDK16: three reports / 32 goals / 32 leaves | [Actual admit/charge contracts](../../../verification/docs/workstreams/planner-batch7.md); explicit standard-library/key laws, full planner remains open |

At most four workers run alongside the integrating agent, including external
reviews. Each task owns an isolated worktree and private mutable tool/cache/output
paths; installed pinned tools stay immutable. Workers do not install/update tools
or change production algorithms/layouts just to satisfy a verifier. A real SDK bug
requires a separately reviewed repair and its normal product qualification.

Each result must freeze source before qualification; authenticate source, tools,
metadata and staged inputs; inventory complete obligations; include reachable
valid executions and independent negative controls; and preserve its exact target,
bounds, imported laws and producer/consumer premises. No observation-only model
or successful finite fixture becomes an unconditional ownership/VM theorem.
Historical Kani discrepancy cases retain their unqualified identity. The new
ordinary profile admits only the reviewed, authenticated corrected backend;
fresh runs qualify their exact source and property populations separately.

The user explicitly authorized genuine runtime bug fixes during verification:
this is an unpublished prototype. Fix the implementation and affected contracts
and tests when there is a real defect; do not preserve superseded behavior for
compatibility. Keep verifier repairs distinct from runtime fixes, and qualify
actual runtime/performance changes under the repository's normal rules. The
SDK delta now integrated is the independently reviewed Minima correction. The
[runtime-fix ledger](../../../verification/docs/runtime-fixes.md) records **two** confirmed implementation
fixes across the verification effort; proof-tool and harness repairs are separate.

Workers commit authored proof/tool/test source and concise scope notes under
`verification/`. Generated outputs remain ignored and are removed after findings
are preserved. Review and merge each qualified contribution, then start its next
consumer or another independent queued task. Review-time Claude calls use Opus
5.5 at maximum effort. No push or external deployment is part of this batch.

## Initial comparison baseline

At clean factory `0152845bb96feba5b7acbfc639c950c51e87436f`, unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, the integrating agent refreshed
all seven native producer/control suites and strict core translation. All 32
staged source hashes and all 200 complete printed Why3 theory hashes match the
previous frozen core translation byte-for-byte, without normalization. The
original 20 derived files/25 goals remain explicitly unproved. This baseline
is translation and producer qualification only; no fresh core SMT pass is
claimed, and the prior full proof retains its `f4c23a0a` identity. Later changes
must qualify their actual new source/task populations separately.

## Integration and review accounting

Main `6594b158` integrates the final conservative backend patch, authenticated
ordinary profile, repaired callback clients, strengthened slab controls and the
selected resize composition. Its SDK pin is
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; the SDK working tree is clean.
Only Minima storage and its regression changed from SDK409. Other lanes' checked
SDK bodies remain byte-identical, but their historical qualification stays tied
to the source/SDK pair in each workstream note. An integrated source review or
translation comparison does not turn those runs into a new integrated proof.

The [Astra frozen review](../reviews/astra-batch7.md) records the initial backend
and native artifact blockers. The [backend admission review](../reviews/kani-backend-admission-batch7.md)
checks the repaired profile gate independently. Later repair qualification and
review identities are recorded separately rather than rewriting these reviews.
The [Opus 5.5 MAX review](../reviews/opus-batch7.md) and
[Astra repair review](../reviews/astra-batch7-repairs.md) are integrated. Both keep
frozen findings separate from later repairs, actual proof runs and open frontiers.
Astra independently consumed the repaired native and symbolic evidence and found
no remaining blocker in its stated review scope.

At `9f316cb8`/SDK409, root first exercised the actual corrected ordinary profile:
geometry **4/4** (`20261105T213020Z-geometry-6aaf09c1`) and its exact negative
(`20261105T213046Z-negative-2cc6375c`) pass. This initial smoke check does not
qualify every old component against the new backend. The broader [corrected-backend replay](../../../verification/docs/workstreams/corrected-backend-replay-batch7.md),
callback/Hylix refresh and owning planner client have since passed at their
separate recorded source pairs.

Root also replayed the strengthened native executable admission at
`897ea1e0`/SDK16. All six owned-buddy compiler/control phases pass. Minima's
baseline/fixed artifact-sealed target pair is
`20261105T205959Z-minima-target-baseline-d4497561` /
`20261105T210002Z-minima-target-fixed-731d3225`. Target witness costs retain the
same matched body measurements in the Minima note; no RRT performance claim is
made for this Minima-only SDK delta.

## Final integration checks

Code/review integration `5c3fbdf3c4b296483e1227558e4066c423e8c4d0` includes all
reviewed checkpoints and repairs. At clean `17887d56`/SDK16, the root's 18-suite
scalar/buddy/slab replay passes: **30 positive harnesses, 92 positive covers,
nine exact negative controls and five required negative covers**. The linked
replay report keeps all populations and output identities separate. These are
replays, not additional disjoint theorem coverage.

The same frozen root source refreshes all seven cross-verifier producer/control
suites and strict core translation at
`creusot-20261105T214533Z-0ddddffc`. Its 215 complete printed Why3 theories match
all 215 theories from N4's qualified `46fd62c4` translation byte-for-byte, without
normalization. Relative to the initial 200-theory baseline, 199 are unchanged,
15 are new and only `claim_positive_witness` changes. The original 20 derived
files/25 goals remain unproved. This is source/translation/producer qualification;
the historical full-core SMT run remains `f4c23a0a`, and N4's 19-report SMT result
retains its own identity.

The combined verification-tool suite passes **536 tests in 330.908 seconds** at
`17887d56`. The final diagnostic delta separately passes **34 focused tests in
2.031 seconds** at `5c3fbdf3`; these overlapping cohorts are not summed. A final 14-test buddy/Minima
scope cohort also passes after correcting the native-versus-symbolic receipt
label; no proof body or native fixture changes. Current
runtime code remains the independently tested/reviewed SDK16. No verifier change
adds product runtime checks, allocations or Wasm code. The scoped Minima target
measurement and its limits remain in its own note.

Only authored proof/runner/test source and concise Markdown are retained.
Completed worktrees and ignored experiment results are removed after source,
ancestry, process-reference and lease audits; installed tools and caches remain.
No push or external deployment was performed.
