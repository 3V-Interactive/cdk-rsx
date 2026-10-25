# Fixes from the populated application trials

This implementation follows the [five-agent investigation](2026-10-17-trial-investigation.md)
against `976a31e317b35953af70900d293b7ef6d938d47f`. The user paused the application
authors until SDK fixes were implemented and checked. Earlier trial receipts
remain unchanged; new implementation evidence is under
[`experiments/2026-10-17-trial-fixes/`](../2026-10-17-trial-fixes/BRIEF.md).
Native/static checks, fresh IC behavior qualification and concurrent real builds
passed for the first fixed source. Its complete benchmark found a material
retained Cell clearing regression. The shared allocator correction below passed
fresh native/static and IC lifecycle qualification. The final full performance
matrix passed with explicit tradeoffs. All five app authors then passed fresh
native/actual-PocketIC retests, followed by both populated 100k capacity runs.

## Implemented changes

| Area | Result |
| --- | --- |
| Object allocation | Module records and Cell reserve initialized capacity within the smallest header-aware allocation class, capped at their type maximum. Existing allocation reuse remains bounded by `block_len`. |
| Build concurrency | Application output namespaces, tool capture and destination publication are coordinated. The builder validates private staged artifacts and publishes the completion receipt last. Unrelated application pipelines remain independent. |
| Cleanup completion | Dedicated `root::reclaim`, native `Actor::reclaim` and raw `Store::reclaim` report `{ work_units, pending }` after finalization, with no hidden prepass. In-scope `reclaim_step` retains its narrower count semantics. |
| Principal persistence | `cdk-rsx` enables the existing Principal codec. Standalone Store retains explicit feature selection. An isolated compile check prevents workspace feature unification from hiding regressions. |
| Authoring guidance | Compiled recipes show dynamic opaque children with injected dependencies, owner-local conversions and durable uploads. Canonical examples use the explicit cleanup result. |
| Allocator locality correction | Fresh format 10 records a proven singleton in an unused bit of existing shared free-list heads. Claim/coalescence can detach it without reading a remote free payload header. Group-private heads remain unchanged. Native/static and fresh actual-IC lifecycle qualification passed. |

Each converter reads only its own frozen state. Parents delegate opaque handles
to child-owned converters at every depth; sibling state and conversion order
supply no application information. No runtime read tracker, new persistent
cleanup field, compatibility alias or undo journal was added.

The builder coordinates cooperating writers with fixed source inputs. Its named
outputs remain replaceable; marker-last publication does not create an atomic
multi-file snapshot for unlocked readers. The
[build guide](../../../docs/building.md) records that
contract and the native child-process behavior.

## Measured allocation effect

The matched native 2,048-document control uses **2,097,152 fewer allocated bytes**.
Repeated-conversion stable capacity is **4,194,304 bytes lower**. The tracker
control also benefits. These are focused kernel fixtures, not fresh 100k app
measurements.

The [actual 100k app reruns](2026-10-17-trial-app-retests.md) also passed. Tracker
uses 66,560,000 fewer allocated bytes before and after conversion. Knowledge
base's post-conversion allocation is 102,409,216 bytes lower and stable capacity
103,612,416 bytes lower. These compare complete SDK/app traces; KB's nine changed
cleanup scopes prevent exclusive Object-policy attribution. Descriptor high water
and generic upgrade staging remain.

Full class headroom can initialize more bytes while avoiding reallocations. One
4,096-byte-bound growth control writes about 20% more payload bytes while using
fewer allocations and a smaller final block. In the Object-policy-only IC control,
complete growth sequences use 0.39–7.79% fewer instructions, depending on bound and
placement. Its fixed-size allocation, read and scalar-set controls match exactly.
This control holds the other SDK fixes constant; the full pre-fix SDK comparison
is a separate gate below. Relocation
occurs at different lengths: an individual growth message can cost more even
though the complete sequence improves. All per-message samples are retained in
the [IC report](../2026-10-17-trial-fixes/ic-runtime/report.md).

See [allocation evidence](../2026-10-17-trial-fixes/allocation/report.md),
[builder evidence](../2026-10-17-trial-fixes/builder/report.md), and
[authoring evidence](../2026-10-17-trial-fixes/authoring/report.md).

## Regression caught by the complete benchmark

Both first-source runs completed all 2,940 cases, three trials each. Every
non-Cell inner instruction count matched; ordinary write bodies had small
four/five-instruction residuals. Retained 10,000-byte Cell `set_empty`, however,
rose from 181,525 to 264,573 body instructions. The
[independent IC review](../2026-10-17-trial-fixes/ic-runtime/performance-first-candidate-review.md)
records why this candidate was not accepted despite lower committed allocation.

The [matched native traces](../../archive/artifacts/2026-10-17-trial-fixes/performance/empty-trace)
place both payload headers at offset 57,856. The new 16-KiB physical block has a
free buddy at 74,240. Coalescence read that buddy's group and list links in an
otherwise untouched 64-KiB retained region; the old 32-KiB block stopped without
those reads. No replacement allocation, memory growth or resource retirement
occurs during this empty assignment. The extra region explains the dominant
IC charge; a smaller allocation alone does not guarantee a cheaper operation.

The selected correction retains eager coalescing. A set shared-head bit proves
the sole extent and its allocation domain; the free node still requires authority.
An unmarked list can contain one or several extents. Mutation maintains that
one-way proof without a new successor read, field, scan, persistent cache or
deferred fragmentation. Earlier prototype formats are rejected, with no reader
or migration adapter. Final correctness qualification and the complete
[performance comparison](2026-10-17-trial-fixes-performance.md) passed. The
retained Cell clearing residual is 0.9277% body/1.7474% inner; every non-Cell
complete-operation body increase is below 0.015%. There are no measured committed
memory or capacity increases. This is not a zero-regression claim.

## Separate remaining opportunity

The generic durable upgrade Engine/Job still stages source and target graphs and
stores alias/ledger bookkeeping. This is an optimization opportunity rather than
a reproduced correctness failure. IC time slicing preserves the active call, but
a replacement must retain shared aliases, rollback/restart safety and bounded
scratch use within the current 14 MiB transient allocator. This patch does not
replace it with an unbounded transient map or infer a leak from arena high water.

## Qualification

| Check | Result |
| --- | --- |
| Final native/static suite | 1,329 Rust test executions in 249 suites passed, three existing ignored examples; 94 invalid and seven valid codec probes; three isolated Principal feature configurations; 34 builder tests; Wasm authoring, policy and formatting checks |
| Canonical and independent applications | 14 fresh format-10 V1/V2 Wasms passed actual PocketIC install, mutation, conversion, same-format KEEP, rollback and maintenance checks |
| Earlier focused IC runtime | On the first fixed format-9 source: 366 fresh timed samples compared with 366 preserved controls; 21 semantic checks passed, including aliases, exact maintenance budgets and whole-message rollback |
| Real concurrent canonical builds | Simultaneous recursive V1/V2 builds with identical public interfaces produced both complete artifact sets byte-for-byte equal to their qualified serial references |
| Complete collection performance gate | Fresh pre-fix versus format-10: all 13 families, 78 cohorts, 2,940 cases and 8,820 samples passed with exact repetition; no measured committed memory/capacity increase; instruction residuals retained |
| Existing app authors | All five passed 70 native executions, ten fresh app Wasms and actual public PocketIC/KEEP checks; both original 100k business workloads and identity oracles passed |

The [final native receipt](../2026-10-17-trial-fixes/cleanup/final-format10/native-summary.json)
records overlapping test executions, not unique test coverage. Its counts include
the six shared free-head proof tests and fourteen recursive-fixture tests. The
initial top-level command exited one: a research wrapper exported empty
`CARGO_ENCODED_RUSTFLAGS`, overriding the unchanged Wasm checker's intended flags.
After the wrapper unset both Rust flag variables, the unchanged Wasm checker and
remaining recursive fixture passed. Required components passed across those
recorded batches; the original command is not reported as successful. No SDK
source, checker or oracle changed for the retry.

The final [404-file inventory](../2026-10-17-trial-fixes/source-frozen.json)
has source ID `b2adedc802cc78ca6602f2f2705ecbc373388e0d9a6b7b6a8c9fc62fb6d2be05`.
Its only delta from the preceding 403-file fixed source is `storage.rs` and the
new `storage/free_head_tests.rs`. Earlier receipts remain unchanged and separate.
Git HEAD alone does not identify these uncommitted SDK changes.

The [final application qualification](../2026-10-17-trial-fixes/cleanup/final-format10/qualification.json)
binds all 14 freshly rebuilt Wasms to their source and artifact hashes. Both
revisions use Store format 10: these are application-memory conversions and
10-to-10 KEEP checks, with no earlier-format image or compatibility migration.
The canonical run records
76 successful updates, 159 queries and 65 expected rejections; the async fixture
also completes 64 callback-trap cleanups. Standalone and recursive cases cover
opaque child conversion, shared identities, moves, cycle rollback and bounded
post-finalization cleanup. Both owned servers were reaped. The tracked canonical
application report matches the archived final report byte-for-byte.

The [real concurrent build receipt](../2026-10-17-trial-fixes/builder/real-concurrent/execution.json)
checks six artifact files per revision, completion checksums, identical interface
hashes and distinct revision Wasms. An observer-only failure in the first attempt
was retained; the corrected observer never changes SDK build behavior. Actual
compiler/preparer descriptor observations supplement the process regressions,
without claiming continuous observation of every descendant.

Implementation results, historical investigation proposals, focused controls and
the complete performance gate remain separate evidence. The final full gate
accepts the measured allocation benefits with the explicit instruction tradeoffs
above. It does not use the focused growth controls as a substitute.

The [application retest record](2026-10-17-trial-app-retests.md) links exact
curated small/large receipts. It retains positive operation samples as well as
capacity and aggregate-seed gains: Tracker 10k create median increases 5.4439%,
and knowledge-base 100k rejected-path median increases 4.1618%. Those traces have
different payloads and state histories from the collection suite, and KB's
explicit maintenance boundary changes. The collection suite's small residual
bound does not apply to every app call. No SDK change was needed during app
retests; the tested 404-file source stayed frozen throughout.
