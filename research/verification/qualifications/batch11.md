# Eleventh verification batch: runtime ownership connections

Authorized on 6 November 2026 from factory `ffc8f7cf`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The
[post-batch-10 review](../experiments/2026-11-06-after-batch10/README.md)
defines these contracts and their explicit limitations. Preserve running data
and supported synchronous migrations first; Ashroot consumes stated backend
contracts afterward. These assignments are not qualified results.

| Lane | Contract | Initial execution order |
| --- | --- | --- |
| B11-A | Actual allocator final page return, exact resource consumption and neighbor frames | First wave |
| B11-B | Hylix descriptor/header-cache collision, publication and invalidation | First wave |
| B11-C | Actual Store ChildSlot/directory/pending ownership transitions | First wave |
| B11-D | Actual production packed-node key/value/child byte movement | First wave; explicit lower copy contract |
| B11-E | Overlapping engine byte copy and exterior frames | Next available worker; supports D |
| B11-F | Actual Minima page ownership through claim, transfer, release and reuse | Next available worker |
| B11-G | Store decoded-record take/reuse/flush and nested-owner lifetime | Next available worker |
| B11-H | Nonunit child conversion and recursive deferred retirement | After C |
| B11-I | Counted migration-builder arithmetic and shape | Next available worker |
| B11-J | Complete Ashroot scalar primary/index/unique/FK update | After memory/migration work, explicit backend contracts |

Actual VecMemory pointer/callback ownership and natural complete Context
destruction are separate feasibility pilots. Stop at unsupported source/loan
operations or unresolved safety failures; do not substitute an assumed callback,
forgotten owner or fake finalizer and label the original route verified.

Each worker uses an isolated factory worktree/SDK clone, private mutable Cargo/
target/cache directories and ignored run output. Use at most five active
subagents across the team, without nested workers; keep independent review with
integration. Immutable existing tools may be shared read-only. Root provisions
access; workers do not install/update/repair tools or trigger Rustup downloads.
Kani retains its isolated environment, corrected pinned backend, safety checks
and normal caps. Do not source the production environment for Kani.

Prefer exact selected production bodies, canonical reconstruction and narrow
source-preserving decomposition. Every result binds clean factory/SDK source,
staged bytes, tools, independently inventoried obligations, actual exits and
original reports. Reachable valid cases and exact semantic negatives are
required; source-body controls do not replace them. State supplied ownership,
codec/storage laws, source specialization, target/bounds and trusted leaves.
Cross-tool imports need their checked producer/consumer connection.

Do not repeat full-Core/std-map or whole-arena timeouts without a new method.
A bounded composition is useful but remains bounded. Hylix/Minima share one
physical stable authority; Minima also requires Nyxus metadata ownership.
No formal completion is inferred from a native or installed witness alone.

No loan, guard, view or active frame crosses await. Migrations remain one
synchronous upgrade using DTS, without continuation messages, dual live schemas,
call-denial state or local rollback journals. Ordinary returned Store errors
may finish mutation; fatal failures must reach the IC abort boundary. Compiler,
VM/System API and IC rollback assumptions remain explicit.

Workers commit only useful authored proofs, controls, fixtures, runners/tests
and concise scope notes. Keep generated source copies, reports, receipts,
traces and binaries ignored. Integration independently reviews original results
before notes-only closure and merge, runs relevant integrated checks, audits
jobs/leases, then removes completed evidence, worktrees and local branches.
Preserve historical producer identities; do not relabel an old run after a
merge or runner edit. No push or external deployment belongs to this batch.

Confirmed runtime defects are fixed in the SDK through integration with
appropriate native/IC and matched instructions/work/latency/memory qualification.
Report runtime findings to the user only through the counter, initially **2**;
runner/specification repairs are separate. No runtime registry, scan or layout
change is added solely for proof convenience.

## Reviewed integration

All ten workstreams are reviewed and merged. Integration independently
reconsumed the original artifacts below at their frozen code identities before
notes-only closure and merge. No SDK or Ashroot implementation changed; the
runtime-fix counter remains two.

| Lane | Qualified factory | Accepted export and retained boundary |
| --- | --- | --- |
| B11-A [Allocator final return](../../../verification/docs/workstreams/allocator-return-batch11.md) | `130d7927` | Selected ordinary singleton final release consumes the exact supplied same-image header, padding and payload permissions through checked unlink and a concrete collector. Native complete acquire/release witnesses are separate; native-layout projection, raw origin and supplied forest remain explicit, with general provisioning and histories open. |
| B11-B [Hylix caches](../../../verification/docs/workstreams/hylix-cache-batch11.md) | `c8a81a21` | Actual sixteen-entry cache/codec methods, owned supplied byte-provider effects and exact publication/refusal/discard histories; header state callers fix slot 1/neighbor 5 and retain 48 symbolic generation bits. Full-u64 hash geometry is separate; actual WorkingSet and general engine histories remain outside. |
| B11-C [Store children](../../../verification/docs/workstreams/store-children-batch11.md) | `30f50993` | Actual root/group construction, four-cell attach/take/clear and refusal transitions, and one created empty-group orphan's retirement. Genuine Global cells, a six-extent observer and supplied tree state remain explicit; recursive retirement, replacement, full Context/frame completion and general Nyxus ownership are not inferred. |
| B11-D [Packed-node bytes](../../../verification/docs/workstreams/packed-nodes-batch11.md) | `f229ce06` | Exact u8/u8 production geometry and selected open/close/truncate/copy/merge bodies preserve quantified encoded bytes and headers, with constructive owning clients. Pinned byte-only stdlib laws remain trusted; other codecs, tree invariants, nested ownership and full split publication remain open. |
| B11-E [Engine byte copy](../../../verification/docs/workstreams/engine-copy-batch11.md) | `04288e5d` | Actual copy scheduler specialized to a checked one-image adapter proves arbitrary admitted memmove and exterior frames, with scalar bounds correspondence and constructive multi-chunk callers. Raw workspace initialization and stdlib contracts remain leaves; complete cache/Arena/provider/resize and IC behavior remain open. |
| B11-F [Minima page resources](../../../verification/docs/workstreams/minima-pages-batch11.md) | `615dcb06` | Source-selected transfer, inline directory retirement and dirty-page reservation carry disjoint real slice resources through one supplied Authority. Separate actual read-only wrappers and native full-SDK history pass. Directory lengths are 0/1 and authority identity is a fixed caller premise; mutating Rc/RefCell/automatic Drop refinement, clearing and publication remain open. |
| B11-G [Store decoded records](../../../verification/docs/workstreams/store-records-batch11.md) | `f66760dc` | Actual Any ownership, cache publication suffix/cached-hit prefix, complete take, post-flush cleanup and selected flush/transfer/retirement callbacks. Supplied decoded values and four-slot storage plus explicit exclusive provider-entry projections remain conditional; public frames, provider TLS and natural Context destruction remain open. |
| B11-H [Store retirement](../../../verification/docs/workstreams/store-retirement-batch11.md) | `e18140ba` | Actual parent release/destructor/ChildSlot drop enqueues the live descendant; a separate supplied leaf drain retires exactly once and preserves root/sibling owners. These are separate finite state contracts. Combined recursive drain and nonunit conversion callers hit normal caps and remain unqualified research, with full Context destruction open. |
| B11-I [Migration shape](../../../verification/docs/workstreams/migration-shape-batch11.md) | `0ac32a53` | Actual height/bounds for all fifteen production fanouts and arbitrary u64 counts; separate strict-erasure complete Vec distribution, occupancy, nonroot arity and sum under compatible supplied child bounds. Actual bounds-to-distribution and recursive build/ownership composition remain open. |
| B11-J [Ashroot scalar integrity](../../../verification/docs/workstreams/ashroot-integrity-batch11.md) | `19d812fd` | Actual scalar mutation/default edit, unique/FK prepare and index commit preserve a coherent three-ID logical state, with both preparation paths, self-FK and refusal/fatal controls. Pure projections and lawful finite backend effects are supplied; actual engine ownership/publication, arbitrary cardinality, owning rows, cascades and migrations remain open. |

Focused admission and Git-hygiene checks pass after each merge. At factory
`fc1e69ba5fbcf0eddf505a5c0b11feacd7708b6a`, unchanged SDK16, the complete
verification-tool suite passes **996 tests**, actual exit 0. Documentation checks
pass for 2,071 local links across 335 Markdown files; research indexes and
whitespace checks pass. These test the verification machinery, not a fresh
combined solver result or a runtime-correctness percentage. Original qualified
source identities above remain authoritative after this notes-only record.

After review and merge, root checked clean factory/SDK identities, merged branch
ancestry, same-owner process arguments/environment/working directories and free
component leases, then removed all ten completed worktrees, SDK clones,
private caches, generated evidence and local branches. Their committed notes and
producer identities remain. The final shared provisioning template and combined
test log were removed after recording their findings and checking no process
still used the batch directory. Immutable shared tools were preserved. All ten
qualified producer commits are ancestors of the integrated source; no run output
is tracked, and the SDK remains clean. No push or external deployment occurred.

The main remaining connections are actual physical-provider construction and
general allocation histories; mutable engine wrappers and full flush/reopen;
natural Store frame destruction and combined recursive conversion/retirement;
and production backend refinement for Ashroot. Container byte laws and migration
shape do not yet prove general tree ownership or recursive build preservation.
No completed component here establishes those end-to-end guarantees.
